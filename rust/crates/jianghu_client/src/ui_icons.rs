//! Procedural **Northern Song Ink-Wash × Gilt-Cloisonné Artistic Icon Bakery** (`96 × 96` RGBA).
//!
//! Synthesizes 29 crisp, anti-aliased artistic UI emblems directly into Bevy `Assets<Image>` at
//! startup (`< 12 ms`, 100% deterministic, zero binary asset bloat) for the *Tianlong Babu* ×
//! *Tale of Wuxia: The Pre-Sequel* Equipment Paperdoll, Hover Exposition Card, Skill Book, Gem Box,
//! Bag Stash, Curios & Cultivation Menus.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const ICON_SZ: usize = 96;

#[derive(Resource, Clone)]
pub struct WuxiaIconAtlas {
    /// 8 Song Equipment Icons (`Weapon`, `Robe`, `Headgear`, `Bracers`, `Belt`, `Boots`, `Pendant`, `Codex`).
    pub equip: [Handle<Image>; 8],
    /// 9 Faceted *Tianlong Babu* Gem Icons (`0` = empty bronze socket; `1..=8` = `JadeInlay` crystals).
    pub gems: [Handle<Image>; 9],
    /// 8 Artistic Skill & Menpai Emblem Icons (`Menpai`, `Blade`, `Element`, `Control`, `Dragon`, `SixMeridians`, `BigDipper`, `LotusBell`).
    pub skills: [Handle<Image>; 8],
    /// 4 Bag / Curio / Life Icons (`CurioSeal`, `ElixirGourd`, `CoinSycee`, `ForgeAnvil`).
    pub misc: [Handle<Image>; 4],
    /// M39 6 Painted Song Gastronomy Category Icons (`蟹酿橙/名菜`, `羊肉汤饼/面食`, `武大炊饼/小食`, `荷花酥/细点`, `眉寿黄酒/美酒`, `建盏点茶/香饮`).
    pub gastro: [Handle<Image>; 6],
}

impl WuxiaIconAtlas {
    pub fn build(images: &mut Assets<Image>) -> Self {
        let equip = [
            bake_icon(images, paint_weapon),
            bake_icon(images, paint_robe),
            bake_icon(images, paint_headgear),
            bake_icon(images, paint_bracers),
            bake_icon(images, paint_belt),
            bake_icon(images, paint_boots),
            bake_icon(images, paint_pendant),
            bake_icon(images, paint_codex),
        ];
        let gem_palettes: [([f32; 3], [f32; 3], bool); 9] = [
            ([0.24, 0.20, 0.16], [0.12, 0.10, 0.08], false), // 0: Empty Socket
            ([0.34, 0.86, 1.00], [0.06, 0.28, 0.48], true),  // 1: ColdSpring Ice
            ([1.00, 0.34, 0.22], [0.46, 0.06, 0.04], true),  // 2: CinnabarCore Ruby
            ([0.98, 0.82, 0.28], [0.44, 0.28, 0.04], true),  // 3: AzureThunder Gold
            ([0.30, 0.94, 0.56], [0.06, 0.34, 0.16], true),  // 4: BambooVenom Emerald
            ([1.00, 0.64, 0.22], [0.44, 0.20, 0.04], true),  // 5: ArmorPierce Amber
            ([0.96, 0.24, 0.44], [0.42, 0.05, 0.14], true),  // 6: VitalAmber Agate
            ([0.44, 0.96, 0.86], [0.08, 0.38, 0.34], true),  // 7: SwiftFeather Jade
            ([0.84, 0.68, 1.00], [0.28, 0.16, 0.46], true),  // 8: CalmMirror Amethyst
        ];
        let gems = std::array::from_fn(|idx| {
            let (hi, lo, filled) = gem_palettes[idx];
            bake_icon(images, |x, y| paint_gem(x, y, hi, lo, filled))
        });
        let skills = [
            bake_icon(images, paint_skill_menpai),
            bake_icon(images, paint_skill_blade),
            bake_icon(images, paint_skill_element),
            bake_icon(images, paint_skill_control),
            bake_icon(images, paint_skill_dragon),
            bake_icon(images, paint_skill_liumai),
            bake_icon(images, paint_skill_dipper),
            bake_icon(images, paint_skill_lotus),
        ];
        let misc = [
            bake_icon(images, paint_curio_seal),
            bake_icon(images, paint_elixir_gourd),
            bake_icon(images, paint_coin_sycee),
            bake_icon(images, paint_forge_anvil),
        ];
        let gastro = [
            bake_icon(images, paint_gastro_crab_orange),
            bake_icon(images, paint_gastro_noodle_bowl),
            bake_icon(images, paint_gastro_steamer_bun),
            bake_icon(images, paint_gastro_lotus_pastry),
            bake_icon(images, paint_gastro_wine_ewer),
            bake_icon(images, paint_gastro_diancha_jian),
        ];
        Self {
            equip,
            gems,
            skills,
            misc,
            gastro,
        }
    }
}

