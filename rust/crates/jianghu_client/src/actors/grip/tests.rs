use super::*;

fn arms() -> [Arm; 2] {
    [1., -1.].map(|side| {
        let a = Vec3::new(0.212 * side, 0.245, 0.023);
        let p = Quat::from_rotation_x(2.79);
        let q = Quat::from_rotation_x(2.14);
        let b = a + p * Vec3::Y * 0.262;
        let c = b + q * Vec3::Y * 0.271;
        Arm {
            joints: [
                Transform::from_translation(a).with_rotation(p),
                Transform::from_translation(b).with_rotation(q),
                Transform::from_translation(c).with_rotation(q),
                Transform::from_translation(c + q * Vec3::Y * 0.114).with_rotation(q),
            ],
        }
    })
}

fn input(weapon: WeaponClass, tick: u64) -> Draw {
    Draw {
        stamp: (0, tick),
        held: Some(Held::Weapon(weapon)),
        dt: 1. / 60.,
        guide: None,
    }
}

fn forged_manifest() -> serde_json::Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/models/rbd_vat/weapons/weapons_manifest.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn forged_mounts_match_all_seven_authored_grip_stations() {
    let manifest = forged_manifest();
    let models = manifest["weapons"].as_array().unwrap();
    assert_eq!(models.len(), 7);
    let mut count = 0;
    for weapon in WeaponClass::ALL {
        for left in [false, true] {
            if left && !weapon.dual_wield() {
                continue;
            }
            let mut name = format!("{weapon:?}").to_ascii_lowercase();
            if left {
                name.push_str("_offhand");
            }
            let w = models.iter().find(|w| w["weapon_id"] == name).unwrap();
            let signed = w["primary_grip_y_m"].as_f64().unwrap() as f32;
            let t = socket(weapon, left);
            let palm = Palm::new(Held::Weapon(weapon), left);
            assert_eq!(t.scale, Vec3::ONE);
            assert!(t.transform_point(Vec3::Y * signed).distance(palm.center) < 1e-6);
            assert!((t.rotation * Vec3::Y).distance(palm.axis) < 1e-6);
            if let Some(y) = w["secondary_grip_y_m"].as_f64() {
                assert!((y as f32 - weapon_grip_spec(weapon).secondary_along_blade_m).abs() < 1e-6);
            }
            count += 1;
        }
    }
    assert_eq!(count, models.len());
}

// Evaluate the final forward kinematics. Checking IK targets alone misses
// wrist clamping, elbow swivel and any blend on the frame of a weapon swap.
fn grips_after(arms: [Arm; 2], pose: Pair, class: WeaponClass) -> ([Vec3; 2], Vec3, Vec3) {
    let mut right_elbow = Vec3::ZERO;
    let points = [0, 1].map(|i| {
        let [a, b, c, _] = arms[i].joints;
        let [p, q, r, _] = pose[i];
        let elbow = a.translation + p * (a.rotation.inverse() * (b.translation - a.translation));
        if i == 1 {
            right_elbow = elbow;
        }
        let wrist = elbow + q * (b.rotation.inverse() * (c.translation - b.translation));
        wrist + r * Palm::new(Held::Weapon(class), i == 0).center
    });
    let axis = pose[1][2] * Palm::new(Held::Weapon(class), false).axis;
    (points, axis, right_elbow)
}

