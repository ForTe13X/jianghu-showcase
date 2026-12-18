//! One baked set of surfaces for the street, dialogue and the map.
//! Coordinates here are fractions of the drawing, with y increasing down.
//! The grain follows the brush. It does not change with the game clock.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub(crate) struct Ink {
    pub wash: Handle<Image>,
    pub stroke: Handle<Image>,
    pub seal: Handle<Image>,
    pub rule: Handle<Image>,
    pub rim: Handle<Image>,
    pub needle: Handle<Image>,
}

pub(crate) fn paint(
    images: &mut Assets<Image>,
    width: u32,
    height: u32,
    sample: impl Fn(f32, f32) -> [u8; 4],
) -> Handle<Image> {
    let mut data = Vec::with_capacity(width as usize * height as usize * 4);
    for j in 0..height {
        let v = (j as f32 + 0.5) / height as f32;
        for i in 0..width {
            data.extend(sample((i as f32 + 0.5) / width as f32, v));
        }
    }
    images.add(Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ))
}

pub(crate) fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let p = ((x - a) / (b - a)).clamp(0., 1.);
    p * p * (3. - 2. * p)
}

fn pigment(ink: [u8; 3], deposit: f32, light: f32) -> [u8; 4] {
    let channel = |c: u8| (f32::from(c) * light).round() as u8;
    [
        channel(ink[0]),
        channel(ink[1]),
        channel(ink[2]),
        (deposit * 255.).round() as u8,
    ]
}

fn wash(x: f32, v: f32, centered: bool) -> [u8; 4] {
    // Several overlapping pulls. At the end of the stroke there is
    // just enough ink left for individual bristles to register.
    let y = v + (x - 0.48) * 0.021 + 0.009 * (14. * x + 2.5 * v).sin();
    let rake = (y * 567. + (x * 21. + y * 92.).cos()).sin()
        + 0.5 * (y * 234. + x * 15.).sin()
        + 0.72 * (y * 91. - x * 7.).cos();
    let d = if centered { (x - 0.5).abs() * 2. } else { x };
    let tip = d + 0.018 * rake + 0.025 * (y * 39. + 4. * x).sin();
    let edge = 2. * (y - 0.5).abs() - 0.018 * rake - 0.024 * (x * 19. + v).cos();
    let load = if centered {
        0.70 * ramp(0.98, 0.70, tip) * ramp(1., 0.67, edge)
            + 0.23 * ramp(0.95, 0.75, d) * ramp(0.86, 0.79, edge)
            + 0.066 * ramp(0.995, 0.74, d)
    } else {
        0.64 * ramp(1., 0.35, tip) * ramp(1.06, 0.50, edge)
            + 0.19 * ramp(1.04, 0.36, d) * ramp(1., 0.62, edge)
    };
    let texture = 0.93 + 0.047 * rake + 0.1 * (x * 5. - y * 3.).cos();
    pigment([17, 32, 32], load, texture)
}

// A carmine impression with a broken ink edge and a fine double return.
fn impression(u: f32, v: f32) -> [u8; 4] {
    let x = (u - 0.5) * 2.;
    let y = (v - 0.5) * 2.;
    let fibre =
        (27. * x + 43. * y).cos() + (95. * y - 58. * x).sin() + (33. * x * y + 45. * x).cos();
    let d = (x + 0.026 * y).abs().max((y - 0.024 * x).abs()) + fibre * 0.012;
    let wear = 1. - 0.65 * ramp(1.67, 2.48, fibre) * ramp(0.6, 0.9, d);
    let ink = if (0.76..0.81).contains(&d) || d > 0.914 {
        [249, 206, 145]
    } else {
        [179, 52, 35]
    };
    pigment(ink, ramp(0.99, 0.95, d) * wear, 0.99 + fibre * 0.048)
}

// Two long tapering lines meet a six-petal lotus. Keep it optically
// centred with the type, even where the left and right flecks differ.
fn divider(u: f32, v: f32) -> [u8; 4] {
    let x = (u - 0.5) * 52.;
    let y = (v - 0.5) * 2.;
    let ray = ramp(25.9, 5., x.abs()) * ramp(0.16, 0.01, y.abs()) * ramp(0.78, 1.35, x.abs());
    let r = x.hypot(y);
    let petals = 0.61 + 0.212 * (6. * x.atan2(y)).cos();
    let line = ramp(0.15, 0.05, (r - petals).abs()) + ramp(0.26, 0.15, r);
    let drop = ramp(0.25, 0.11, (x.abs() - 1.42).hypot(y));
    pigment([245, 204, 131], ray.max(line).max(drop), 1.)
}