fn bake_icon(images: &mut Assets<Image>, painter: impl Fn(f32, f32) -> [f32; 4]) -> Handle<Image> {
    let mut bytes = vec![0u8; ICON_SZ * ICON_SZ * 4];
    for py in 0..ICON_SZ {
        for px in 0..ICON_SZ {
            // Normalized [-1, 1] with +Y upward
            let x = (px as f32 + 0.5) / ICON_SZ as f32 * 2.0 - 1.0;
            let y = 1.0 - (py as f32 + 0.5) / ICON_SZ as f32 * 2.0;
            let c = painter(x, y);
            let idx = (py * ICON_SZ + px) * 4;
            bytes[idx] = (c[0].clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 1] = (c[1].clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 2] = (c[2].clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 3] = (c[3].clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    let img = Image::new(
        Extent3d {
            width: ICON_SZ as u32,
            height: ICON_SZ as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    images.add(img)
}

#[inline]
fn sstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn blend(bg: [f32; 4], fg: [f32; 3], a: f32) -> [f32; 4] {
    let a = a.clamp(0.0, 1.0);
    [
        bg[0] * (1.0 - a) + fg[0] * a,
        bg[1] * (1.0 - a) + fg[1] * a,
        bg[2] * (1.0 - a) + fg[2] * a,
        (bg[3] + a * (1.0 - bg[3])).clamp(0.0, 1.0),
    ]
}

#[inline]
fn sd_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay + 1e-6)).clamp(0.0, 1.0);
    (pax - bax * h).hypot(pay - bay * h)
}

#[inline]
fn sd_box(px: f32, py: f32, bx: f32, by: f32) -> f32 {
    let dx = px.abs() - bx;
    let dy = py.abs() - by;
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0)
}

/// Shared Song ink-parchment radial medallion canvas with subtle gilt corner filigree.
fn ink_canvas(x: f32, y: f32, glow: [f32; 3]) -> [f32; 4] {
    let r = x.hypot(y);
    let bg = [0.09, 0.075, 0.062];
    let rad = (1.0 - r * 0.85).clamp(0.0, 1.0).powf(1.8);
    let mut c = [
        bg[0] + glow[0] * rad * 0.42,
        bg[1] + glow[1] * rad * 0.42,
        bg[2] + glow[2] * rad * 0.42,
        1.0,
    ];
    // Delicate inner antique-bronze ring & ink-wash vignette
    let ring = 1.0 - sstep(0.015, 0.032, (r - 0.82).abs());
    c = blend(c, [0.82, 0.68, 0.40], ring * 0.35);
    let edge = sstep(0.86, 0.98, x.abs().max(y.abs()));
    c = blend(c, [0.04, 0.032, 0.026], edge * 0.72);
    c
}

fn paint_weapon(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.36, 0.82, 0.90]);
    // Diagonal forged Song Jian blade (-0.55,-0.55) -> (0.64,0.64)
    let u = (x + y) * std::f32::consts::FRAC_1_SQRT_2;
    let v = (y - x) * std::f32::consts::FRAC_1_SQRT_2;
    // Sword qi aura slash arc
    let arc =
        (1.0 - sstep(0.02, 0.14, ((x - 0.1).hypot(y - 0.1) - 0.58).abs())) * sstep(-0.2, 0.5, u);
    c = blend(c, [0.42, 0.92, 0.96], arc * 0.46);
    // Tapered steel blade
    let bw = (0.095 * (1.0 - ((u + 0.18) / 1.05).clamp(0.0, 1.0) * 0.82)).max(0.012);
    if u > -0.22 && u < 0.84 {
        let m = 1.0 - sstep(bw - 0.02, bw + 0.02, v.abs());
        let hi = 1.0 - sstep(0.0, bw * 0.55, (v - bw * 0.25).abs());
        c = blend(c, [0.76 + hi * 0.22, 0.82 + hi * 0.16, 0.88 + hi * 0.12], m);
    }
    // Gilded bronze crossguard (`剑格`)
    let gd = sd_box(u + 0.24, v, 0.055, 0.24);
    c = blend(c, [0.90, 0.70, 0.26], 1.0 - sstep(-0.015, 0.02, gd));
    // Wrapped indigo hilt + jade pommel + cinnabar tassel
    let h = sd_box(u + 0.46, v, 0.17, 0.048);
    c = blend(c, [0.18, 0.24, 0.36], 1.0 - sstep(-0.015, 0.02, h));
    let pom = (u + 0.66).hypot(v) - 0.075;
    c = blend(c, [0.30, 0.82, 0.66], 1.0 - sstep(-0.015, 0.02, pom));
    let tas = sd_seg(x, y, -0.47, -0.47, -0.68, -0.22) - 0.032;
    c = blend(c, [0.86, 0.20, 0.15], 1.0 - sstep(-0.015, 0.02, tas));
    c
}