#[test]
fn a_performed_cut_and_a_measured_guard_share_one_physical_shaft() {
    let arms = arms();
    let pivots = [1., -1.].map(|side| Transform::from_xyz(0.022 * side, 0.27, 0.));
    for class in WeaponClass::ALL {
        let mut history = Reach::default();
        let dt = 1. / 60.;
        if !weapon_grip_spec(class).two_handed {
            continue;
        }
        let support = wield(class, (7, 1), dt);
        let spec = weapon_grip_spec(class);
        let draw = input(class, 1);
        let (ready, _) = history
            .mount(support, arms, pivots, Some(draw), None)
            .unwrap();
        let mut previous = ready;
        // The new controller reaches above the old guard and drops
        // the supporting hand. Both physical arms still have to fit.
        let mut swing = arms;
        swing[0].joints[2].rotation = Quat::from_rotation_y(1.25);
        swing[1].joints[2].rotation = Quat::from_rotation_z(-1.25);
        let mut raised = pivots;
        raised[0].rotation = Quat::from_rotation_y(0.64);
        for tick in 2..13 {
            let step = wield(class, (7, tick), dt);
            let (pose, pins) = history.mount(step, swing, raised, None, None).unwrap();
            let mut fitted = swing;
            for (i, arm) in fitted.iter_mut().enumerate() {
                let offset = arm.joints[0].translation - raised[i].translation;
                let shift = pins[i] * (raised[i].rotation.inverse() * offset) - offset;
                for joint in &mut arm.joints {
                    joint.translation += shift;
                }
            }
            let ([left, right], axis, _) = grips_after(fitted, pose, class);
            let span = (left - right).dot(axis) - spec.primary_grip_back_m;
            assert!(
                span >= support_station(class) - 0.0005
                    && span <= spec.secondary_along_blade_m + 0.0005
            );
            assert!(
                (left - right).cross(axis).length() < 0.0005,
                "{class:?} {tick}"
            );
            let side = pose[0][2] * Palm::new(Held::Weapon(class), true).axis;
            let sign = if class == WeaponClass::Dadao { 1. } else { -1. };
            assert!(side.dot(axis) * sign > 0.9999);
            let blade = pose[1][2] * socket(class, false).rotation;
            if class == WeaponClass::Dadao {
                let other = pose[0][2] * socket(class, true).rotation;
                assert!((blade * Vec3::X).dot(other * Vec3::X) < -0.9999);
            }
            let last = previous[1][2] * socket(class, false).rotation;
            assert!((last * Vec3::Y).angle_between(blade * Vec3::Y) <= 31. * dt + 0.001);
            let paused = wield(class, (7, tick), 0.);
            assert_eq!(
                history.mount(paused, arms, pivots, Some(draw), None),
                Some((pose, pins))
            );
            previous = pose;
        }
        assert!(ready[1][2].angle_between(previous[1][2]) > 0.1);
        // Loads and rewinds do not carry an old cut into the new guard.
        let reset = wield(class, (8, 1), dt);
        assert_eq!(
            history
                .mount(reset, arms, pivots, Some(draw), None)
                .unwrap()
                .0,
            ready
        );
        let idle = Draw {
            held: None,
            stamp: (8, 2),
            ..draw
        };
        assert!(history.sample(idle, arms, None).is_some());
        assert!(history.clavicles().is_none());
    }
}

#[test]
fn the_fitted_arms_reach_both_stations_on_the_same_shaft() {
    let arms = arms();
    for weapon in WeaponClass::ALL {
        let mut history = Reach::default();
        let mut output = None;
        for tick in 0..14 {
            output = history.sample(input(weapon, tick), arms, None);
        }
        let result = output.unwrap();
        let (palms, axis, _) = grips_after(arms, result, weapon);
        let [l, r] = Aim::new(None).targets(weapon);
        assert!(palms[1].distance(r.point) < 0.0001, "{weapon:?}");
        assert!(palms[0].distance(l.point) < 0.0001, "{weapon:?}");
        let spec = weapon_grip_spec(weapon);
        if spec.two_handed {
            let second =
                palms[1] + axis * (spec.primary_grip_back_m + spec.secondary_along_blade_m);
            assert!(palms[0].distance(second) < 0.0001, "{weapon:?}");
        }
    }
}

