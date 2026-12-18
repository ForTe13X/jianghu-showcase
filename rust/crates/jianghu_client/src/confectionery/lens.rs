//! The ordinary view stays under player control. F9 permits a conversational
//! close view while speaking. Leave the counter, lose focus or turn cinema
//! off to restore the old view. F10 wins for the rest of this exchange.
use super::{Beat, Sale, SimWorld, ease, metres, shop};
use crate::{ArchVizPose, CameraMode, CinemaScopeState};
use bevy::prelude::*;

fn shot(x: f32, z: f32, eye: [f32; 3], look: [f32; 3], fov: f32) -> ArchVizPose {
    let at = |p: [f32; 3]| [x + p[0], p[1], z + p[2]];
    ArchVizPose {
        eye_pos: at(eye),
        look_target: at(look),
        fov_deg: fov,
    }
}

// Hold on the seller while a customer entering from either end is
// outside the pair's field of view. The east edge recedes in perspective.
// The entire last approach to CUSTOMER lies inside this convex region.
fn in_pair(at: Vec2) -> bool {
    at.x.abs() <= 0.32 && at.y >= 0.53 && at.y + 0.59 * at.x.max(0.) <= 0.93
}

fn pair(x: f32, z: f32) -> ArchVizPose {
    // The nearer lane carries the broad-brimmed residents. Keep their
    // hats below frame and the east approach outside the buyer's outline.
    shot(x, z, [-1.175, 2.015, 1.74], [-0.117, 1.406, -0.087], 39.7)
}

fn portrait(x: f32, z: f32, customer: Vec2, k: f32) -> ArchVizPose {
    let bias = customer.x.clamp(-0.71, 0.71);
    let target = Vec2::new(0.033 + 0.054 * bias, -0.670);
    let eye = Vec2::new(-0.526 + 0.064 * k + 0.10 * bias, 0.737 - 0.097 * k);
    let offset = eye - target;
    let guest = customer - target;
    // Orbit around the eyes, keeping distance and screen direction.
    // Reserve a shoulder-width corridor instead of clipping through
    // a customer who orders from the west end of the counter.
    let bearing = |v: Vec2| v.x.atan2(v.y);
    let width = (0.375 / guest.length().max(1.)).asin();
    let yaw = bearing(offset).min(bearing(guest) - width);
    let pos = target + Vec2::new(yaw.sin(), yaw.cos()) * offset.length();
    shot(
        x,
        z,
        [pos.x, 1.581, pos.y],
        [target.x, 1.554, target.y],
        21.8,
    )
}

// Start under the reaching hand's line of sight, before the pinch
// turns towards the lips. The counter is lit from the east. Staying on
// that side also puts the lotus in front of the fingers on the bite.
pub(crate) fn taste(x: f32, z: f32, elapsed: f32, alternate: bool) -> ArchVizPose {
    if alternate {
        let k = ease(elapsed, 18., 47.);
        return shot(
            x,
            z,
            [1.103 - 0.027 * k, 1.514 + 0.038 * k, 0.164 + 0.039 * k],
            [-0.067 + 0.109 * k, 1.454 + 0.163 * k, 0.424 + 0.096 * k],
            44.5 - 10.65 * k,
        );
    }
    let k = ease(elapsed, 18., 50.);
    shot(
        x,
        z,
        [1.047 - 0.057 * k, 1.495 + 0.053 * k, -0.078 + 0.163 * k],
        [-0.053 + 0.089 * k, 1.445 + 0.154 * k, 0.43 + 0.133 * k],
        44.2 - 10.78 * k,
    )
}