fn paint_robe(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.22, 0.46, 0.78]);
    // Song wide-sleeved Jiaoling martial robe silhouette
    let body = sd_box(x, y + 0.06, 0.36 + (-y).max(0.0) * 0.14, 0.56);
    let sl_l = sd_seg(x, y, -0.26, 0.34, -0.68, -0.10) - 0.15;
    let sl_r = sd_seg(x, y, 0.26, 0.34, 0.68, -0.10) - 0.15;
    let robe_d = body.min(sl_l).min(sl_r);
    let weave = 0.90 + 0.10 * ((x * 26.0 + y * 26.0).sin());
    c = blend(
        c,
        [0.16 * weave, 0.28 * weave, 0.48 * weave],
        1.0 - sstep(-0.02, 0.025, robe_d),
    );
    // Authentic `交领右衽` crossed cinnabar-gold collar lapel
    let lap_l = sd_seg(x, y, -0.16, 0.56, 0.26, -0.12) - 0.048;
    let lap_r = sd_seg(x, y, 0.16, 0.56, -0.02, 0.16) - 0.042;
    c = blend(
        c,
        [0.82, 0.24, 0.16],
        1.0 - sstep(-0.015, 0.02, lap_l.min(lap_r)),
    );
    // Ivory inner neck V
    let neck =
        sd_seg(x, y, -0.11, 0.56, 0.0, 0.34).min(sd_seg(x, y, 0.11, 0.56, 0.0, 0.34)) - 0.028;
    c = blend(c, [0.94, 0.90, 0.80], 1.0 - sstep(-0.015, 0.02, neck));
    // Gold waist sash
    let sash = sd_box(x, y + 0.08, 0.37, 0.062);
    c = blend(c, [0.88, 0.68, 0.26], 1.0 - sstep(-0.015, 0.02, sash));
    c
}

fn paint_headgear(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.78, 0.64, 0.30]);
    // Woven conical Song bamboo Douli hat + jade crown pin
    let cone_w = (0.78 * (1.0 - ((y + 0.16) / 0.72).clamp(0.0, 1.0))).max(0.04);
    if y > -0.22 && y < 0.56 {
        let m = 1.0 - sstep(cone_w - 0.025, cone_w + 0.025, x.abs());
        let rib = 0.86 + 0.14 * (y * 34.0).sin() * (x * 16.0).cos();
        c = blend(c, [0.76 * rib, 0.62 * rib, 0.34 * rib], m);
    }
    // Rim trim
    let rim = sd_box(x, y + 0.20, 0.78, 0.045);
    c = blend(c, [0.22, 0.16, 0.10], 1.0 - sstep(-0.015, 0.02, rim));
    // Top jade finial + silk veil ribbons
    let pin = x.hypot(y - 0.56) - 0.085;
    c = blend(c, [0.28, 0.78, 0.62], 1.0 - sstep(-0.015, 0.02, pin));
    let tie = sd_seg(x, y, -0.24, -0.22, -0.14, -0.62).min(sd_seg(x, y, 0.24, -0.22, 0.14, -0.62))
        - 0.025;
    c = blend(c, [0.80, 0.22, 0.16], 1.0 - sstep(-0.015, 0.02, tie));
    c
}

