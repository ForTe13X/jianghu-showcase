//! Optical focus for close portraits after skeletal animation. Read the
//! propagated eye pivots without changing the framing or the actor.
use crate::{
    CinemaScopeState,
    actors::{PlayerSkinnedRig, presence::Presence},
    confectionery::performance::Performer,
};
use bevy::prelude::*;
use jianghu_sim::{festivals::WestPier, sim::confection::Sale};
use jianghu_world::WorldRegionId;

#[derive(Clone, Copy)]
enum Subject {
    Seller,
    Passenger,
}

impl Subject {
    fn framed(self, fov: f32, mark: f32, depths: [f32; 2]) -> Option<f32> {
        // The seller nods just in front of the counter mark. On the boat
        // the mark follows the deck, while a step and the forward lean
        // together put the nearer eye up to 38 cm in front of it.
        let (degrees, travel) = match self {
            Self::Seller => (26_f32, 0.18),
            Self::Passenger => (32_f32, 0.40),
        };
        if !(0.1..=degrees.to_radians()).contains(&fov) {
            return None;
        }
        iris_plane(depths, mark, travel)
    }
}

/// A framing mark stays still as the actor nods. Keep
/// the camera there, but focus on the two corneas in camera space. For
/// fixed lens settings the blur diameter is proportional to |1 - f/z|.
/// The harmonic mean of the two depths equalises that error.
fn iris_plane([left, right]: [f32; 2], mark: f32, travel: f32) -> Option<f32> {
    if ![left, right]
        .iter()
        .all(|&d| (0.65..=2.).contains(&d) && (mark - d).abs() < travel)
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
        || !(0.1..=0.56).contains(&fov)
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
    actors: Query<&Performer>,
    hero: Query<&Presence, With<PlayerSkinnedRig>>,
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
    if !cinema.active {
        return;
    }
    let Some(mark) = cinema
        .dof_focal_override
        .filter(|z| (0.65..=2.32).contains(z))
    else {
        return;
    };
    let s = &sim.0;
    let (subject, eyes) = match s.active_region {
        WorldRegionId::QingheTown
            if s.counter.phase != Sale::Ready && s.counter_server().is_some() =>
        {
            (
                Subject::Seller,
                actors
                    .iter()
                    .find(|actor| actor.seller)
                    .and_then(Performer::eye_nodes),
            )
        }
        WorldRegionId::LinanWestLake
            if matches!(s.festivals.west_pier, WestPier::Sailing { .. }) =>
        {
            (
                Subject::Passenger,
                hero.single().ok().and_then(Presence::eye_nodes),
            )
        }
        _ => return,
    };
    let Some(eyes) = eyes else { return };
    let Ok((tf, Projection::Perspective(lens), view, mut dof)) = camera.single_mut() else {
        return;
    };
    // In HM08 the corneal surface sits 14.92 mm along the pivot's
    // local gaze axis. A nod and a glance both move the point of focus.
    let [Some(left), Some(right)] = eyes.map(|id| {
        let eye = globals.get(id).ok()?.transform_point(Vec3::Y * 0.01492);
        Some((eye - tf.translation()).dot(*tf.forward()))
    }) else {
        return;
    };
    if let Some(focus) = subject.framed(lens.fov, mark, [left, right]) {
        dof.focal_distance = focus;
        if let Some(size) = view.physical_viewport_size() {
            limit_portrait_blur(&mut dof, lens.fov, size.y);
        }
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
            let at = iris_plane([a, b], mark, 0.18).unwrap();
            assert!((a..=b).contains(&at));
            assert!(((at / a - 1.) - (1. - at / b)).abs() < 1.0e-6);
            assert!((at - a) * 4. < mark - a);
            assert_eq!(Some(at), iris_plane([b, a], mark, 0.18));
        }
        for bad in [[-1., -1.], [1.22, 1.36], [f32::NAN, 1.2], [1.5, 1.54]] {
            assert!(iris_plane(bad, 1.25, 0.18).is_none());
        }
    }

    #[test]
    fn the_passengers_eyes_stay_sharp_during_the_push_in() {
        let lens = 31_f32.to_radians();
        for (a, b, mark) in [
            (1.4665, 1.4439, 1.701),
            (1.3413, 1.3274, 1.593),
            (1.1216, 1.1343, 1.383),
            // Measured in camera space at entry, mid shot and exit.
            // The earlier samples understated the displacement.
            (1.46573, 1.44290, 1.80174),
            (1.34351, 1.32945, 1.69752),
            (1.11786, 1.13059, 1.48610),
        ] {
            let eyes = [a, b];
            let focus = Subject::Passenger.framed(lens, mark, eyes).unwrap();
            assert!((focus - a).abs().max((focus - b).abs()) < 0.012);
            assert!(Subject::Seller.framed(0.43, mark, eyes).is_none());
            assert!(Subject::Passenger.framed(lens, mark + 0.2, eyes).is_none());
            assert!(Subject::Passenger.framed(0.78, mark, eyes).is_none());
            let mut lens_state = crate::DepthOfField {
                focal_distance: focus,
                aperture_f_stops: 3.2,
                max_circle_of_confusion_diameter: 9.,
                ..default()
            };
            limit_portrait_blur(&mut lens_state, lens, 1080);
            let f = lens_state.sensor_height / (2. * (lens * 0.5).tan());
            let scale = f * f / (lens_state.sensor_height * lens_state.aperture_f_stops);
            for z in eyes {
                let px = 1080. * scale * (1. - focus / z).abs() / (focus - f);
                assert!(px < 0.25);
            }
        }
    }
}
