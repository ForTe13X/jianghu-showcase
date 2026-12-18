//! Lens clearance for overhead detail. Keep flight in world space
//! while the camera changes projection, focus or magnification.
use super::*;

#[derive(Component)]
pub(crate) struct Flight(pub Handle<StandardMaterial>);

fn smooth(v: f32) -> f32 {
    let q = v.clamp(0., 1.);
    q * q * (3. - 2. * q)
}

fn visible(eye: &Transform, projection: &Projection, point: Vec3) -> f32 {
    // An orthographic view renders a bird high over the street at
    // its full world size. Distance to the *eye* cannot detect that.
    // Hide the foreground only during a close view. A bird behind
    // the action and birds in an ordinary street view remain visible.
    let delta = point - eye.translation;
    let lens = smooth((delta.length() - 6.2) / 3.4);
    let Projection::Orthographic(o) = projection else {
        return lens;
    };
    let height = crate::VIEW_HEIGHT * o.scale;
    let ahead = crate::CAMERA_OFFSET.length() - eye.forward().dot(delta);
    lens * (1. - smooth((13. - height) / 6.6) * smooth((ahead - 1.5) / 4.))
}

const STEPS: usize = 12;
#[derive(Resource)]
pub(crate) struct Shades([Handle<StandardMaterial>; STEPS]);