fn paint_bracers(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.86, 0.62, 0.24]);
    // Sculpted gilded lamellar Song armguard
    let d = sd_box(x, y, 0.32 + y * 0.09, 0.54);
    let sheen = 0.78 + 0.26 * (1.0 - (x + 0.08).abs() * 2.2).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.36 * sheen, 0.32 * sheen, 0.30 * sheen],
        1.0 - sstep(-0.02, 0.025, d),
    );
    // Gold filigree bands
    for by in [-0.42, 0.0, 0.42] {
        let band = sd_box(x, y - by, 0.34 + by * 0.09, 0.048);
        c = blend(c, [0.92, 0.72, 0.26], 1.0 - sstep(-0.015, 0.02, band));
    }
    // Center bronze boss jewel
    let gem = x.hypot(y) - 0.11;
    c = blend(c, [0.30, 0.84, 0.72], 1.0 - sstep(-0.015, 0.02, gem));
    c
}

fn paint_belt(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.82, 0.54, 0.22]);
    // Oval leather Diexie belt loop + bronze plaques + hanging celadon jade
    let r = (x * 0.85).hypot((y - 0.06) * 1.45);
    let band = (r - 0.56).abs() - 0.10;
    c = blend(c, [0.30, 0.18, 0.10], 1.0 - sstep(-0.02, 0.025, band));
    for bx in [-0.36, 0.0, 0.36] {
        let plq = sd_box(x - bx, y + 0.30 - bx.abs() * 0.14, 0.09, 0.085);
        c = blend(c, [0.92, 0.72, 0.28], 1.0 - sstep(-0.015, 0.02, plq));
    }
    let jd = (x - 0.18).hypot(y + 0.56) - 0.11;
    c = blend(c, [0.28, 0.82, 0.64], 1.0 - sstep(-0.015, 0.02, jd));
    c
}

fn paint_boots(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.46, 0.66, 0.84]);
    // Cloud-toed Song martial boot with Xingteng leg-wrap stripes
    let shaft = sd_box(x + 0.10, y - 0.14, 0.24, 0.46);
    let foot = sd_box(x - 0.08, y + 0.42, 0.46, 0.16);
    let boot = shaft.min(foot);
    c = blend(c, [0.16, 0.17, 0.22], 1.0 - sstep(-0.02, 0.025, boot));
    // White cloth Xingteng leg-wrap bands
    for wy in [0.02, 0.22, 0.42] {
        let wrap = sd_seg(x, y, -0.32, wy - 0.05, 0.12, wy + 0.06) - 0.032;
        c = blend(c, [0.84, 0.80, 0.70], 1.0 - sstep(-0.015, 0.02, wrap));
    }
    // Cloud-scroll sole trim
    let sole = sd_box(x - 0.08, y + 0.56, 0.48, 0.045);
    c = blend(c, [0.90, 0.86, 0.76], 1.0 - sstep(-0.015, 0.02, sole));
    c
}

fn paint_pendant(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.28, 0.88, 0.68]);
    // Translucent celadon jade Bi-disk (`古岫蟠螭佩`) + vermilion knot & tassel
    let r = x.hypot(y - 0.04);
    let bi = (r - 0.34).abs() - 0.18;
    let glow = 0.80 + 0.25 * (x * 1.4 + y * 1.4).clamp(-0.6, 0.8);
    c = blend(
        c,
        [0.24 * glow, 0.82 * glow, 0.66 * glow],
        1.0 - sstep(-0.02, 0.025, bi),
    );
    let rim = (r - 0.50).abs() - 0.02;
    c = blend(c, [0.88, 0.76, 0.42], 1.0 - sstep(-0.01, 0.018, rim));
    // Vermilion top silk cord & bottom tassel
    let cord = sd_seg(x, y, 0.0, 0.52, 0.0, 0.80).min(sd_seg(x, y, 0.0, -0.46, 0.0, -0.76)) - 0.045;
    c = blend(c, [0.88, 0.22, 0.16], 1.0 - sstep(-0.015, 0.02, cord));
    c
}

fn paint_codex(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.86, 0.74, 0.38]);
    // Antique Song thread-bound martial manual (`秘籍典籍`)
    let book = sd_box(x, y, 0.48, 0.60);
    c = blend(c, [0.16, 0.26, 0.42], 1.0 - sstep(-0.02, 0.025, book));
    // Parchment title slip on right side
    let slip = sd_box(x - 0.16, y - 0.12, 0.14, 0.36);
    c = blend(c, [0.92, 0.86, 0.74], 1.0 - sstep(-0.015, 0.02, slip));
    // Stitched spine & cinnabar seal
    for sy in [-0.36, -0.12, 0.12, 0.36] {
        let st = sd_box(x + 0.34, y - sy, 0.12, 0.02);
        c = blend(c, [0.90, 0.84, 0.70], 1.0 - sstep(-0.01, 0.015, st));
    }
    let seal = sd_box(x - 0.16, y + 0.36, 0.07, 0.07);
    c = blend(c, [0.82, 0.20, 0.14], 1.0 - sstep(-0.01, 0.015, seal));
    c
}