#[test]
fn a_switch_blends_once_and_a_load_forgets_the_previous_grip() {
    let arms = arms();
    let mut history = Reach::default();
    for tick in 0..15 {
        history.sample(input(WeaponClass::Tieshan, tick), arms, None);
    }
    assert_eq!(history.wrap.x, 0.);
    let fan = history.wrap.y;
    assert!(fan > 0. && fan <= 1.);
    let mut draw = input(WeaponClass::Shuangbi, 15);
    let first = history.sample(draw, arms, None).unwrap();
    let first_wrap = history.wrap;
    assert!(first_wrap.x > 0. && first_wrap.x < first_wrap.y);
    draw.dt = 0.;
    for _ in 0..12 {
        assert_eq!(history.sample(draw, arms, None).unwrap(), first);
        assert_eq!(history.wrap, first_wrap);
    }
    draw.stamp.0 += 1;
    let reloaded = history.sample(draw, arms, None).unwrap();
    assert_eq!(reloaded, Reach::default().sample(draw, arms, None).unwrap());
    assert_ne!(reloaded, first);
    assert_eq!(history.wrap, Vec2::ZERO);
    draw.dt = 1. / 60.;
    history.sample(draw, arms, None);
    assert!(history.wrap.min_element() > 0.);
    draw.held = None;
    for tick in 16..28 {
        draw.stamp.1 = tick;
        history.sample(draw, arms, None);
    }
    draw.dt = 0.;
    assert!(history.sample(draw, arms, None).is_none());
    assert_eq!(history.wrap, Vec2::ZERO);
}

#[test]
fn degenerate_arm_retains_both_animated_chains() {
    let mut arms = arms();
    arms[0].joints[1] = arms[0].joints[0];
    let mut state = Reach::default();
    assert!(
        state
            .sample(input(WeaponClass::Qiang, 0), arms, None)
            .is_none()
    );
    assert!(state.last.is_none());
}

#[test]
fn hand_props_exclude_a_weapon_and_reserved_actions_skip_the_grip() {
    let draw = |item| Draw::new((0, 5), 1. / 60., item, WeaponClass::Dadao, None);
    let held = |prop| draw(HeroRightHandItem::HandProp(prop));
    assert!(held(SongHandPropKind::BambooTeaWhisk).is_none());
    assert_eq!(
        held(SongHandPropKind::SilkLotusLantern).unwrap().held,
        Some(Held::Lantern)
    );
    assert_eq!(
        held(SongHandPropKind::OiledPaperUmbrella).unwrap().held,
        Some(Held::Umbrella)
    );
    assert_eq!(
        draw(HeroRightHandItem::Weapon).unwrap().held,
        Some(Held::Weapon(WeaponClass::Dadao))
    );
    assert_eq!(draw(HeroRightHandItem::None).unwrap().held, None);
}

#[test]
fn the_staff_releases_both_grips_smoothly_and_the_umbrella_covers_the_crown() {
    let arms = arms();
    let mut history = Reach::default();
    let mut last = None;
    for tick in 0..15 {
        last = history.sample(input(WeaponClass::Tiegon, tick), arms, None);
    }
    let mut pair = last.unwrap();
    for tick in 15..32 {
        let mut draw = input(WeaponClass::Tiegon, tick);
        draw.held = Some(Held::Umbrella);
        let next = history.sample(draw, arms, None).unwrap();
        for arm in 0..2 {
            for j in 0..4 {
                assert!(pair[arm][j].angle_between(next[arm][j]) < 0.65);
            }
        }
        draw.dt = 0.;
        assert_eq!(history.sample(draw, arms, None).unwrap(), next);
        pair = next;
    }
    assert_eq!(pair[0], arms[0].rotations());
    let palm = Palm::new(Held::Umbrella, false);
    for (factor, offset) in [
        (1.06, Vec3::ZERO),
        (1.06 * 0.82, Vec3::new(-0.00083, 0.003, 0.)),
    ] {
        let mount = shelter(Vec3::splat(factor));
        let station = mount.transform_point(Vec3::Y * 0.109);
        assert!(station.distance(palm.center + offset) < 1e-5);
        let finial = mount.transform_point(Vec3::Y * 0.042);
        assert!(station.distance(finial) > 0.058);
        let axis = pair[1][2] * mount.rotation * Vec3::Y;
        assert!(axis.y > 0.93);
        let hub = Vec3::new(-0.255, 0.283, 0.33)
            + pair[1][2] * (mount.transform_point(Vec3::Y * 0.896) - palm.center);
        assert!(hub.y > 0.9 && hub.xz().length() < 0.22);
    }
}