pub(crate) fn counter_pose(sim: &SimWorld) -> Option<ArchVizPose> {
    let phase = sim.counter.phase;
    if phase == Sale::Ready {
        return None;
    }
    let (x, z) = (metres(shop::X), metres(shop::Z));
    let t = f32::from(sim.counter.elapsed);
    let beat = Beat::new(sim.counter);
    let f = beat.tick;
    let guest = Vec2::new(
        metres(sim.player.x_mm - shop::X),
        metres(sim.player.z_mm - shop::Z),
    );
    let pose = match phase {
        Sale::Align if !in_pair(guest) => portrait(x, z, guest, 1.),
        Sale::Replate => {
            let k = ease(t, 27., 85.);
            shot(
                x,
                z,
                [-1.169 + 0.13 * k, 1.708, 0.279],
                [-0.339 + 0.170 * k, 1.138, -0.213],
                33.6,
            )
        }
        Sale::Align | Sale::Handover if f < 36. => pair(x, z),
        Sale::Handover | Sale::Thanks if f < 126. => {
            // A near-vertical view over the dish bridges the two sides.
            // Ease onto the open-palm side as the thumb and index close.
            let k = ease(f, 32., 120.);
            shot(
                x,
                z,
                [-0.086 + 0.52 * k, 1.829 - 0.265 * k, -0.394 + 0.156 * k],
                [
                    -0.19,
                    1.10,
                    -0.217 + 0.224 * beat.slide + 0.061 * ease(f, 106., 130.),
                ],
                32.5,
            )
        }
        // Stay for the regular's nod. The first receipt and the pinch
        // in both performances keep their original timing.
        Sale::Thanks if t < 78. || (sim.hero_build.pantry.lotus_receipts >= 2 && t < 100.) => {
            taste(x, z, t, false)
        }
        Sale::Thanks => shot(x, z, [0.492, 1.577, 0.577], [-0.034, 1.559, -0.666], 24.1),
        _ => portrait(x, z, guest, ease(t, 5., 133.)),
    };
    Some(pose)
}

// Ease the ordinary orthographic frame onto the two people. This is a
// projection offset, never a change to the player's stored camera targets.
// A manual orbit, zoom or view change wins for the rest of this exchange.
#[derive(Default)]
pub(crate) struct StreetView {
    progress: f32,
    manual: bool,
}

impl StreetView {
    pub(crate) fn dismiss(&mut self) {
        self.manual = true;
    }

    /// Ease the street-side lens just to the west of the green canopy.
    /// Use the same angle for projection, input and the recorded bearing.
    /// Keep a player-selected side view on its own axis.
    pub(crate) fn bearing(&self, orbit: f32) -> f32 {
        let natural = ease(orbit.cos(), 0.76, 0.99);
        orbit - 0.154 * natural * ease(self.progress, 0., 1.)
    }

    pub(crate) fn frame(&mut self, phase: Sale, dt: f32, focus: Vec3, zoom: f32) -> (Vec3, f32) {
        if phase == Sale::Ready {
            self.manual = false;
        }
        let serving = matches!(
            phase,
            Sale::Quote | Sale::Align | Sale::Replate | Sale::Handover | Sale::Thanks
        );
        let speed = if serving && !self.manual {
            1. / 0.74
        } else {
            -1. / 0.53
        };
        self.progress = (self.progress + dt.clamp(0., 0.067) * speed).clamp(0., 1.);
        if self.progress == 0. {
            return (focus, zoom);
        }
        let w = ease(self.progress, 0., 1.);
        let point = Vec3::new(metres(shop::X) - 0.064, 0.89, metres(shop::Z) - 0.025);
        // A guest can stop at either end. Widen while that guest is a
        // step back from the dish so the control line stays below them.
        let across = focus.xz().distance(point.xz());
        let close = (0.182 * zoom.sqrt()).clamp(0.179, 0.266) + 0.073 * ease(across, 1.10, 1.68);
        // Interpolate projected size, avoiding a fast push at the end.
        (
            focus.lerp(point, 0.72 * w),
            zoom / (1. + (zoom / close - 1.) * w),
        )
    }
}

#[derive(Default)]
pub(crate) struct Conversation {
    previous: Option<(CameraMode, Option<f32>)>,
    dismissed: bool,
}

impl Conversation {
    pub(crate) fn update(
        &mut self,
        pose: &mut Option<ArchVizPose>,
        mode: &mut CameraMode,
        cin: &mut CinemaScopeState,
        next: Option<ArchVizPose>,
        override_view: bool,
    ) {
        if override_view {
            self.dismissed = next.is_some();
        }
        if next.is_none() {
            self.dismissed = false;
        }
        if let Some(lens) = next
            && cin.active
            && !self.dismissed
        {
            self.previous.get_or_insert((*mode, cin.dof_focal_override));
            *mode = CameraMode::ArchVizPerspective;
            *pose = Some(lens);
            cin.dof_focal_override =
                Some(Vec3::from_array(lens.eye_pos).distance(Vec3::from_array(lens.look_target)));
        } else if let Some((saved, focus)) = self.previous.take() {
            if !override_view {
                *mode = saved;
            }
            *pose = None;
            cin.dof_focal_override = focus;
        }
    }
}

