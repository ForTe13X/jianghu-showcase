//! Street-counter presentation. All beats sample the same fixed-step
//! service record. Geometry and camera don't move the actors or the order.
use bevy::prelude::*;
use jianghu_sim::{
    SimWorld,
    sim::confection::{Counter, GIVE_TICK, SLIDE_TICK, Sale, TASTE_TICK},
};
use jianghu_world::{WorldRegionId, qinghe as shop};

mod fixture;
pub(crate) mod lens;
mod lotus;
pub(crate) mod performance;
mod reserve;

pub(crate) use fixture::{Serving, reflected_light, show_serving, spawn};

pub(super) fn metres(mm: i32) -> f32 {
    mm as f32 * 0.001
}
fn point(x: i32, y: i32, z: i32) -> Vec3 {
    Vec3::new(metres(x), metres(y), metres(z))
}

fn ease(x: f32, start: f32, end: f32) -> f32 {
    let a = ((x - start) / (end - start)).clamp(0., 1.);
    a * a * (3. - 2. * a)
}

#[derive(Clone, Copy)]
struct Beat {
    // Signed time around the transfer. Serving starts at zero. The
    // acknowledgement continues with the same clock after settlement.
    tick: f32,
    slide: f32,
    chef: f32,
    buyer: f32,
    lift: f32,
    bite: f32,
    plate: Vec3,
    replate: Option<reserve::Replate>,
}

impl Beat {
    fn new(counter: Counter) -> Self {
        let t = match counter.phase {
            Sale::Handover => f32::from(counter.elapsed),
            Sale::Thanks => f32::from(GIVE_TICK + counter.elapsed),
            _ => -1.,
        };
        let bite = f32::from(GIVE_TICK + TASTE_TICK);
        let slide = ease(t, f32::from(SLIDE_TICK), 85.) * (1. - ease(t, 125., 168.));
        let plate = point(shop::PLATE_X, shop::CASE_TOP, shop::PLATE_START)
            + Vec3::Z * metres(shop::PLATE_END - shop::PLATE_START) * slide;
        let replate = reserve::Replate::new(counter);
        Self {
            tick: t,
            slide,
            plate,
            replate,
            // Keep control of the arm until the fingers have cleared the
            // near edge. Blending straight to idle pulled them through it.
            chef: replate.map_or_else(
                || ease(t, 3., 30.) * (1. - ease(t, 188., 228.)),
                |r| r.reach,
            ),
            buyer: ease(t, 39., 84.) * (1. - ease(t, 210., 238.)),
            lift: ease(t, f32::from(GIVE_TICK), bite - 5.),
            bite: ease(t, bite - 9., bite) * (1. - ease(t, bite + 5., bite + 18.)),
        }
    }
    fn pastry(self) -> Vec3 {
        self.plate + Vec3::Y * 0.044
    }
    fn edge(self) -> Vec3 {
        // The gilt lip on the ceramic rises a further 0.4 mm.
        self.plate + Vec3::new(0., metres(shop::PLATE_HEIGHT) + 0.0004, -0.089)
    }
}

// The fitted body has one additional shape for the free fingers.
// Keep the thumb and index pads anchored as the hand closes.
pub(crate) fn grip(s: &SimWorld, seller: bool) -> f32 {
    let b = Beat::new(s.counter);
    if seller && b.replate.is_some() {
        b.chef
    } else if seller {
        ease(b.tick, 3., 29.) * (1. - ease(b.tick, 188., 218.))
    } else {
        ease(b.tick, 47., 82.) * (1. - ease(b.tick, 210., 234.))
    }
}