#[test]
fn a_visible_umbrella_keeps_the_thumb_in_hand_space_through_the_draw() {
    let palm = Palm::new(Held::Umbrella, false);
    let fingers = finger_rotation(false, palm.flex);
    for initial in [0., 0.705, 1.] {
        let mut history = Reach {
            wrap: Vec2::new(0., initial),
            ..default()
        };
        let mut previous = 0.;
        for tick in 0..12 {
            let mut draw = input(WeaponClass::Tiegon, tick);
            draw.held = Some(Held::Umbrella);
            let [_, right] = history.sample(draw, arms(), None).unwrap();
            let local = right[2].inverse() * right[3];
            assert!(local.dot(fingers).abs() > 0.999999);
            assert!((0.70..=palm.wrap).contains(&history.wrap.y));
            assert!(history.wrap.y >= previous);
            previous = history.wrap.y;
        }
        assert_eq!(previous, palm.wrap);
    }
}

#[test]
fn the_lamp_rolls_into_the_fist_and_only_the_shade_swings() {
    let mut reach = Reach::default();
    let arms = arms();
    let palm = Palm::new(Held::Lantern, false);
    let station = Vec3::new(0., 0.298, 0.242);
    let pin = Vec3::new(0., 0.398, 0.);
    let mut draw = input(WeaponClass::Jian, 0);
    draw.held = Some(Held::Lantern);
    for tick in 0..20 {
        draw.stamp.1 = tick;
        let [free, right] = reach.sample(draw, arms, None).unwrap();
        for (q, initial) in free.into_iter().zip(arms[0].rotations()) {
            assert!(q.abs_diff_eq(initial, 1e-5));
        }
        let chest = Quat::from_euler(EulerRot::YXZ, 0.7, -0.22, 0.08);
        let hand = (chest * right[2]).normalize();
        let (mount, neutral) = lantern(hand, chest, 0.).unwrap();
        assert!(mount.transform_point(station).distance(palm.center) < 1e-5);
        assert!((mount.rotation * Vec3::Y).distance(palm.axis) < 1e-5);
        let up = hand * mount.rotation * neutral * Vec3::Y;
        assert!(up.distance(Vec3::Y) < 1e-5);
        for swing in [-0.32, 0.32] {
            let (swung, joint) = lantern(hand, chest, swing).unwrap();
            assert_eq!(mount, swung);
            let hook = swung.transform_point(pin);
            let tail = hook - swung.rotation * joint * pin;
            assert!(((tail - hook).length() - pin.length()).abs() < 1e-5);
            assert!((hand * (tail - hook)).y < -0.37);
        }
        if tick == 19 {
            let up = right[2] * palm.axis;
            assert!(up.y > 0.97);
            let wrist = arms[1].joints[0].translation
                + right[0] * Vec3::Y * 0.262
                + right[1] * Vec3::Y * 0.271;
            assert!(
                (wrist + right[2] * palm.center).distance(Vec3::new(-0.291, 0.098, 0.409)) < 0.005
            );
            assert!((right[2] * (mount.transform_point(pin) - palm.center)).z > 0.19);
        }
    }
    assert!(lantern(Quat::IDENTITY, Quat::IDENTITY, f32::NAN).is_none());
}

