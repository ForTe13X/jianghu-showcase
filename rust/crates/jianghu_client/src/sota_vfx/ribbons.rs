//! Animate masked ribbons after deferred spawns, before transform propagation.
//! Age, occlusion and the shared limit apply even on the first draw.
use super::*;

pub(super) fn animate(
    mut commands: Commands,
    sim: Res<SimRes>,
    view: Res<PlayView>,
    mut materials: ResMut<Assets<WuxiaMaskedWpoMaterial>>,
    mut telemetry: ResMut<SotaVfxTelemetry>,
    mut ribbons: Query<(Entity, &SotaTransientWpo, &mut Transform)>,
    mut active_wpo: Local<Vec<(f32, Entity)>>,
) {
    active_wpo.clear();
    let sim_time = sim.0.tick as f32 / 60.;
    let cam_pos = view.camera_position();
    for (ent, wpo, mut tf) in &mut ribbons {
        let age = sim_time - wpo.spawn_time_s;
        if age < 0.0 || age >= wpo.lifetime_s {
            commands.entity(ent).try_despawn();
            continue;
        }
        active_wpo.push((wpo.spawn_time_s, ent));
        let u = (age / wpo.lifetime_s).clamp(0.0, 1.0);
        if let Some(mut mat) = materials.get_mut(&wpo.mat_handle) {
            mat.fx.wpo_params.w = sim_time;
            mat.fx.mask_params.z = (u * u * 0.90).clamp(0.04, 0.94);
        }
        match wpo.behavior {
            SotaTransientBehavior::WaterSlashSweep {
                origin,
                yaw,
                tilt,
                spin_rad_s,
                base_scale,
            } => {
                let s = base_scale * (0.78 + 0.42 * (1.0 - (1.0 - u).powi(3)));
                tf.translation = origin;
                tf.rotation =
                    Quat::from_rotation_y(yaw + age * spin_rad_s) * Quat::from_rotation_z(tilt);
                tf.scale = Vec3::new(s, s * (1.0 - u * 0.35), s);
            }
            SotaTransientBehavior::WaterSplashRing {
                origin,
                start_scale,
                end_scale,
            } => {
                let s = start_scale + (end_scale - start_scale) * (1.0 - (1.0 - u).powi(2));
                tf.translation = origin;
                tf.scale = Vec3::new(s, (1.0 - u * 0.45).max(0.25), s);
            }
            SotaTransientBehavior::FireOrbitalArc {
                center,
                orbit_yaw,
                tilt_x,
                tilt_z,
                spin_rad_s,
                radius_scale,
            } => {
                tf.translation = center + Vec3::Y * (u * 0.35);
                tf.rotation = Quat::from_rotation_y(orbit_yaw + age * spin_rad_s)
                    * Quat::from_euler(EulerRot::XYZ, tilt_x, 0.0, tilt_z);
                tf.scale = Vec3::splat(radius_scale * (0.85 + 0.35 * u));
            }
            SotaTransientBehavior::BindSparkStreak { origin, dir, speed } => {
                let world_pos = origin + dir * (age * speed.min(2.0));
                tf.translation = world_pos;
                // Smoothly scale/cull near-camera spark streaks (`<= 2.4 m` -> `0.0`) so zero arcs clip the lens indoors!
                let cam_dist = world_pos.distance(cam_pos);
                let cam_atten = ((cam_dist - 2.40) / 0.45).clamp(0.0, 1.0);
                let base_s = (0.26 - u * 0.16).max(0.08) * cam_atten;
                tf.scale = if base_s <= 0.001 {
                    Vec3::ZERO
                } else {
                    Vec3::splat(base_s)
                };
            }
        }
    }
    if active_wpo.len() > MAX_CONCURRENT_TRANSIENT_WPO {
        active_wpo.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let excess = active_wpo.len() - MAX_CONCURRENT_TRANSIENT_WPO;
        for &(_, ent) in &active_wpo[..excess] {
            commands.entity(ent).try_despawn();
        }
    }
    telemetry.masked_wpo_active = active_wpo.len().min(MAX_CONCURRENT_TRANSIENT_WPO) as u32;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emit(
        mut commands: Commands,
        mut materials: ResMut<Assets<WuxiaMaskedWpoMaterial>>,
        mut sent: Local<bool>,
    ) {
        if std::mem::replace(&mut *sent, true) {
            return;
        }
        // One future, one expired, one older but still alive, then a full pool.
        let times = [1.5, 0., 0.25]
            .into_iter()
            .chain(std::iter::repeat_n(0.5, MAX_CONCURRENT_TRANSIENT_WPO));
        for spawn_time_s in times {
            let mat_handle = materials.add(WuxiaMaskedWpoMaterial {
                fx: default(),
                flow_tex: default(),
                caustics_tex: default(),
                flipbook_tex: default(),
                alpha_mode: AlphaMode::Mask(0.5),
            });
            commands.spawn((
                SotaTransientWpo {
                    spawn_time_s,
                    lifetime_s: 1.,
                    mat_handle,
                    behavior: SotaTransientBehavior::WaterSplashRing {
                        origin: Vec3::Z,
                        start_scale: 1.,
                        end_scale: 2.,
                    },
                },
                Transform::default(),
            ));
        }
    }

    #[test]
    fn the_first_draw_honours_birth_time_and_the_ribbon_budget() {
        let mut sim = jianghu_sim::SimWorld::new(42, 128, 32, &default());
        sim.tick = 60;
        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .init_resource::<PlayView>()
            .init_resource::<SotaVfxTelemetry>()
            .init_resource::<Assets<WuxiaMaskedWpoMaterial>>()
            .add_systems(Update, (emit, animate).chain());
        for _ in 0..2 {
            app.update();
            let world = app.world_mut();
            let mut query = world.query::<(&SotaTransientWpo, &Transform)>();
            assert_eq!(
                world.resource::<SotaVfxTelemetry>().masked_wpo_active as usize,
                MAX_CONCURRENT_TRANSIENT_WPO
            );
            assert_eq!(query.iter(world).count(), MAX_CONCURRENT_TRANSIENT_WPO);
            for (ribbon, tf) in query.iter(world) {
                assert_eq!(ribbon.spawn_time_s, 0.5);
                assert_eq!(tf.translation, Vec3::Z);
                assert_eq!(tf.scale, Vec3::new(1.75, 0.775, 1.75));
                let material = world
                    .resource::<Assets<WuxiaMaskedWpoMaterial>>()
                    .get(&ribbon.mat_handle)
                    .unwrap();
                assert_eq!(material.fx.wpo_params.w, 1.);
                assert_eq!(material.fx.mask_params.z, 0.225);
            }
        }
        app.world_mut().resource_mut::<SimRes>().0.tick = 90;
        app.update();
        let world = app.world_mut();
        assert_eq!(world.resource::<SotaVfxTelemetry>().masked_wpo_active, 0);
        assert_eq!(world.query::<&SotaTransientWpo>().iter(world).count(), 0);
    }
}