fn paint_gem(x: f32, y: f32, hi: [f32; 3], lo: [f32; 3], filled: bool) -> [f32; 4] {
    let mut c = ink_canvas(x, y, if filled { hi } else { [0.22, 0.18, 0.14] });
    // Octagonal faceted crystal silhouette
    let oct = (x.abs() * 0.92 + y.abs() * 0.38)
        .max(x.abs() * 0.38 + y.abs() * 0.92)
        .max(x.abs())
        .max(y.abs());
    let body = 1.0 - sstep(0.56, 0.62, oct);
    if filled {
        let facet = 0.55 + 0.45 * ((x * 2.2 - y * 2.6).sin() * 0.5 + 0.5);
        let core = [
            lo[0] + (hi[0] - lo[0]) * facet,
            lo[1] + (hi[1] - lo[1]) * facet,
            lo[2] + (hi[2] - lo[2]) * facet,
        ];
        c = blend(c, core, body);
        // Inner bright table facet + specular star flare
        let inner = 1.0 - sstep(0.28, 0.34, oct);
        c = blend(
            c,
            [
                (hi[0] + 0.35).min(1.0),
                (hi[1] + 0.35).min(1.0),
                (hi[2] + 0.35).min(1.0),
            ],
            inner * 0.65,
        );
        let spec = (-(x + 0.18).hypot(y - 0.20) * 6.5).exp();
        c = blend(c, [1.0, 0.98, 0.94], spec * 0.92);
    } else {
        c = blend(c, [0.12, 0.10, 0.08], body);
        let rim = 1.0 - sstep(0.02, 0.05, (oct - 0.58).abs());
        c = blend(c, [0.70, 0.58, 0.36], rim * 0.72);
    }
    c
}

fn paint_skill_menpai(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.96, 0.78, 0.32]);
    // Classic Taiji Yin-Yang gold-ink emblem
    let r = x.hypot(y);
    let disc = 1.0 - sstep(0.58, 0.62, r);
    let yang = if y > 0.0 {
        x > -(0.30_f32.powi(2) - (y - 0.30).powi(2)).max(0.0).sqrt()
    } else {
        x > (0.30_f32.powi(2) - (y + 0.30).powi(2)).max(0.0).sqrt()
    };
    let col = if yang {
        [0.95, 0.90, 0.78]
    } else {
        [0.10, 0.12, 0.16]
    };
    c = blend(c, col, disc);
    c = blend(
        c,
        [0.10, 0.12, 0.16],
        1.0 - sstep(0.08, 0.11, x.hypot(y - 0.30)),
    );
    c = blend(
        c,
        [0.96, 0.88, 0.68],
        1.0 - sstep(0.08, 0.11, x.hypot(y + 0.30)),
    );
    let ring = 1.0 - sstep(0.02, 0.05, (r - 0.62).abs());
    c = blend(c, [0.96, 0.78, 0.34], ring);
    c
}

fn paint_skill_blade(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.32, 0.90, 0.78]);
    // Sweeping crescent ink blade slash
    let r1 = (x + 0.12).hypot(y + 0.06);
    let r2 = (x - 0.14).hypot(y - 0.12);
    let cres = (1.0 - sstep(0.56, 0.64, r1)) * sstep(0.38, 0.52, r2);
    c = blend(c, [0.42, 0.96, 0.88], cres);
    let edge = (1.0 - sstep(0.02, 0.07, (r1 - 0.56).abs())) * sstep(0.40, 0.54, r2);
    c = blend(c, [0.98, 0.98, 0.95], edge);
    c
}

fn paint_skill_element(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.98, 0.44, 0.16]);
    // Swirling cinnabar fire & frost spiral
    let r = x.hypot(y);
    let ang = y.atan2(x);
    let swirl = ((ang * 2.0 + r * 6.5).sin() * 0.5 + 0.5) * (1.0 - sstep(0.52, 0.74, r));
    c = blend(c, [0.98, 0.56, 0.18], swirl);
    let core = (1.0 - sstep(0.10, 0.30, r)).powf(1.2);
    c = blend(c, [1.0, 0.92, 0.58], core);
    c
}