pub(super) fn lanterns(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    paper: &Handle<Image>,
) {
    let mut sheet = crate::joinery::Batch::default();
    sheet.lantern(
        Vec3::ZERO,
        &[
            (-0.192, 0.078),
            (-0.173, 0.082),
            (-0.115, 0.110),
            (0.068, 0.147),
            (0.124, 0.139),
            (0.162, 0.112),
            (0.179, 0.055),
            (0.182, 0.001),
        ],
        12,
    );
    let mesh = meshes.add(sheet.mesh());
    let shades: [Handle<StandardMaterial>; STEPS] = std::array::from_fn(|_| {
        materials.add(StandardMaterial {
            base_color_texture: Some(paper.clone()),
            emissive_texture: Some(paper.clone()),
            perceptual_roughness: 0.90,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })
    });
    for i in 0..48u8 {
        let fi = f32::from(i);
        let ang = fi * 2.399_963_2;
        let r = 7.5 + ((fi * 7.13).sin() * 0.5 + 0.5) * 16.5;
        commands.spawn((
            FestivalLanternVis {
                idx: i,
                seed_x: ang.cos() * r,
                seed_z: ang.sin() * r,
                seed_y: ((fi * 5.29).sin() * 0.5 + 0.5) * 11.5,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(shades[STEPS - 1].clone()),
            Transform::from_xyz(0., -40., 0.),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
    }
    commands.insert_resource(Shades(shades));
}

fn drift(f: &FestivalLanternVis, t: f32, centre: Vec3) -> (Vec3, f32) {
    let i = f32::from(f.idx);
    let rise = (f.seed_y + t * (0.68 + (i % 4.) * 0.12)).rem_euclid(12.);
    let wrap = |v: f32, c: f32| (v - c + 28.).rem_euclid(56.) - 28.;
    let dx = wrap(
        f.seed_x + (t * 0.65 + i * 0.9).sin() * 1.15 + 0.27 * t,
        centre.x,
    );
    let dz = wrap(
        f.seed_z + (t * 0.55 + i * 1.3).cos() * 1.15 - 0.10 * t,
        centre.z,
    );
    let pos = centre + Vec3::new(dx, 4.8 + rise, dz);
    let fade = smooth((28. - dx.abs().max(dz.abs())) / 4.) * smooth(rise.min(12. - rise) / 1.8);
    (pos, fade)
}

type SkyCamera = (
    crate::PlayCamera,
    Without<FestivalLanternVis>,
    Without<Flight>,
);

#[allow(clippy::type_complexity)]
pub(crate) fn sync_festival_sky_lanterns(
    sim_res: Res<crate::SimRes>,
    tod: Res<TimeOfDay>,
    palette: Option<Res<Shades>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cameras: Query<(&Transform, &Projection), SkyCamera>,
    mut birds: Query<(&Transform, &Flight, &mut Visibility), Without<FestivalLanternVis>>,
    mut lanterns: Query<(
        &FestivalLanternVis,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let sim = &sim_res.0;
    let lens = cameras.single().ok();
    let coverage = |p| lens.map_or(1., |(eye, proj)| visible(eye, proj, p));
    for (tf, bird, mut v) in &mut birds {
        let alpha = coverage(tf.translation);
        let state = if alpha <= 0.001 {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if *v != state {
            *v = state
        }
        if alpha > 0.001
            && materials
                .get(&bird.0)
                .is_some_and(|m| (m.base_color.alpha() - alpha).abs() > 0.001)
            && let Some(mut m) = materials.get_mut(&bird.0)
        {
            m.base_color.set_alpha(alpha);
            m.alpha_mode = if alpha >= 0.999 {
                AlphaMode::Opaque
            } else {
                AlphaMode::Blend
            };
        }
    }
    let Some(palette) = palette else { return };
    let fest = sim.festivals.active;
    let t = sim.tick as f32 / 60.;
    let outside = !sim.active_tomb.active_inside
        && !sim.player.is_indoors
        && (sim.festivals.manual_override_ticks > 0 || tod.phase >= 0.45);
    let ground = match sim.active_region {
        WorldRegionId::LinanWestLake => m(jianghu_world::linan::SHORE_Y),
        WorldRegionId::QingheTown => 0.,
        _ => m(sim.player.elevation_mm),
    };
    let focus = Vec3::new(m(sim.player.x_mm), ground, m(sim.player.z_mm));
    if outside {
        let [r, g, b] = fest.lantern_rgb();
        let light = (tod.phase * 1.5).clamp(0.36, 1.35);
        for (k, h) in palette.0.iter().enumerate() {
            let alpha = (k + 1) as f32 / STEPS as f32;
            let color = Color::srgba(r, g, b, 0.93 * alpha);
            let glow = LinearRgba::new(r * 2.55 * light, g * 1.64 * light, b * 0.83 * light, 1.);
            if materials
                .get(h)
                .is_some_and(|m| m.base_color != color || m.emissive != glow)
                && let Some(mut m) = materials.get_mut(h)
            {
                m.base_color = color;
                m.emissive = glow;
            }
        }
    }
    for (fl, mut tf, mut vis, mut mat) in &mut lanterns {
        let (pos, fade) = drift(fl, t, focus);
        let k = (fade * coverage(pos) * STEPS as f32).round() as usize;
        if !outside || fl.idx >= sim.festivals.lantern_count || k == 0 {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden
            }
            continue;
        }
        let h = &palette.0[k - 1];
        if mat.0 != *h {
            mat.0 = h.clone()
        }
        if *vis != Visibility::Visible {
            *vis = Visibility::Visible
        }
        let i = f32::from(fl.idx);
        tf.translation = pos;
        tf.rotation = Quat::from_euler(
            EulerRot::XYZ,
            (t * 0.8 + i).sin() * 0.08,
            t * 0.4 + i,
            (t * 0.7 + i).cos() * 0.08,
        );
        tf.scale = Vec3::splat(if fest == jianghu_sim::SongFestivalId::QingmingOuting {
            0.62
        } else {
            0.95 + (i % 3.) * 0.14
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qinghe_egret_crossing_the_tight_counter_view_leaves_the_action_clear() {
        let focus = Vec3::new(18.552, 0.89, 5.591);
        let delta = Quat::from_rotation_y(-0.154) * crate::CAMERA_OFFSET;
        let lens = Transform::from_translation(focus + delta).looking_at(focus, Vec3::Y);
        let view = |scale| {
            Projection::Orthographic(OrthographicProjection {
                scale,
                ..OrthographicProjection::default_3d()
            })
        };
        // Recorded tick 784. This bird is 16.5 m forward of the
        // subject, though it is more than 50 m away from the eye.
        let pt = Vec3::new(24.257, 11.952, 16.613);
        assert_eq!(visible(&lens, &view(0.182), pt), 0.);
        assert_eq!(visible(&lens, &view(1.), pt), 1.);
        assert_eq!(
            visible(&lens, &view(0.182), focus + *lens.forward() * 2.),
            1.
        );
        let close = Projection::Perspective(PerspectiveProjection::default());
        assert_eq!(
            visible(&lens, &close, lens.translation + *lens.forward() * 5.),
            0.
        );
        assert_eq!(
            visible(&lens, &close, lens.translation + *lens.forward() * 12.),
            1.
        );
    }

    #[test]
    fn linan_sky_lights_do_not_follow_the_ferry_or_pop_at_the_wrap() {
        let f = FestivalLanternVis {
            idx: 0,
            seed_x: 0.,
            seed_z: 0.,
            seed_y: 3.,
        };
        let focus = Vec3::new(0., 1.5, 0.);
        let (p, fade) = drift(&f, 0., focus);
        let (q, _) = drift(&f, 0., focus + Vec3::new(5., 0., 7.));
        assert!(p.distance(q) < 0.00001);
        assert_eq!(fade, 1.);
        for dx in [-28., 28.] {
            let (_, alpha) = drift(&f, 0., focus + Vec3::X * dx);
            assert_eq!(alpha, 0.);
        }
        let (_, fade) = drift(&f, 9. / 0.68, focus);
        assert!(fade < 0.001);
    }
}