#[test]
fn measured_grip_requires_its_owner_and_keeps_distant_tip_precision() {
    use jianghu_sim::sim::DuelistCombatSnapshot;
    let root = [123_456_789, 1_000, -123_456_789];
    let mut hero = DuelistCombatSnapshot {
        agent_idx: -1,
        active: true,
        weapon: WeaponClass::Jian,
        pos_mm: root,
        blade_hilt_mm: [root[0] + 124, 1_250, root[2] - 32],
        blade_tip_mm: [root[0] + 124, 1_250, root[2] + 1_018],
        ..default()
    };
    let draw = Some(wield(hero.weapon, (0, 1), 1. / 60.));
    let measured = WorldBlade::measured(draw, Some(&hero), None).unwrap();
    hero.facing_yaw_mrad = 800;
    let turn = Quat::from_rotation_y(0.8);
    let upright = WorldBlade::in_facing(&hero).unwrap();
    assert!((turn * (upright.tip - upright.hilt)).distance(Vec3::Z * 1.05) < 1e-6);
    let chest = Transform::from_translation(measured.root)
        .with_rotation(turn)
        .with_scale(Vec3::new(1.07, 1., 0.94));
    let point = [root[0] + 131, 1350, root[2] + 888];
    assert!(
        WorldBlade::measured(draw, Some(&hero), Some(point))
            .unwrap()
            .offsets
            .contact
            .is_none()
    );
    hero.in_bind = true;
    let blade = WorldBlade::measured(draw, Some(&hero), Some(point))
        .unwrap()
        .in_chest(chest.into())
        .unwrap();
    let line = blade.line;
    assert!(
        (turn * (chest.scale * blade.contact.unwrap())).distance(Vec3::new(0.131, 0.35, 0.888))
            < 1e-5
    );
    for (local, world) in [
        (line.hilt, Vec3::new(0.124, 0.250, -0.032)),
        (line.tip, Vec3::new(0.124, 0.250, 1.018)),
    ] {
        assert!((turn * (chest.scale * local)).distance(world) < 1e-5);
    }
    assert!(
        measured
            .in_chest(Transform::from_scale(Vec3::ZERO).into())
            .is_none()
    );
    assert!(WorldBlade::measured(None, Some(&hero), None).is_none());
    assert!(WorldBlade::measured(draw, None, None).is_none());
    assert!(
        WorldBlade::measured(
            Some(wield(WeaponClass::Qiang, (0, 1), 1. / 60.)),
            Some(&hero),
            None
        )
        .is_none()
    );
    hero.agent_idx = 0;
    assert!(WorldBlade::measured(draw, Some(&hero), None).is_none());
    hero.agent_idx = -1;
    hero.blade_tip_mm = hero.blade_hilt_mm;
    assert!(WorldBlade::measured(draw, Some(&hero), None).is_none());
}

#[test]
fn high_guard_and_cross_cut_preserve_reach_when_a_palm_hits_a_limit() {
    use WeaponClass::{Qiang, Tiegon};
    let arms = arms();
    // Chest-space observations in mm. One hand is beyond the collar
    // on the rising sweep, the other would be behind it on the cross cut.
    for (class, from, to) in [
        (Qiang, [-272, 62, 284], [831, 1783, 433]),
        (Qiang, [-244, 119, 267], [981, 1720, -99]),
        (Tiegon, [-282, 342, 216], [1464, 568, -354]),
        (Tiegon, [-125, 218, -128], [782, 1400, 968]),
    ] {
        let meters = |p: [i32; 3]| Vec3::from_array(p.map(|n| n as f32 * 0.001));
        let line = Line {
            hilt: meters(from),
            tip: meters(to),
        };
        let pose = Reach::default()
            .sample(input(class, 1), arms, Some(line))
            .unwrap();
        let ([support, main], axis, _) = grips_after(arms, pose, class);
        let second = main + axis * weapon_grip_spec(class).secondary_along_blade_m;
        assert!(second.distance(support) < 0.0001);
        assert!(support.x >= 0.051 && main.x <= -0.223 && main.z >= 0.229);
        let drawn = main + line.hilt.distance(line.tip) * axis;
        assert!(
            drawn.distance(line.tip) < 0.016,
            "{class:?} {from:?} {drawn:?}"
        );
    }
    let invalid = Line {
        hilt: Vec3::ZERO,
        tip: Vec3::Y * 0.5,
    };
    assert!(
        invalid
            .fit(Qiang, arms[1], Aim::new(None).targets(Qiang))
            .is_none()
    );
}