fn paint_skill_control(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.66, 0.46, 0.98]);
    // Concentric binding thunder rings + lightning bolt
    let r = x.hypot(y);
    for rr in [0.34, 0.58] {
        let ring = 1.0 - sstep(0.02, 0.055, (r - rr).abs());
        c = blend(c, [0.74, 0.58, 0.98], ring * 0.85);
    }
    let z1 = sd_seg(x, y, -0.18, 0.52, 0.12, 0.05);
    let z2 = sd_seg(x, y, 0.12, 0.05, -0.12, -0.05);
    let z3 = sd_seg(x, y, -0.12, -0.05, 0.20, -0.52);
    let bolt = 1.0 - sstep(0.03, 0.07, z1.min(z2).min(z3));
    c = blend(c, [0.96, 0.92, 1.0], bolt);
    c
}

fn paint_skill_dragon(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.28, 0.94, 0.54]);
    // Coiling emerald-gold Imperial Spirit Dragon (`天下无狗 / 飞龙在天`)
    let mut d = 1e9_f32;
    for i in 0..24 {
        let t0 = i as f32 / 24.0;
        let t1 = (i + 1) as f32 / 24.0;
        let a0 = t0 * 5.2 - 1.4;
        let a1 = t1 * 5.2 - 1.4;
        let r0 = 0.64 * (1.0 - 0.55 * t0);
        let r1 = 0.64 * (1.0 - 0.55 * t1);
        d = d.min(sd_seg(
            x,
            y,
            a0.cos() * r0,
            a0.sin() * r0,
            a1.cos() * r1,
            a1.sin() * r1,
        ));
    }
    c = blend(c, [0.34, 0.96, 0.62], 1.0 - sstep(0.045, 0.11, d));
    c = blend(c, [0.98, 0.86, 0.34], 1.0 - sstep(0.018, 0.045, d));
    // Glowing golden dragon pearl at center
    c = blend(c, [1.0, 0.94, 0.62], 1.0 - sstep(0.06, 0.14, x.hypot(y)));
    c
}

fn paint_skill_liumai(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.30, 0.84, 1.0]);
    // Six radiant cyan-white sword beams fanning outward (`六脉神剑`)
    for i in 0..6 {
        let a = -0.85 + (i as f32 / 5.0) * 1.70;
        let d = sd_seg(
            x,
            y,
            -0.55,
            -0.45,
            -0.55 + a.cos() * 1.25,
            -0.45 + a.sin() * 1.25,
        );
        c = blend(c, [0.40, 0.90, 1.0], (1.0 - sstep(0.02, 0.065, d)) * 0.85);
        c = blend(c, [0.96, 0.99, 1.0], (1.0 - sstep(0.008, 0.024, d)) * 0.95);
    }
    c
}

fn paint_skill_dipper(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.68, 0.64, 0.98]);
    // Authentic 7-Star Big Dipper Constellation (`北斗七星`)
    let pts = [
        (-0.56, 0.42),
        (-0.28, 0.32),
        (-0.04, 0.16),
        (0.18, 0.06),
        (0.24, -0.28),
        (0.56, -0.22),
        (0.52, 0.14),
    ];
    for w in pts.windows(2) {
        let d = sd_seg(x, y, w[0].0, w[0].1, w[1].0, w[1].1);
        c = blend(c, [0.92, 0.82, 0.48], (1.0 - sstep(0.012, 0.028, d)) * 0.75);
    }
    for (sx, sy) in pts {
        let r = (x - sx).hypot(y - sy);
        c = blend(c, [1.0, 0.94, 0.72], (-r * 16.0).exp());
    }
    c
}

fn paint_skill_lotus(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.42, 0.90, 0.74]);
    let r = x.hypot(y);
    let ang = y.atan2(x);
    let pet = 0.36 + 0.24 * (ang * 4.0).cos().abs();
    c = blend(
        c,
        [0.66, 0.94, 0.90],
        1.0 - sstep(pet - 0.03, pet + 0.03, r),
    );
    c = blend(c, [0.98, 0.82, 0.36], 1.0 - sstep(0.11, 0.16, r));
    c
}