/// A framing mark at the counter stays still as the actor nods. Keep
/// the camera there, but focus on the two corneas in camera space. For
/// fixed lens settings the blur diameter is proportional to |1 - f/z|.
/// The harmonic mean of the two depths equalises that error.
fn iris_plane([left, right]: [f32; 2], mark: f32) -> Option<f32> {
    if ![left, right]
        .iter()
        .all(|&d| (0.65..=2.).contains(&d) && (mark - d).abs() < 0.18)
        || (left - right).abs() > 0.09
    {
        return None;
    }
    Some(2. * left * right / (left + right))
}

// The background blur gather can sample across the foreground silhouette.
// Set the far blur in proportion to the image. Keep one continuous lens
// response across a shallow nod instead of switching stops at 1.2 metres.
fn limit_portrait_blur(dof: &mut crate::DepthOfField, fov: f32, height: u32) {
    if height == 0
        || !(0.1..=0.50).contains(&fov)
        || !(0.001..=0.10).contains(&dof.sensor_height)
        || !(0.65..=2.).contains(&dof.focal_distance)
    {
        return;
    }
    let f = 0.5 * dof.sensor_height / (0.5 * fov).tan();
    let scale = f * f / (dof.sensor_height * (dof.focal_distance - f));
    if !scale.is_finite() || scale <= 0. {
        return;
    }
    let stop = (scale / 0.0185).clamp(3.6, 5.6);
    let limit = (height as f32 * 0.0076).clamp(3.25, 9.5);
    dof.aperture_f_stops = dof.aperture_f_stops.max(stop);
    dof.max_circle_of_confusion_diameter = dof.max_circle_of_confusion_diameter.min(limit);
}

pub(crate) fn focus_portrait(
    sim: Res<crate::SimRes>,
    cinema: Res<CinemaScopeState>,
    actors: Query<&super::performance::Performer>,
    globals: Query<&GlobalTransform>,
    mut camera: Query<
        (
            &GlobalTransform,
            &Projection,
            &Camera,
            &mut crate::DepthOfField,
        ),
        crate::PlayCamera,
    >,
) {
    let s = &sim.0;
    if !cinema.active
        || s.active_region != jianghu_world::WorldRegionId::QingheTown
        || s.counter.phase == Sale::Ready
        || s.counter_server().is_none()
    {
        return;
    }
    // Only Zhang's deliberately framed singles use a field of view
    // this narrow. The dish, the pair and the buyer have other marks.
    let Some(mark) = cinema.dof_focal_override else {
        return;
    };
    let Ok((tf, Projection::Perspective(lens), view, mut dof)) = camera.single_mut() else {
        return;
    };
    if lens.fov > 26_f32.to_radians() {
        return;
    }
    let Some(pair) = actors
        .iter()
        .find(|actor| actor.seller)
        .and_then(|actor| actor.corneas(&globals))
    else {
        return;
    };
    let depths = pair.map(|eye| (eye - tf.translation()).dot(*tf.forward()));
    if let Some(focus) = iris_plane(depths, mark) {
        dof.focal_distance = focus;
        if let Some(size) = view.physical_viewport_size() {
            limit_portrait_blur(&mut dof, lens.fov, size.y);
        }
    }
}

// The camera can be dismissed while a sale is still active. Check its
// actual mark every frame, including when returning to a free perspective.
pub(crate) fn at_counter_lens(
    sim: &SimWorld,
    rig: &crate::CameraRig,
    mode: &CameraMode,
    cin: &CinemaScopeState,
) -> bool {
    sim.active_region == jianghu_world::WorldRegionId::QingheTown
        && sim.counter.phase != Sale::Ready
        && mode.is_archviz()
        && rig.archviz_pose.is_some()
        && cin.active
        && cin
            .dof_focal_override
            .is_some_and(|m| m.is_finite() && m > 0.)
}

// Lend one distant cascade to the shop's key light only for a close
// view. The same number of 2D shadow layers covers the whole pass.
// Save and restore the exact previous settings, including user overrides.
pub(crate) struct ShadowScale {
    sun: bevy::light::CascadeShadowConfig,
    sun_depth_bias: f32,
    radius: f32,
    occluder: f32,
    key_shadows: Option<bool>,
    thickness: f32,
    length: f32,
}