#[test]
fn a_shared_reach_limit_projects_both_wrists_without_shortening_the_shaft() {
    let target = Aim::new(None).targets(WeaponClass::Qiang)[0];
    let wrist = arms()[0]
        .wrist(target, Held::Weapon(WeaponClass::Qiang), true)
        .unwrap();
    let reach = |at: Vec3| {
        let mut goal = wrist;
        goal.span = at;
        goal.outer = 0.5;
        goal
    };
    let shift = |a, b| line::common_shift(reach(a), reach(b));
    let left = Vec3::new(0.3, 0., 0.7);
    let right = Vec3::new(-0.3, 0., 0.7);
    // Neither arm alone can choose the common solution. The circle
    // where the two limits meet projects 400 mm forward of the shoulders.
    let expected = Vec3::new(0., 0., -0.3);
    assert!(shift(left, right).unwrap().distance(expected) < 1e-6);
    assert!(shift(right, left).unwrap().distance(expected) < 1e-6);
    assert!(shift(Vec3::X, -Vec3::X).is_none());
}

#[test]
fn a_live_guard_fits_both_palms_on_first_draw_and_holds_the_pose() {
    let arms = arms();
    for class in WeaponClass::ALL {
        let spec = weapon_grip_spec(class);
        let line = match class {
            WeaponClass::Qiang | WeaponClass::Tiegon => Line {
                hilt: Vec3::new(-0.300, 0.14, 0.31),
                tip: Vec3::new(1.36, 0.36, 0.86),
            },
            WeaponClass::Dadao => Line {
                hilt: Vec3::new(-0.1, 0.22, 0.58),
                tip: Vec3::new(-0.52, 0.47, 1.68),
            },
            WeaponClass::Shuangbi => Line {
                hilt: Vec3::new(0.066, 0.36, 0.238),
                tip: Vec3::new(0.425, 0.672, 0.441),
            },
            _ => Line {
                hilt: Vec3::new(-0.28, 0.24, 0.333),
                tip: Vec3::new(-0.56, 0.47, 1.1),
            },
        };
        let mut history = Reach::default();
        let mut draw = input(class, 42);
        let result = history.sample(draw, arms, Some(line)).unwrap();
        let (grips, axis, elbow) = grips_after(arms, result, class);
        if class == WeaponClass::Shuangbi {
            assert!(elbow.x < -0.225, "raised dagger {elbow:?}");
        }
        assert!(
            axis.dot((line.tip - grips[1]).normalize()) > 0.85,
            "direction {class:?}"
        );
        if spec.two_handed {
            let other = grips[1] + axis * (spec.secondary_along_blade_m + spec.primary_grip_back_m);
            assert!(other.distance(grips[0]) < 0.0001, "{class:?} {grips:?}");
        }
        draw.dt = 0.;
        let changed = Line {
            tip: line.tip + Vec3::Y * 0.20,
            ..line
        };
        let held = history.wrap;
        assert!(held.y > 0. && held.y <= 1.);
        assert_eq!(held.x > 0., spec.two_handed || class.dual_wield());
        assert_eq!(history.sample(draw, arms, Some(changed)), Some(result));
        assert_eq!(history.wrap, held);
    }
}

