//! Local creases and facial hair for the shared 72-joint skin projection.
//! Coordinates are millimetres on tools/art/citizen_face.py's frontal sheet.
//! Evaluate the strokes once per sheet, before mipmapping. Never shade the
//! palm, neck, nape or ear patch with the marks on the face.

pub(super) const SIDE: usize = 256;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) struct Finish {
    wear: u8,
    trim: u8,
}

impl Finish {
    pub(super) fn new(weathering: u8, style: u8) -> Self {
        Self {
            wear: (weathering.saturating_add(28) / 55).min(3),
            trim: match style {
                // The first four styles reserve the upper lip and chin for bare skin.
                // Vary the silhouette even between neighbouring trim indices.
                4..=15 => 1 + (style - 4) % 4,
                _ => 0,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Stroke {
    offset: usize,
    crease: f32,
    trim: [f32; 5],
}

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let s = ((x - a) / (b - a)).clamp(0., 1.);
    s * s * (3. - 2. * s)
}

fn band(t: f32, w: f32) -> f32 {
    ramp(w, 0., t.abs())
}

fn stroke(x: f32, y: f32, offset: usize) -> Option<Stroke> {
    let a = x.abs();
    if a > 68. || !(1507.0..=1669.0).contains(&y) {
        return None;
    }
    let ripple = 0.26 * (x * 0.78 + y * 0.47).sin();
    // A warm half-tone beneath the eye, a fine lit lower rim and
    // outward fan of crow's feet. Keep the mobile lid and iris intact.
    let mut crease = 0.;
    if (1593.0..=1634.0).contains(&y) {
        let d = y - 1608.0 - 0.015 * (a - 31.).powi(2) + ripple;
        let mask = band(a - 32., 22.);
        crease +=
            (0.22 * band(d, 2.35) + 0.085 * band(d - 2.5, 5.) - 0.10 * band(d + 2.1, 1.8)) * mask;
        let tail = ramp(45., 49., a) * ramp(64., 50., a);
        for m in [-0.57, -0.25, 0.24] {
            crease += 0.30 * tail * band(y - 1619. - (a - 45.) * m + ripple, 1.65);
        }
    }
    if y > 1649.0 {
        for line in [1653., 1660., 1666.] {
            let d = y - line + 2.2 * ((x + line) * 0.073).sin() + ripple;
            crease += (0.15 * band(d, 1.62) - 0.052 * band(d + 1.65, 1.68)) * band(a, 44.);
        }
    }
    // The path runs from the wing of the nose around the mouth corner.
    if (1541.0..=1591.0).contains(&y) {
        let d = a - 31. + (1555. - y).powi(2) * 0.015 + ripple;
        let f = ramp(1590., 1582., y) * ramp(1541., 1558., y);
        crease += f * (0.22 * band(d, 3.) + 0.13 * band(d + 3., 6.) - 0.064 * band(d - 3.4, 2.8));
    }
    // Vary strand lengths as well as value. Avoid a repeating screen
    // pattern on the lower chin as the jaw opens and closes.
    let comb = a + 0.17 * (y - 1553.) + 0.003 * a * (y - 1543.) + (0.28 * x + 0.18 * y).sin();
    let striae = 0.45 * (comb * 1.86).sin()
        + 0.36 * (comb * 2.137 + 0.15 * x).sin()
        + 0.19 * (y * 0.82 + x * 1.77).cos();
    let tip = y + 1.18 * striae;
    let tuft = 0.91 + 0.083 * striae;
    let part = ramp(0.0, 3.9, a);
    let arc = tip - 1574.1 + 0.014 * (a - 6.).powi(2);
    let fine = part * ramp(34., 15., a) * band(arc + 1., 5.4 - 0.056 * a.min(44.)) * tuft;
    let full = part
        * ramp(39., 23., a)
        * ramp(7.1, 2., arc)
        * ramp(-7.4, -1.8, arc + 0.18 * (a - 23.).max(0.))
        * tuft;
    let arches =
        part * ramp(37.5, 30., a) * band(arc + 0.021 * (a - 10.).max(0.).powi(2), 7.6) * tuft;
    let point = (a - 3. - (tip - 1518.) * 0.31).max(0.);
    let down = tip - 1546. - 0.04 * (a - 9.).powi(2);
    let soul = ramp(16., 3., a) * ramp(1551., 1544., tip) * ramp(1530., 1543., tip);
    let goatee = ramp(12., 0., point)
        * ramp(0., -10., down)
        * ramp(1507., 1522., tip)
        * ramp(1551., 1537., tip)
        * tuft;
    let edge = ramp(1507., 1519., tip) * ramp(64., 48., a);
    let sideburn = ramp(23., 48., a) * ramp(1588., 1558., tip) * ramp(1535., 1558., tip);
    let neckline = 1534. + 0.015 * (a - 5.).powi(2);
    let jaw = (ramp(11., -4., tip - neckline).max(sideburn) * edge).max(soul * 0.86) * tuft;
    let collar = ramp(26., 5., a)
        * ramp(4., -9., down)
        * ramp(1512., 1525., tip)
        * ramp(1549., 1538., tip)
        * tuft
        * (0.85 + 0.15 * band(a, 19.));
    let trim = [
        0.,
        fine,
        arches.max(goatee.max(soul * tuft)),
        full.max(jaw),
        fine.max(collar),
    ];
    (crease != 0. || trim[1..].iter().any(|k| *k > 0.)).then_some(Stroke {
        offset,
        crease,
        trim,
    })
}

pub(super) struct Brush(Vec<Stroke>);

impl Default for Brush {
    fn default() -> Self {
        let marks = (0..SIDE * SIDE)
            .filter_map(|i| {
                let x = ((i % SIDE) as f32 + 0.5) / SIDE as f32;
                let y = ((i / SIDE) as f32 + 0.5) / SIDE as f32;
                stroke(224. * (x - 0.5), 1738. - 250. * y, 4 * i)
            })
            .collect();
        Self(marks)
    }
}

impl Brush {
    pub(super) fn apply(&self, rgba: &mut [u8], finish: Finish) {
        let fade = f32::from(finish.wear) / 3.;
        let grey = fade * fade;
        let ink = [27. + 84. * grey, 26. + 85. * grey, 26. + 87. * grey];
        for m in &self.0 {
            let line = 1. - m.crease * fade;
            let density = m.trim[usize::from(finish.trim)];
            for (v, target) in rgba[m.offset..m.offset + 3].iter_mut().zip(ink) {
                let base = f32::from(*v) * line;
                *v = (base + (target - base) * density).round() as u8;
            }
        }
    }
}