fn paint_curio_seal(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.92, 0.76, 0.34]);
    let base = sd_box(x, y + 0.22, 0.44, 0.28);
    let knob = x.hypot(y - 0.24) - 0.24;
    c = blend(
        c,
        [0.28, 0.78, 0.62],
        1.0 - sstep(-0.02, 0.025, base.min(knob)),
    );
    let chop = sd_box(x, y + 0.48, 0.36, 0.06);
    c = blend(c, [0.84, 0.20, 0.14], 1.0 - sstep(-0.015, 0.02, chop));
    c
}

fn paint_elixir_gourd(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.38, 0.86, 0.56]);
    let lo = x.hypot(y + 0.24) - 0.36;
    let hi = x.hypot(y - 0.24) - 0.22;
    c = blend(c, [0.78, 0.58, 0.24], 1.0 - sstep(-0.02, 0.025, lo.min(hi)));
    let tie = sd_box(x, y - 0.02, 0.20, 0.045);
    c = blend(c, [0.86, 0.20, 0.14], 1.0 - sstep(-0.015, 0.02, tie));
    c
}

fn paint_coin_sycee(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.96, 0.80, 0.30]);
    let r = x.hypot(y);
    let disc = 1.0 - sstep(0.54, 0.58, r);
    let hole = 1.0 - sstep(0.18, 0.21, x.abs().max(y.abs()));
    c = blend(c, [0.92, 0.74, 0.26], disc * (1.0 - hole));
    c
}

fn paint_forge_anvil(x: f32, y: f32) -> [f32; 4] {
    let mut c = ink_canvas(x, y, [0.98, 0.46, 0.18]);
    let top = sd_box(x, y - 0.06, 0.54, 0.16);
    let foot = sd_box(x, y + 0.36, 0.34, 0.22);
    c = blend(
        c,
        [0.34, 0.35, 0.40],
        1.0 - sstep(-0.02, 0.025, top.min(foot)),
    );
    let ember = x.hypot(y - 0.36) - 0.14;
    c = blend(c, [1.0, 0.64, 0.18], 1.0 - sstep(-0.02, 0.06, ember));
    c
}

// --- M39 Northern Song Gastronomy Artistic Icons (`庖厨 · 珍馐`) ---

fn paint_gastro_crab_orange(x: f32, y: f32) -> [f32; 4] {
    // `蟹酿橙`: Ru Ware celadon plate + hollowed golden Dongting mandarin + coral crab roe + leaf!
    let mut c = ink_canvas(x, y, [0.96, 0.56, 0.16]);
    let plate = ((x / 0.72).hypot((y + 0.30) / 0.24)) - 1.0;
    c = blend(c, [0.46, 0.72, 0.68], 1.0 - sstep(-0.03, 0.04, plate));
    let orange = x.hypot(y + 0.04) - 0.42;
    c = blend(c, [0.94, 0.46, 0.08], 1.0 - sstep(-0.025, 0.025, orange));
    let roe = ((x / 0.30).hypot((y - 0.22) / 0.15)) - 1.0;
    c = blend(c, [1.0, 0.74, 0.20], 1.0 - sstep(-0.03, 0.04, roe));
    let leaf = sd_seg(x, y, 0.10, 0.36, 0.44, 0.52) - 0.06;
    c = blend(c, [0.28, 0.74, 0.34], 1.0 - sstep(-0.02, 0.025, leaf));
    c
}

fn paint_gastro_noodle_bowl(x: f32, y: f32) -> [f32; 4] {
    // `羊肉汤饼`: Ding white porcelain bowl + steaming golden broth + ivory chopsticks!
    let mut c = ink_canvas(x, y, [0.92, 0.76, 0.36]);
    let bowl = x.hypot(y + 0.12) - 0.54;
    if y < -0.02 {
        c = blend(c, [0.90, 0.86, 0.78], 1.0 - sstep(-0.025, 0.025, bowl));
    }
    let broth = ((x / 0.52).hypot((y + 0.02) / 0.18)) - 1.0;
    c = blend(c, [0.90, 0.68, 0.24], 1.0 - sstep(-0.03, 0.03, broth));
    // Rising steam wisps
    for sx in [-0.22f32, 0.0, 0.22] {
        let w = (x - sx - (y * 7.0).sin() * 0.05).abs();
        if y > 0.12 && y < 0.68 {
            c = blend(c, [0.96, 0.94, 0.88], (1.0 - sstep(0.02, 0.05, w)) * 0.62);
        }
    }
    let ch1 = sd_seg(x, y, -0.06, 0.02, 0.62, 0.56) - 0.022;
    let ch2 = sd_seg(x, y, -0.04, -0.06, 0.64, 0.40) - 0.022;
    c = blend(
        c,
        [0.84, 0.64, 0.24],
        1.0 - sstep(-0.015, 0.02, ch1.min(ch2)),
    );
    c
}