impl ShadowScale {
    fn switch(
        saved: &mut Option<Self>,
        close: bool,
        key: Option<&mut SpotLight>,
        (sun, bias): (&mut bevy::light::CascadeShadowConfig, &mut f32),
        ao: &mut bevy::pbr::ScreenSpaceAmbientOcclusion,
        shadow: &mut bevy::pbr::ContactShadows,
    ) {
        if close == saved.is_some() {
            return;
        }
        if close {
            let borrow =
                sun.bounds.len() > 2 && key.as_ref().is_some_and(|spot| !spot.shadow_maps_enabled);
            let near = bevy::light::CascadeShadowConfigBuilder {
                num_cascades: sun.bounds.len() - usize::from(borrow),
                minimum_distance: 0.12,
                first_cascade_far_bound: 3.35,
                maximum_distance: 128.,
                ..default()
            }
            .build();
            *saved = Some(Self {
                sun: std::mem::replace(sun, near),
                // This is an offset in world metres. An outdoor value of
                // 8 cm is larger than the entire pastry at arm's length.
                sun_depth_bias: std::mem::replace(bias, 0.0028),
                key_shadows: key.as_ref().map(|spot| spot.shadow_maps_enabled),
                radius: std::mem::replace(&mut ao.radius, 0.148),
                occluder: std::mem::replace(&mut ao.constant_object_thickness, 0.061),
                thickness: std::mem::replace(&mut shadow.thickness, 0.008),
                length: std::mem::replace(&mut shadow.length, 0.078),
            });
            if borrow && let Some(key) = key {
                key.shadow_maps_enabled = true;
            }
        } else if let Some(old) = saved.take() {
            if let (Some(spot), Some(value)) = (key, old.key_shadows) {
                spot.shadow_maps_enabled = value;
            }
            *sun = old.sun;
            *bias = old.sun_depth_bias;
            ao.radius = old.radius;
            ao.constant_object_thickness = old.occluder;
            shadow.thickness = old.thickness;
            shadow.length = old.length;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn scale_shadows(
    sim: Res<crate::SimRes>,
    rig: Res<crate::CameraRig>,
    mode: Res<CameraMode>,
    cinema: Res<CinemaScopeState>,
    mut saved: Local<Option<ShadowScale>>,
    mut key: Query<&mut SpotLight, With<super::fixture::Bounce>>,
    mut sun: Query<
        (&mut bevy::light::CascadeShadowConfig, &mut DirectionalLight),
        With<crate::SunLight>,
    >,
    mut effects: Query<
        (
            &mut bevy::pbr::ScreenSpaceAmbientOcclusion,
            &mut bevy::pbr::ContactShadows,
        ),
        With<IsDefaultUiCamera>,
    >,
) {
    let close = at_counter_lens(&sim.0, &rig, &mode, &cinema);
    if close == saved.is_some() {
        return;
    }
    if let Ok((mut sun, mut light)) = sun.single_mut()
        && let Ok((mut ao, mut shadow)) = effects.single_mut()
    {
        ShadowScale::switch(
            &mut saved,
            close,
            key.single_mut().ok().as_deref_mut(),
            (&mut sun, &mut light.shadow_depth_bias),
            &mut ao,
            &mut shadow,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_portrait_blur_preserves_the_lash_edge_and_separates_the_shelves() {
        // Frame 569 of the continuous review. Check representative offsets
        // of the eye poles, ear and shelving using the shader formula.
        let fov = 0.43109635_f32;
        for height in [540, 720, 1080, 1440] {
            let mut d = crate::DepthOfField {
                sensor_height: 0.01866,
                aperture_f_stops: 3.2,
                focal_distance: 1.2259629,
                max_circle_of_confusion_diameter: 12.,
                ..default()
            };
            limit_portrait_blur(&mut d, fov, height);
            let f = 0.5 * d.sensor_height / (0.5 * fov).tan();
            let blur = |dz: f32| {
                let scale = f * f / (d.sensor_height * d.aperture_f_stops);
                let depth = d.focal_distance + dz;
                let px = height as f32 * scale * dz.abs() / (depth * (d.focal_distance - f));
                px.min(d.max_circle_of_confusion_diameter)
            };
            assert!(blur(-0.02) < 0.45 && blur(0.02) < 0.45);
            assert!(blur(0.085) < 1.8);
            assert!(blur(0.48) > 2.6);
            assert!(blur(4.) <= 9.5);
            // A deliberately sharper lens must not be relaxed.
            d.aperture_f_stops = 8.;
            d.max_circle_of_confusion_diameter = 0.;
            limit_portrait_blur(&mut d, fov, height);
            assert_eq!(d.aperture_f_stops, 8.);
            assert_eq!(d.max_circle_of_confusion_diameter, 0.);
        }
    }

    #[test]
    fn qinghe_portrait_focus_follows_the_nod_without_moving_the_frame() {
        // Camera-space metres from the first acknowledgment. A fixed
        // mark puts the nearer eye over nine centimetres off focus.
        for (a, b, mark) in [(1.26085, 1.28337, 1.35186), (1.11768, 1.15080, 1.19740)] {
            let at = iris_plane([a, b], mark).unwrap();
            assert!((a..=b).contains(&at));
            assert!(((at / a - 1.) - (1. - at / b)).abs() < 1.0e-6);
            assert!((at - a) * 4. < mark - a);
            assert_eq!(Some(at), iris_plane([b, a], mark));
        }
        for bad in [[-1., -1.], [1.22, 1.36], [f32::NAN, 1.2], [1.5, 1.54]] {
            assert!(iris_plane(bad, 1.25).is_none());
        }
    }

    #[test]
    fn qinghe_leave_time_for_the_regular_to_answer_before_returning_to_zhang() {
        let mut s = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        s.counter.phase = Sale::Thanks;
        let (x, z) = (metres(shop::X), metres(shop::Z));
        for (receipts, hold) in [(1, 78), (2, 100), (u16::MAX, 100)] {
            s.hero_build.pantry.lotus_receipts = receipts;
            for t in 18..=131 {
                s.counter.elapsed = t;
                let lens = counter_pose(&s).unwrap();
                let buyer = taste(x, z, f32::from(t), false);
                assert_eq!(
                    lens.eye_pos == buyer.eye_pos,
                    t < hold,
                    "{receipts} orders at {t}"
                );
            }
        }
    }

    #[test]
    fn qinghe_bite_fits_between_the_mattes_from_lift_to_acknowledgement() {
        // Metre-space marks reconstructed from the posed joints. Include
        // the lotus radius and a full finger below the centre of the pinch.
        for alt in [false, true] {
            for (t, x, y, z, eye_height) in [
                (18., -0.176, 1.199, 0.108, 1.511),
                (26., -0.148, 1.308, 0.195, 1.551),
                (41., -0.046, 1.493, 0.428, 1.629),
                (60., 0.019, 1.565, 0.607, 1.653),
                (77., -0.008, 1.517, 0.554, 1.654),
            ] {
                let lens = taste(0., 0., t, alt);
                let eye = Vec3::from_array(lens.eye_pos);
                let axis = (Vec3::from_array(lens.look_target) - eye).normalize();
                let right = axis.cross(Vec3::Y).normalize();
                let up = right.cross(axis);
                for p in [
                    Vec3::new(x, y - 0.041, z),
                    Vec3::new(x, y + 0.033, z),
                    Vec3::new(0., eye_height, 0.58),
                ] {
                    let d = p - eye;
                    let scale = axis.dot(d) * (lens.fov_deg.to_radians() * 0.5).tan();
                    assert!(
                        scale > 0.
                            && up.dot(d).abs() / scale < 0.677
                            && right.dot(d).abs() / scale < 1.66,
                        "{alt} {t} {p:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn qinghe_camera_keeps_people_and_serving_in_frame_across_the_counter() {
        let lens = pair(0., 0.);
        let eye = Vec3::from_array(lens.eye_pos);
        let axis = (Vec3::from_array(lens.look_target) - eye).normalize();
        let right = axis.cross(Vec3::Y).normalize();
        let up = right.cross(axis);
        let project = |p: Vec3| {
            let d = p - eye;
            let depth = axis.dot(d);
            assert!(depth > 0.);
            Vec2::new(right.dot(d), up.dot(d)) / (depth * (0.5 * lens.fov_deg.to_radians()).tan())
        };
        let framed = |p| {
            let s = project(p).abs();
            assert!(s.x < 1.68 && s.y < 0.74, "{p:?} -> {s:?}");
        };
        for x in [-0.09, 0.09] {
            framed(Vec3::new(x, 1.865, -0.72));
            framed(Vec3::new(-0.19 + x, 1.045, 0.118));
        }
        for ix in -71..=71 {
            for iz in (343..=1416).step_by(10) {
                let guest = Vec2::new(metres(ix * 10), metres(iz));
                for travel in [0., 1.] {
                    let lens = portrait(0., 0., guest, travel);
                    let from = Vec3::from_array(lens.eye_pos).xz();
                    let to = Vec3::from_array(lens.look_target).xz();
                    let along = (from - to).normalize();
                    let cross = along.perp_dot(guest - to);
                    assert!(cross.abs() >= 0.374, "{guest} at {from}");
                    assert!(from.x > -1.24 && from.y > 0.13);
                }
                if in_pair(guest) {
                    for dx in [-0.117, 0.117] {
                        framed(Vec3::new(guest.x + dx, 1.857, guest.y));
                    }
                }
            }
        }
        // A second face at the staff approach must not coincide
        // with the buyer's silhouette, including the topknot.
        for x in [1.90, 2.22] {
            for z in [0.31, 0.57] {
                assert!(project(Vec3::new(x, 1.68, z)).x > 1.80);
            }
        }
        // Bound the sloping brim that used to hide the counter.
        for x in [-1.44, -1.25] {
            for z in [1.17, 1.34] {
                for k in 0..48 {
                    let a = std::f32::consts::TAU * k as f32 / 48.;
                    for (r, y) in [(0., 1.621), (0.12, 1.57), (0.24, 1.53)] {
                        let v = Vec3::new(x + r * a.cos(), y, z + r * a.sin());
                        if axis.dot(v - eye) > 0. {
                            assert!(project(v).y < -0.75);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn qinghe_street_frame_keeps_the_exchange_above_the_receipt() {
        let mut view = StreetView::default();
        let origin = Vec3::new(metres(shop::X), 0., metres(shop::Z));
        for x in [-0.71, -0.35, 0., 0.35, 0.71] {
            for z in [0.75, 1., 1.21, 1.416] {
                let guest = origin + Vec3::new(x, 0.9, z);
                for _ in 0..48 {
                    view.frame(Sale::Quote, 1. / 60., guest, 0.55);
                }
                let (focus, scale) = view.frame(Sale::Quote, 0., guest, 0.55);
                let axis =
                    -(Quat::from_rotation_y(view.bearing(0.)) * crate::CAMERA_OFFSET).normalize();
                let right = axis.cross(Vec3::Y).normalize();
                let up = right.cross(axis);
                let h = crate::VIEW_HEIGHT * scale * 0.5;
                // At 540p the top of the receipt is 4% + 88 design
                // units above the bottom edge. Leave the feet clear.
                for at in [
                    Vec3::new(x, 2.03, z),
                    Vec3::new(x, 0., z + 0.10),
                    Vec3::new(0.14, 1.84, -0.8),
                    Vec3::new(-0.25, 1.11, 0.06),
                    Vec3::new(-0.20, 1.1, -0.23),
                ] {
                    let d = origin + at - focus;
                    assert!(
                        (-0.64..0.80).contains(&(d.dot(up) / h)) && d.dot(right).abs() < h,
                        "{at:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn qinghe_street_frame_is_reversible_and_manual_camera_wins() {
        for zoom in [0.55, 1., 3.8] {
            let mut view = StreetView::default();
            let start = Vec3::new(18.3, 0.90, 6.4);
            let dt = 1. / 60.;
            let mut last = zoom;
            for _ in 0..48 {
                let frame = view.frame(Sale::Quote, dt, start, zoom);
                assert!(frame.1 <= last && frame.1 >= 0.178);
                assert!(frame.0.distance(start) < 1.2);
                last = frame.1;
            }
            let close = view.frame(Sale::Handover, dt, start, zoom);
            assert!((close.1 - (0.182 * zoom.sqrt()).clamp(0.179, 0.266)).abs() < 1e-5);
            assert!((view.bearing(0.) + 0.154).abs() < 1e-5);
            assert_eq!(
                view.bearing(std::f32::consts::FRAC_PI_4),
                std::f32::consts::FRAC_PI_4
            );
            assert_eq!(close, view.frame(Sale::Thanks, 0., start, zoom));
            view.dismiss();
            for _ in 0..38 {
                view.frame(Sale::Thanks, dt, start, zoom);
            }
            assert_eq!(view.frame(Sale::Thanks, dt, start, zoom), (start, zoom));
            assert_eq!(view.bearing(0.), 0.);
            assert_eq!(view.frame(Sale::Ready, dt, start, zoom), (start, zoom));
            for _ in 0..8 {
                view.frame(Sale::Quote, dt, start, zoom);
            }
            assert!(view.frame(Sale::Quote, dt, start, zoom).1 < zoom);
            for _ in 0..12 {
                view.frame(Sale::Ready, dt, start, zoom);
            }
            assert_eq!(view.frame(Sale::Ready, dt, start, zoom), (start, zoom));
        }
    }

    #[test]
    fn qinghe_close_focus_spends_the_existing_maps_and_restores_the_scene() {
        let mut saved = None;
        let mut sun = bevy::light::CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 1.,
            first_cascade_far_bound: 25.,
            maximum_distance: 310.,
            ..default()
        }
        .build();
        let old = sun.bounds.clone();
        let mut bias = 0.052;
        let mut key = SpotLight {
            shadow_maps_enabled: false,
            ..default()
        };
        let mut ao = bevy::pbr::ScreenSpaceAmbientOcclusion {
            radius: 0.73,
            constant_object_thickness: 0.33,
            ..default()
        };
        let mut cs = bevy::pbr::ContactShadows {
            linear_steps: 21,
            thickness: 0.08,
            length: 0.45,
        };
        for toggle in [true, true, false, false] {
            ShadowScale::switch(
                &mut saved,
                toggle,
                Some(&mut key),
                (&mut sun, &mut bias),
                &mut ao,
                &mut cs,
            );
            assert_eq!(
                (
                    sun.bounds.len() + usize::from(key.shadow_maps_enabled),
                    cs.linear_steps
                ),
                (4, 21)
            );
            assert_eq!(key.shadow_maps_enabled, toggle);
            assert_eq!(bias, if toggle { 0.0028 } else { 0.052 });
            if toggle {
                assert!(sun.minimum_distance < 0.13 && sun.bounds[0] < 3.5);
                assert!(cs.thickness < 0.01 && ao.radius < 0.20);
            } else {
                assert_eq!(sun.bounds, old);
                assert_eq!(
                    (
                        sun.minimum_distance,
                        ao.radius,
                        ao.constant_object_thickness
                    ),
                    (1., 0.73, 0.33)
                );
                assert_eq!((cs.length, cs.thickness), (0.45, 0.08));
            }
        }
    }

    #[test]
    fn qinghe_camera_is_optional_and_releases_exactly_once() {
        let mut state = Conversation::default();
        let mut mode = CameraMode::IsometricOrtho;
        let mut cin = CinemaScopeState {
            dof_focal_override: Some(11.),
            ..default()
        };
        let next = Some(shot(0., 0., [0., 1., 1.], [0., 1., 0.], 36.));
        let mut pose = None;
        state.update(&mut pose, &mut mode, &mut cin, next, false);
        assert!(pose.is_none() && !mode.is_archviz());
        cin.active = true;
        state.update(&mut pose, &mut mode, &mut cin, next, false);
        assert!(pose.is_some() && mode.is_archviz());
        assert_eq!(cin.dof_focal_override, Some(1.));
        state.update(&mut pose, &mut mode, &mut cin, next, false);
        state.update(&mut pose, &mut mode, &mut cin, None, false);
        assert!(pose.is_none() && !mode.is_archviz());
        assert_eq!(cin.dof_focal_override, Some(11.));
        state.update(&mut pose, &mut mode, &mut cin, next, false);
        mode = mode.toggle();
        state.update(&mut pose, &mut mode, &mut cin, next, true);
        state.update(&mut pose, &mut mode, &mut cin, next, false);
        assert!(!mode.is_archviz() && pose.is_none());
        state.update(&mut pose, &mut mode, &mut cin, None, false);
        state.update(&mut pose, &mut mode, &mut cin, next, false);
        assert!(mode.is_archviz() && pose.is_some());
        cin.active = false;
        state.update(&mut pose, &mut mode, &mut cin, next, false);
        assert!(!mode.is_archviz() && pose.is_none());
    }
}