// The original 10 morph targets include a broad teeth smile and open
// jaw on import. Build a relaxed mouth and an asymmetric response.
// Each envelope is a phrase in the HUD. No synthetic speech clock.
pub(crate) fn expression(s: &SimWorld, seller: bool) -> [f32; 10] {
    let c = s.counter;
    let t = f32::from(c.elapsed);
    let pulse = |mid: f32, w: f32| 1. - ease((t - mid).abs(), 0., w);
    let repeat = s.hero_build.pantry.lotus_receipts > 0;
    let mut face = [0.; 10];
    face[0] = crate::actors::presence::blink(s.tick, if seller { 12 } else { 7 });
    let (joy, speech, brow) = match (seller, c.phase) {
        (true, Sale::Quote) if repeat => {
            // "还照上回的?" A glance of recognition, two short beats,
            // then a closed asymmetric smile before finishing the question.
            let lift = pulse(35., 26.);
            face[0] = face[0].max(0.9 * pulse(10., 6.));
            face[5] = 0.062 * pulse(23., 5.) + 0.057 * pulse(46., 5.);
            face[8] = 0.20 * lift;
            (
                0.09 + 0.44 * pulse(35., 34.) + 0.10 * pulse(81., 51.),
                0.112 * pulse(15., 7.)
                    + 0.128 * pulse(23., 6.)
                    + 0.162 * pulse(46., 6.)
                    + 0.134 * pulse(57., 7.)
                    + 0.079 * pulse(65., 6.),
                0.40 * pulse(31., 20.) + 0.19 * pulse(62., 25.),
            )
        }
        (true, Sale::Quote) => {
            let syllable = 0.125 * pulse(14., 6.)
                + 0.176 * pulse(23., 7.)
                + 0.083 * pulse(32., 6.)
                + 0.155 * pulse(42., 7.)
                + 0.104 * pulse(52., 8.);
            face[8] = 0.048 * pulse(48., 29.);
            (
                0.09 + 0.23 * pulse(48., 50.),
                syllable,
                0.35 * pulse(19., 23.),
            )
        }
        (true, Sale::Handover) => {
            face[4] = 0.12 * pulse(48., 34.);
            (
                0.08 + 0.11 * ease(t, 75., 103.),
                0.13 * pulse(57., 8.)
                    + 0.21 * pulse(68., 7.)
                    + 0.12 * pulse(83., 7.)
                    + 0.11 * pulse(94., 8.),
                0.17 * pulse(76., 31.),
            )
        }
        (true, Sale::Thanks) => {
            // Let the customer speak first. The shopkeeper's smile reaches
            // his eyes just after he sees the bite, then settles to rest.
            face[0] = face[0].max(0.16 * pulse(98., 25.));
            face[8] = 0.065 * pulse(87., 41.);
            let smile = ease(t, 56., 92.) * (1. - ease(t, 102., 132.));
            (0.14 + 0.42 * smile, 0., 0.16 * pulse(61., 29.))
        }
        (true, Sale::SoldOut | Sale::ShortOfCash | Sale::Unable) => {
            face[6] = 0.15 * pulse(44., 39.);
            (
                0.03,
                0.14 * pulse(16., 8.) + 0.10 * pulse(31., 8.),
                0.13 * pulse(22., 25.),
            )
        }
        (false, Sale::Thanks) => {
            face[0] = face[0].max(0.68 * pulse(64., 9.));
            face[5] = 0.2 * pulse(74., 10.);
            (
                0.05 + 0.25 * pulse(106., 30.),
                0.38 * pulse(54., 16.) + 0.07 * pulse(78., 6.) + 0.04 * pulse(89., 7.),
                0.16 * pulse(105., 25.),
            )
        }
        (false, Sale::Quote) => (0.09 + 0.09 * pulse(80., 24.), 0., 0.19 * pulse(68., 21.)),
        _ => (0.07, 0., 0.045),
    };
    face[1] = joy;
    face[2] = speech;
    face[3] = brow;
    face
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_recognition_stays_in_the_greeting_and_preserves_contact_cues() {
        let mut s = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        s.counter.phase = Sale::Quote;
        let mut dist = [0f32; 10];
        for t in 1..=150 {
            s.counter.elapsed = t;
            s.hero_build.pantry.lotus_receipts = 0;
            let first = expression(&s, true);
            s.hero_build.pantry.lotus_receipts = 1;
            let later = expression(&s, true);
            for i in 0..10 {
                assert!((0.0..=1.0).contains(&later[i]));
                dist[i] = dist[i].max((first[i] - later[i]).abs());
            }
            if (30..=40).contains(&t) {
                assert_eq!(later[2], 0.);
                assert_eq!(later[5], 0.);
                assert!(later[1] > 0.48);
            }
            if t >= 135 {
                assert_eq!(first, later);
            }
        }
        assert!(dist[1] > 0.18 && dist[3] > 0.17 && dist[8] > 0.15);
        s.counter.phase = Sale::Handover;
        s.counter.elapsed = 80;
        let serving = expression(&s, true);
        s.hero_build.pantry.lotus_receipts = 0;
        assert_eq!(serving, expression(&s, true));
    }
}