fn paint_gastro_steamer_bun(x: f32, y: f32) -> [f32; 4] {
    // `武大炊饼 / 灌浆馒头`: Woven bamboo steamer + plump warm steamed buns!
    let mut c = ink_canvas(x, y, [0.92, 0.72, 0.34]);
    let basket = sd_box(x, y + 0.28, 0.56, 0.26);
    let weave = 0.88 + 0.12 * (x * 22.0).sin();
    c = blend(
        c,
        [0.74 * weave, 0.54 * weave, 0.26 * weave],
        1.0 - sstep(-0.02, 0.025, basket),
    );
    for (bx, by) in [(-0.24f32, 0.08f32), (0.24, 0.08), (0.0, 0.22)] {
        let b = (x - bx).hypot((y - by) * 1.18) - 0.24;
        c = blend(c, [0.96, 0.92, 0.82], 1.0 - sstep(-0.02, 0.025, b));
    }
    c
}

fn paint_gastro_lotus_pastry(x: f32, y: f32) -> [f32; 4] {
    // `荷花酥`: Multi-petal blooming Song pink-and-cream lotus pastry on celadon!
    let mut c = ink_canvas(x, y, [0.96, 0.54, 0.68]);
    let r = x.hypot(y);
    let ang = y.atan2(x);
    let pet = 0.40 + 0.24 * (ang * 3.0).cos().abs();
    c = blend(
        c,
        [0.96, 0.66, 0.74],
        1.0 - sstep(pet - 0.03, pet + 0.03, r),
    );
    let inner = 0.24 + 0.12 * (ang * 3.0 + 0.52).cos().abs();
    c = blend(
        c,
        [0.98, 0.88, 0.84],
        1.0 - sstep(inner - 0.02, inner + 0.03, r),
    );
    c = blend(c, [0.98, 0.80, 0.24], 1.0 - sstep(0.11, 0.15, r));
    c
}

fn paint_gastro_wine_ewer(x: f32, y: f32) -> [f32; 4] {
    // `眉寿黄酒 / 樊楼流霞`: Qingbai porcelain Song wine ewer + amber wine cup!
    let mut c = ink_canvas(x, y, [0.94, 0.62, 0.22]);
    let body = ((x + 0.10) / 0.34).hypot((y + 0.14) / 0.42) - 1.0;
    let neck = sd_box(x + 0.10, y - 0.38, 0.11, 0.22);
    let spout = sd_seg(x, y, 0.12, 0.04, 0.44, 0.36) - 0.042;
    c = blend(
        c,
        [0.64, 0.84, 0.86],
        1.0 - sstep(-0.02, 0.025, body.min(neck).min(spout)),
    );
    let cup = sd_box(x - 0.44, y + 0.38, 0.16, 0.14);
    c = blend(c, [0.94, 0.68, 0.22], 1.0 - sstep(-0.02, 0.025, cup));
    c
}

fn paint_gastro_diancha_jian(x: f32, y: f32) -> [f32; 4] {
    // `建盏七汤点茶`: Hare's-Fur dark Jian bowl + snowy micro-foam + emerald `茶百戏` motif!
    let mut c = ink_canvas(x, y, [0.34, 0.84, 0.62]);
    let r = x.hypot(y);
    let bowl = 1.0 - sstep(0.56, 0.62, r);
    let ang = y.atan2(x);
    let fur = 0.5 + 0.5 * (ang * 24.0).sin();
    c = blend(c, [0.14 + fur * 0.14, 0.10 + fur * 0.08, 0.09], bowl);
    let foam = 1.0 - sstep(0.42, 0.47, r);
    c = blend(c, [0.94, 0.96, 0.90], foam);
    // Emerald `茶百戏` bamboo-leaf calligraphy inside snowy tea foam
    let leaf1 = sd_seg(x, y, -0.22, -0.14, 0.20, 0.22) - 0.055;
    let leaf2 = sd_seg(x, y, 0.02, -0.02, 0.26, -0.16) - 0.042;
    c = blend(
        c,
        [0.22, 0.66, 0.36],
        1.0 - sstep(-0.015, 0.02, leaf1.min(leaf2)),
    );
    c
}