#[test]
fn a_live_grip_is_independent_of_twist_in_the_outgoing_clip() {
    // Holding the same wrist point with the palm turned halfway around
    // used to wind the mesh into a knot. Twist both incoming arms about
    // their own long axes without moving the joint centres.
    let rest = arms();
    let mut spun = rest;
    for arm in &mut spun {
        arm.joints[0].rotation *= Quat::from_rotation_y(2.6);
        arm.joints[1].rotation *= Quat::from_rotation_y(-2.8);
    }
    for (class, from, to) in [
        (WeaponClass::Jian, [-113, 436, 488], [-452, 1427, 415]),
        (WeaponClass::Tieshan, [-124, 314, 258], [62, 719, 439]),
        (WeaponClass::Shuangbi, [-390, 209, 455], [-592, 626, 693]),
        (WeaponClass::Dadao, [-243, 425, 509], [-842, 1368, 1090]),
        (WeaponClass::Qiang, [-245, 32, 318], [946, 1697, 209]),
        (WeaponClass::Tiegon, [-280, 317, 86], [1508, 792, 73]),
    ] {
        let meters = |v: [i32; 3]| Vec3::from_array(v.map(|n| n as f32 * 0.001));
        let line = Some(Line {
            hilt: meters(from),
            tip: meters(to),
        });
        let sample = |arms| {
            Reach::default()
                .sample(input(class, 51), arms, line)
                .unwrap()
        };
        let a = sample(rest);
        let b = sample(spun);
        for (chain, other) in a.into_iter().zip(b) {
            for (q, p) in chain.into_iter().zip(other) {
                assert!(q.abs_diff_eq(p, 0.000_05), "{class:?}");
            }
            let [_, forearm, hand, _] = chain;
            let angle = forearm.angle_between(hand).to_degrees();
            assert!(angle < 88., "{class:?} wrist {angle}");
        }
        let ([_, main], axis, elbow) = grips_after(rest, b, class);
        if class == WeaponClass::Jian {
            assert!(elbow.y < rest[1].joints[0].translation.y - 0.060);
        }
        if class == WeaponClass::Dadao {
            // The real forged tip is on the outside of the blade curve.
            let hilt = main + axis * weapon_grip_spec(class).primary_grip_back_m;
            let point = hilt + b[1][2] * socket(class, false).rotation * Vec3::new(0.032, 1.26, 0.);
            assert!(point.distance(meters(to)) < 0.001, "saber {point:?}");
        }
        if class == WeaponClass::Tieshan {
            // The ribs unfold from a rivet above the thumb. Check both
            // edges at the actual angle and length of the published fan.
            let manifest = forged_manifest();
            let model = manifest["weapons"]
                .as_array()
                .unwrap()
                .iter()
                .find(|item| item["weapon_id"] == "tieshan")
                .unwrap();
            let hinge = model["hinge_y_m"].as_f64().unwrap() as f32;
            let radius = model["nominal_blade_len_m"].as_f64().unwrap() as f32 - hinge;
            let angle = (model["open_arc_deg"].as_f64().unwrap() as f32 * 0.5).to_radians();
            let fan = b[1][2] * socket(class, false).rotation;
            let pivot = main + fan * Vec3::Y * hinge;
            for side in [-1., 1.] {
                let rib = pivot + fan * Quat::from_rotation_z(side * angle) * Vec3::Y * radius;
                assert!(rib.z > 0.16, "fan {rib:?}");
            }
        }
    }
}

fn wield(class: WeaponClass, stamp: (u64, u64), dt: f32) -> Wield {
    Wield { class, stamp, dt }
}