// A copper mirror, 24 divisions, with an enamel registration mark
// at north. The visible patch of the map sits within the first rim.
fn compass(u: f32, v: f32) -> [u8; 4] {
    let x = (u - 0.5) * 2.;
    let y = (v - 0.5) * 2.;
    let r = x.hypot(y);
    if !(0.755..1.).contains(&r) {
        return [0; 4];
    }
    let shade = 1. - 0.16 * y - 0.12 * x;
    let line = |axis: f32, half: f32| ramp(half + 0.006, half - 0.006, (r - axis).abs());
    let grain = 0.04 * (53. * x + 81. * y).sin();
    if r < 0.82 {
        return pigment([14, 29, 29], 0.58 * ramp(0.755, 0.82, r), 1.);
    }
    if r > 0.959 {
        return pigment([7, 20, 21], 0.7 * ramp(1., 0.96, r), 1.);
    }
    let angle = x.atan2(-y);
    let major = ((angle * 6.).cos()).abs();
    let minor = ((angle * 12.).sin()).abs();
    let main_mark = ramp(0.14, 0.045, minor) * ramp(0.847, 0.883, r) * ramp(0.935, 0.918, r);
    let cardinal = ramp(0.95, 0.999, (angle * 4.).cos());
    let accent = (x.abs() + (y + 0.885).abs() * 0.82).abs();
    let ornate = (0.42 * line(0.831, 0.010))
        .max(0.88 * line(0.948, 0.010))
        .max(main_mark * (0.25 + major * 0.51))
        .max(line(0.884, 0.022) * cardinal);
    let gold = |dark: u8, light: u8| (dark as f32 + ornate * f32::from(light - dark)) as u8;
    let metal = if accent < 0.037 {
        [237, 99, 59]
    } else {
        [gold(26, 231), gold(40, 193), gold(36, 129)]
    };
    pigment(metal, 0.89 + 0.1 * ornate, shade + grain)
}

// The point faces east when the simulation yaw is zero.
fn needle(u: f32, v: f32) -> [u8; 4] {
    let x = u * 2. - 1.;
    let y = v * 2. - 1.;
    let edge = (y.abs() + x * 0.426 - 0.38).max(-x - 0.27 - y.abs() * 0.59);
    if edge > 0.20 {
        return [0; 4];
    }
    if edge > 0.018 {
        return pigment([13, 27, 28], ramp(0.20, 0.025, edge), 1.);
    }
    let face = if edge > -0.075 {
        [248, 198, 112]
    } else if y < 0. {
        [255, 248, 212]
    } else {
        [225, 139, 55]
    };
    pigment(face, 1., 1.)
}

impl Ink {
    pub(crate) fn new(images: &mut Assets<Image>) -> Self {
        Self {
            wash: paint(images, 576, 144, |x, y| wash(x, y, false)),
            stroke: paint(images, 960, 192, |x, y| wash(x, y, true)),
            seal: paint(images, 96, 96, impression),
            rule: paint(images, 624, 24, divider),
            rim: paint(images, 384, 384, compass),
            needle: paint(images, 60, 60, needle),
        }
    }
}

/// An amber pendant with a jade centre and a dark keyline, readable
/// against the paving and the shop eaves at a sixteen-pixel height.
pub(crate) fn pendant(images: &mut Assets<Image>) -> Handle<Image> {
    paint(images, 66, 48, |u, v| {
        let x = (u - 0.5).abs() * 22.;
        let y = v * 16.;
        let bead = (x + (y - 5.).abs() * 0.94) - 3.6;
        let wing = (y + 0.76 * x - 12.1).abs() - (1.85 - 0.16 * x).max(0.);
        let d = bead.min(wing.max(x - 9.));
        let ink = if d > 0. {
            [23, 28, 24]
        } else if bead < -1.45 {
            [104, 231, 207]
        } else if y + 0.76 * x > 12.3 {
            [233, 154, 62]
        } else {
            [255, 234, 165]
        };
        pigment(ink, ramp(1.56, 0.56, d), 1.)
    })
}