#[test]
fn a_blade_catches_the_actual_sweep_instead_of_aiming_past_it() {
    let arms = arms();
    let pivots = [Transform::IDENTITY; 2];
    let dt = 1. / 60.;
    for class in WeaponClass::ALL {
        let mut history = Reach::default();
        let spec = weapon_grip_spec(class);
        let item = Some(input(class, 1));
        let (initial, _) = history
            .mount(wield(class, (0, 1), dt), arms, pivots, item, None)
            .unwrap();
        let endpoints = |pose: Pair| {
            let ([_, palm], axis, _) = grips_after(arms, pose, class);
            let hilt = palm + axis * spec.primary_grip_back_m;
            let curve = if class == WeaponClass::Dadao {
                pose[1][2] * (socket(class, false).rotation * Vec3::X) * SABER_TIP_X
            } else {
                Vec3::ZERO
            };
            (hilt, hilt + spec.nominal_blade_len_m * axis + curve)
        };
        // The post-separation line is below the point struck by the sweep.
        let (hilt, tip) = endpoints(initial);
        let contact = hilt.lerp(tip, 0.70) + Vec3::Y * 0.068;
        let measured = Measure {
            line: Line { hilt, tip },
            contact: Some(contact),
            phase_bps: 0,
        };
        let mut pose = initial;
        for tick in 2..=12 {
            (pose, _) = history
                .mount(
                    wield(class, (0, tick), dt),
                    arms,
                    pivots,
                    item,
                    Some(measured),
                )
                .unwrap();
        }
        let (a, b) = endpoints(pose);
        let d = b - a;
        let t = (contact - a).dot(d) / d.length_squared();
        let miss = a.lerp(b, t.clamp(0., 1.)).distance(contact);
        assert!(miss < 0.005, "{class:?} {miss} m");
        let frozen = history
            .mount(wield(class, (0, 12), 0.), arms, pivots, None, None)
            .unwrap();
        assert_eq!(pose, frozen.0);
        if matches!(class, WeaponClass::Qiang | WeaponClass::Tiegon) {
            // A second blow lands by the midpoint, across the last
            // guard. A rotation around the same midpoint cannot reach it.
            let ([l, r], axis, _) = grips_after(arms, pose, class);
            let hit = (l + r) * 0.5 + axis.cross(Vec3::Z).normalize() * 0.072;
            let close = Measure {
                contact: Some(hit),
                ..measured
            };
            let mut last = axis;
            for tick in 13..=16 {
                (pose, _) = history
                    .mount(wield(class, (0, tick), dt), arms, pivots, item, Some(close))
                    .unwrap();
                let ([front, back], along, _) = grips_after(arms, pose, class);
                let span = spec.primary_grip_back_m + spec.secondary_along_blade_m;
                assert!((front - back - span * along).length() < 0.001);
                assert!(last.dot(along) >= (20.0 * dt).cos());
                last = along;
            }
            let (a, b) = endpoints(pose);
            let axis = (b - a).normalize();
            let miss = (hit - a).cross(axis).length();
            assert!(miss < 0.005, "{class:?} close {miss} m");
        }
    }
}

#[test]
fn a_short_cut_cannot_snap_the_wrist_or_leak_into_a_reload() {
    let mut swing = arms();
    let pivots = [Transform::IDENTITY; 2];
    let dt = 1. / 60.;
    for class in [
        WeaponClass::Jian,
        WeaponClass::Tieshan,
        WeaponClass::Shuangbi,
    ] {
        let mut history = Reach::default();
        let draw = Some(input(class, 1));
        let (ready, _) = history
            .mount(wield(class, (0, 1), dt), arms(), pivots, draw, None)
            .unwrap();
        let mut previous = ready;
        for tick in 2..=22 {
            let turn = if (6..14).contains(&tick) { 2.4 } else { -0.8 };
            for arm in &mut swing {
                arm.joints[2].rotation = Quat::from_rotation_z(turn);
            }
            let next = history
                .mount(wield(class, (0, tick), dt), swing, pivots, None, None)
                .unwrap()
                .0;
            for (before, after) in previous.into_iter().zip(next) {
                let mut p = Quat::IDENTITY;
                let mut q = Quat::IDENTITY;
                for i in 0..3 {
                    let a = p.inverse() * before[i];
                    let b = q.inverse() * after[i];
                    assert!(a.angle_between(b) < 0.75, "{class:?} tick {tick} joint {i}");
                    p = before[i];
                    q = after[i];
                }
                assert!((after[1] * Vec3::Y).angle_between(after[2] * Vec3::Y) < 1.22);
            }
            previous = next;
        }
        assert!(previous[1][2].angle_between(ready[1][2]) > 0.2);
        let loaded = history
            .mount(wield(class, (1, 1), dt), arms(), pivots, draw, None)
            .unwrap();
        assert_eq!(loaded.0, ready);
    }
}
