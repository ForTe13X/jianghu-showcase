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

const ICON_SZ: usize = 128;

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
    /// M41 8 Culinary Biopic & Bergson-Spinoza Philosophy Medallions
    /// (`VillageHearth`, `WokMastery`, `ExtremeFrontier`, `ViceroyHeist`, `KitchenRomance`, `PowerWebEnvy`, `BergsonDuree`, `SpinozaConatus`).
    pub biopic: [Handle<Image>; 8],
    /// M43 512×512 procedural *Qianli Jiangshan* (`千里江山图`) Song mineral ink-wash mountain scroll
    /// backdrop for the live 3D Character Portrait Studio inside `KeyC`.
    pub portrait_backdrop: Handle<Image>,
    /// M51 512×512 procedural woven Northern Song obsidian-silk damask (`玄墨宋锦团花云纹`)
    /// panel backdrop for `KeyC` (`侠客行卷`), eliminating flat-color UI tiles while honoring museum lacquer aesthetics.
    pub drawer_silk_backdrop: Handle<Image>,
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
        let biopic = [
            bake_icon(images, paint_biopic_hearth),
            bake_icon(images, paint_biopic_dragon_wok),
            bake_icon(images, paint_biopic_glacier_volcano),
            bake_icon(images, paint_biopic_vault_heist),
            bake_icon(images, paint_biopic_lotus_romance),
            bake_icon(images, paint_biopic_power_web),
            bake_icon(images, paint_biopic_bergson_cone),
            bake_icon(images, paint_biopic_spinoza_sun),
        ];
        let portrait_backdrop = bake_portrait_backdrop(images);
        let drawer_silk_backdrop = bake_drawer_silk_backdrop(images);
        Self {
            equip,
            gems,
            skills,
            misc,
            gastro,
            biopic,
            portrait_backdrop,
            drawer_silk_backdrop,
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

/// Shared Song ink-lacquer radial medallion canvas with double gilded-cloisonné border & corner filigree.
fn ink_canvas(x: f32, y: f32, glow: [f32; 3]) -> [f32; 4] {
    let r = x.hypot(y);
    let bg = [0.075, 0.064, 0.054];
    let rad = (1.0 - r * 0.82).clamp(0.0, 1.0).powf(1.65);
    let mut c = [
        bg[0] + glow[0] * rad * 0.44,
        bg[1] + glow[1] * rad * 0.44,
        bg[2] + glow[2] * rad * 0.44,
        1.0,
    ];
    // Delicate concentric antique-bronze cloisonné rings
    let ring = 1.0 - sstep(0.012, 0.026, (r - 0.80).abs());
    c = blend(c, [0.88, 0.74, 0.44], ring * 0.42);
    // Double square gilt hairline frame + 4 Song lacquer corner brackets
    let box_d = x.abs().max(y.abs());
    let outer_gold = 1.0 - sstep(0.010, 0.024, (box_d - 0.93).abs());
    let inner_gold = 1.0 - sstep(0.008, 0.020, (box_d - 0.86).abs());
    let corner_mask = sstep(0.62, 0.72, x.abs().min(y.abs()));
    c = blend(c, [0.86, 0.72, 0.42], outer_gold * 0.62);
    c = blend(c, [0.96, 0.84, 0.50], inner_gold * corner_mask * 0.75);
    let edge = sstep(0.94, 0.99, box_d);
    c = blend(c, [0.03, 0.025, 0.020], edge * 0.85);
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
    // Ornate carved Imperial Hetian-Jade Dragon Seal (`传国玉玺印`) with gilded bevel & cinnabar stamp
    let mut c = ink_canvas(x, y, [0.46, 0.88, 0.72]);
    let plinth = sd_box(x, y + 0.24, 0.48, 0.24);
    let step_mid = sd_box(x, y - 0.02, 0.36, 0.08);
    let arch = (x.hypot(y - 0.16) - 0.24).max(-(x.hypot(y - 0.14) - 0.11));
    let body = plinth.min(step_mid).min(arch);
    let shade = 0.72 + 0.36 * (0.45 - x * 0.4 + y * 0.45).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.24 * shade, 0.76 * shade, 0.62 * shade],
        1.0 - sstep(-0.015, 0.02, body),
    );
    // Specular jade highlight + gold inlay line
    let rim = (plinth.abs() - 0.018).max(y + 0.46);
    c = blend(
        c,
        [0.92, 0.84, 0.56],
        (1.0 - sstep(-0.01, 0.018, rim)) * 0.65,
    );
    // Cinnabar wax base impression
    let chop = sd_box(x, y + 0.54, 0.42, 0.065);
    c = blend(c, [0.86, 0.20, 0.14], 1.0 - sstep(-0.012, 0.018, chop));
    // Crimson silk tassel hanging on right
    let cord = sd_seg(x, y, 0.22, 0.18, 0.56, -0.26) - 0.026;
    c = blend(c, [0.92, 0.26, 0.18], 1.0 - sstep(-0.01, 0.015, cord));
    c
}

fn paint_elixir_gourd(x: f32, y: f32) -> [f32; 4] {
    // Gleaming lacquered Medicine Gourd (`济世金丹葫芦`) with jade cork, silk cord & warm specular
    let mut c = ink_canvas(x, y, [0.44, 0.88, 0.60]);
    let lo = x.hypot(y + 0.25) - 0.36;
    let hi = x.hypot(y - 0.22) - 0.22;
    let body = lo.min(hi);
    let spec = (-((x + 0.14).hypot(y + 0.12) * 5.2)).exp() * 0.45
        + (-((x + 0.08).hypot(y - 0.28) * 6.5)).exp() * 0.40;
    c = blend(
        c,
        [0.78 + spec * 0.22, 0.54 + spec * 0.34, 0.20 + spec * 0.22],
        1.0 - sstep(-0.018, 0.02, body),
    );
    // Dark waist band & cinnabar bow
    let waist = sd_box(x, y - 0.02, 0.22, 0.048);
    c = blend(c, [0.88, 0.22, 0.14], 1.0 - sstep(-0.012, 0.016, waist));
    let stopper = sd_box(x, y - 0.48, 0.09, 0.07);
    c = blend(c, [0.36, 0.82, 0.68], 1.0 - sstep(-0.012, 0.016, stopper));
    // Subtle healing qi sparkle
    let spark = (-((x - 0.44).hypot(y - 0.36) * 8.0)).exp();
    c = blend(c, [0.76, 1.0, 0.88], spark * 0.78);
    c
}

fn paint_coin_sycee(x: f32, y: f32) -> [f32; 4] {
    // Northern Song Imperial Silver Sycee Ingot (`元丰官银元宝`) + Gilded Square-Hole Cash Coin
    let mut c = ink_canvas(x, y, [0.96, 0.80, 0.32]);
    // Boat-shaped sycee ingot in upper half
    let wing = ((x / 0.62).hypot((y - 0.06) / 0.28) - 1.0).max(-(y - 0.12));
    let dome = ((x / 0.28).hypot((y - 0.14) / 0.22)) - 1.0;
    let sycee = wing.min(dome);
    let s_hi = 0.74 + 0.36 * (0.5 + y * 0.8 - x * 0.35).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.95 * s_hi, 0.80 * s_hi, 0.34 * s_hi],
        1.0 - sstep(-0.016, 0.02, sycee),
    );
    // Classic Song square-hole bronze cash coin in lower right
    let cx = x - 0.20;
    let cy = y + 0.30;
    let r = cx.hypot(cy);
    let coin_disc = 1.0 - sstep(0.28, 0.31, r);
    let coin_rim = (1.0 - sstep(0.015, 0.03, (r - 0.25).abs())) * 0.5;
    let sq_hole = 1.0 - sstep(0.085, 0.105, cx.abs().max(cy.abs()));
    c = blend(c, [0.88, 0.68, 0.24], coin_disc * (1.0 - sq_hole));
    c = blend(c, [1.0, 0.92, 0.56], coin_rim);
    c
}

fn paint_forge_anvil(x: f32, y: f32) -> [f32; 4] {
    // Master Smithy Anvil, Glowing Meteorite Blade & Rising Hearth Sparks (`百炼玄铁砧`)
    let mut c = ink_canvas(x, y, [0.98, 0.48, 0.18]);
    let horn = sd_seg(x, y, -0.58, -0.02, -0.18, -0.06) - 0.09;
    let top = sd_box(x - 0.08, y + 0.04, 0.40, 0.13);
    let waist = sd_box(x - 0.04, y + 0.26, 0.22, 0.14);
    let base = sd_box(x - 0.04, y + 0.46, 0.44, 0.09);
    let anvil = horn.min(top).min(waist).min(base);
    let sh = 0.68 + 0.40 * (0.4 - y * 0.5 - x * 0.25).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.34 * sh, 0.38 * sh, 0.44 * sh],
        1.0 - sstep(-0.015, 0.02, anvil),
    );
    // Glowing white-hot steel bar & hammer sparks
    let ingot = sd_box(x - 0.04, y - 0.12, 0.28, 0.055);
    c = blend(c, [1.0, 0.72, 0.24], 1.0 - sstep(-0.012, 0.02, ingot));
    for (sx, sy) in [
        (-0.26f32, 0.34f32),
        (0.04, 0.48),
        (0.34, 0.38),
        (0.18, 0.24),
    ] {
        let g = (-((x - sx).hypot(y - sy) * 11.0)).exp();
        c = blend(c, [1.0, 0.88, 0.44], g * 0.92);
    }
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

// --- M41 Culinary Master Biopic & Bergson-Spinoza Philosophy Medallions (`味圣行纪`) ---

fn paint_biopic_hearth(x: f32, y: f32) -> [f32; 4] {
    // Act I: Village Clay Hearth & Golden Divine Spark (`微末灶火 · 天启味觉`)
    let mut c = ink_canvas(x, y, [0.98, 0.56, 0.16]);
    let hearth = sd_box(x, y + 0.34, 0.54, 0.24);
    c = blend(c, [0.44, 0.32, 0.24], 1.0 - sstep(-0.015, 0.02, hearth));
    let flame = ((x / 0.30).hypot((y - 0.08 - x.abs() * 0.4) / 0.44)) - 1.0;
    c = blend(c, [0.98, 0.42, 0.10], 1.0 - sstep(-0.02, 0.03, flame));
    let core = ((x / 0.16).hypot((y - 0.02) / 0.24)) - 1.0;
    c = blend(c, [1.0, 0.90, 0.48], 1.0 - sstep(-0.02, 0.03, core));
    c
}

fn paint_biopic_dragon_wok(x: f32, y: f32) -> [f32; 4] {
    // Act II: Meteorite Iron Wok & Cleaver Flash (`借武入庖 · 猛火颠勺`)
    let mut c = ink_canvas(x, y, [0.96, 0.36, 0.18]);
    let wok = (x.hypot(y + 0.18) - 0.52).max(y + 0.08);
    c = blend(c, [0.22, 0.24, 0.28], 1.0 - sstep(-0.015, 0.02, wok));
    let handle = sd_seg(x, y, 0.44, -0.06, 0.74, 0.10) - 0.05;
    c = blend(c, [0.64, 0.44, 0.24], 1.0 - sstep(-0.012, 0.018, handle));
    // Wok-hei blazing golden flame crown
    for (fx, fh) in [(-0.22f32, 0.36f32), (0.0, 0.50), (0.22, 0.34)] {
        let d = ((x - fx) / 0.15).hypot((y - fh * 0.55) / fh) - 1.0;
        c = blend(c, [1.0, 0.74, 0.24], (1.0 - sstep(-0.02, 0.04, d)) * 0.85);
    }
    c
}

fn paint_biopic_glacier_volcano(x: f32, y: f32) -> [f32; 4] {
    // Act III: Dual Extreme Frontiers — Glacier Peak × Volcanic Caldera (`八荒寻珍`)
    let mut c = ink_canvas(x, y, [0.34, 0.78, 0.92]);
    // Left glacial snow peak
    let peak_l =
        sd_seg(x, y, -0.58, -0.44, -0.18, 0.44).min(sd_seg(x, y, -0.18, 0.44, 0.12, -0.44)) - 0.12;
    c = blend(c, [0.68, 0.92, 0.98], 1.0 - sstep(-0.02, 0.025, peak_l));
    // Right volcanic caldera glowing magma
    let peak_r =
        sd_seg(x, y, -0.06, -0.44, 0.26, 0.34).min(sd_seg(x, y, 0.26, 0.34, 0.60, -0.44)) - 0.12;
    c = blend(c, [0.32, 0.24, 0.22], 1.0 - sstep(-0.02, 0.025, peak_r));
    let lava = (-((x - 0.26).hypot(y - 0.36) * 5.2)).exp();
    c = blend(c, [1.0, 0.44, 0.12], lava * 0.95);
    c
}

fn paint_biopic_vault_heist(x: f32, y: f32) -> [f32; 4] {
    // Act IV: Viceroy High-Security Vault Lock & Imperial Golden Jar (`狂徒盗珍 · 总督密库`)
    let mut c = ink_canvas(x, y, [0.92, 0.72, 0.26]);
    let vault = sd_box(x, y, 0.52, 0.52);
    c = blend(c, [0.24, 0.22, 0.20], 1.0 - sstep(-0.015, 0.02, vault));
    let lock_r = x.hypot(y);
    let ring = 1.0 - sstep(0.02, 0.045, (lock_r - 0.30).abs());
    c = blend(c, [0.94, 0.76, 0.30], ring);
    let key = sd_box(x, y + 0.04, 0.07, 0.18).min(x.hypot(y - 0.12) - 0.11);
    c = blend(c, [1.0, 0.88, 0.44], 1.0 - sstep(-0.015, 0.02, key));
    c
}

fn paint_biopic_lotus_romance(x: f32, y: f32) -> [f32; 4] {
    // Act V: Twin-Heart Lotus & Shared Porcelain Bowl (`并蒂灶心 · 烟火良缘`)
    let mut c = ink_canvas(x, y, [0.96, 0.56, 0.66]);
    for sx in [-0.22f32, 0.22] {
        let r = (x - sx).hypot(y - 0.06);
        let ang = (y - 0.06).atan2(x - sx);
        let pet = 0.24 + 0.10 * (ang * 5.0).cos().abs();
        c = blend(
            c,
            [0.98, 0.70, 0.78],
            (1.0 - sstep(pet - 0.02, pet + 0.02, r)) * 0.92,
        );
        c = blend(c, [1.0, 0.86, 0.36], 1.0 - sstep(0.06, 0.10, r));
    }
    let stem =
        sd_seg(x, y, -0.22, -0.10, 0.0, -0.52).min(sd_seg(x, y, 0.22, -0.10, 0.0, -0.52)) - 0.026;
    c = blend(c, [0.30, 0.74, 0.48], 1.0 - sstep(-0.01, 0.016, stem));
    c
}

fn paint_biopic_power_web(x: f32, y: f32) -> [f32; 4] {
    // Act VI: Court Power Web, Envy & Satirical Mask (`盛名招妒 · 权网风波`)
    let mut c = ink_canvas(x, y, [0.76, 0.32, 0.88]);
    let nodes = [
        (0.0f32, 0.50f32),
        (0.46, 0.16),
        (0.30, -0.44),
        (-0.30, -0.44),
        (-0.46, 0.16),
    ];
    for i in 0..5 {
        let a = nodes[i];
        let b = nodes[(i + 1) % 5];
        let d = sd_seg(x, y, a.0, a.1, b.0, b.1).min(sd_seg(x, y, 0.0, 0.0, a.0, a.1));
        c = blend(c, [0.84, 0.64, 0.96], (1.0 - sstep(0.012, 0.028, d)) * 0.78);
    }
    for (nx, ny) in nodes {
        let g = (-((x - nx).hypot(y - ny) * 12.0)).exp();
        c = blend(c, [0.98, 0.42, 0.38], g * 0.92);
    }
    c = blend(c, [1.0, 0.84, 0.38], 1.0 - sstep(0.08, 0.14, x.hypot(y)));
    c
}

fn paint_biopic_bergson_cone(x: f32, y: f32) -> [f32; 4] {
    // Bergson Inverted Memory Cone (`柏格森记忆圆锥 · 绵延 Durée`) touching Plane of Matter!
    let mut c = ink_canvas(x, y, [0.38, 0.88, 0.86]);
    // Horizontal Plane of Matter at y = -0.42
    let plane = sd_seg(x, y, -0.68, -0.44, 0.68, -0.44) - 0.025;
    c = blend(c, [0.88, 0.76, 0.46], 1.0 - sstep(-0.01, 0.02, plane));
    // Inverted Memory Cone apex (0, -0.42) expanding upward to (-0.54..0.54, +0.48)
    let e_l = sd_seg(x, y, 0.0, -0.42, -0.54, 0.48) - 0.022;
    let e_r = sd_seg(x, y, 0.0, -0.42, 0.54, 0.48) - 0.022;
    c = blend(
        c,
        [0.46, 0.94, 0.92],
        1.0 - sstep(-0.01, 0.02, e_l.min(e_r)),
    );
    // Concentric pure-memory planes inside cone
    for (cy, rx) in [(0.46f32, 0.52f32), (0.18, 0.35), (-0.10, 0.18)] {
        let ell = ((x / rx).hypot((y - cy) / (rx * 0.22)) - 1.0).abs();
        c = blend(c, [0.76, 0.98, 0.94], (1.0 - sstep(0.02, 0.07, ell)) * 0.80);
    }
    // Luminous sensory-motor apex S
    c = blend(c, [1.0, 0.92, 0.54], (-x.hypot(y + 0.42) * 10.0).exp());
    c
}

fn paint_biopic_spinoza_sun(x: f32, y: f32) -> [f32; 4] {
    // Spinoza Monistic Substance (`斯宾诺莎实体 · Conatus 无限`) radiating golden geometric rays!
    let mut c = ink_canvas(x, y, [0.98, 0.82, 0.34]);
    let r = x.hypot(y);
    let ang = y.atan2(x);
    let rays = 0.5 + 0.5 * (ang * 8.0).cos();
    let halo = (1.0 - sstep(0.24, 0.68, r)) * rays * 0.65;
    c = blend(c, [1.0, 0.86, 0.38], halo);
    // Infinity lemniscate inside golden sun
    let inf_l = ((x + 0.19).hypot(y) - 0.19).abs();
    let inf_r = ((x - 0.19).hypot(y) - 0.19).abs();
    c = blend(
        c,
        [1.0, 0.96, 0.78],
        1.0 - sstep(0.02, 0.055, inf_l.min(inf_r)),
    );
    c
}

/// Bakes a deterministic `512×512` *Qianli Jiangshan* (`千里江山图`) mineral malachite/azurite
/// & antique gold-mist mountain scroll painting for the 3D Hero Portrait Studio backdrop.
fn bake_portrait_backdrop(images: &mut Assets<Image>) -> Handle<Image> {
    const SZ: usize = 512;
    let mut bytes = vec![0u8; SZ * SZ * 4];
    for py in 0..SZ {
        // v in [0, 1] bottom-to-top
        let v = 1.0 - (py as f32 + 0.5) / SZ as f32;
        for px in 0..SZ {
            let u = (px as f32 + 0.5) / SZ as f32;
            let x = u * 2.0 - 1.0;
            let y = v * 2.0 - 1.0;

            // 1. Deep Song ink-celadon antique silk base gradient + subtle vertical weave
            let weave = ((px as f32 * 0.45).sin() * 0.5 + (py as f32 * 0.35).cos() * 0.5) * 0.008;
            let mut r = 0.055 + 0.085 * v + weave;
            let mut g = 0.088 + 0.115 * v + weave;
            let mut b = 0.105 + 0.095 * v + weave;

            // 2. Warm antique golden-silk halo behind the Hero's upper silhouette (`u=0.5, v=0.58`)
            let halo_d = ((u - 0.50) * 1.15).hypot((v - 0.58) * 1.05);
            let halo = (-halo_d * halo_d * 4.2).exp();
            r += halo * 0.22;
            g += halo * 0.19;
            b += halo * 0.10;

            // Delicate concentric moon-disc scroll seal behind shoulders
            let moon_ring = (halo_d - 0.29).abs();
            let ring_a = (1.0 - sstep(0.002, 0.011, moon_ring)) * 0.28;
            r = r * (1.0 - ring_a) + 0.88 * ring_a;
            g = g * (1.0 - ring_a) + 0.74 * ring_a;
            b = b * (1.0 - ring_a) + 0.42 * ring_a;

            // 3. Far azurite misty Song peaks (layered sinusoidal ridgelines)
            let far_h = 0.52
                + 0.13 * (u * 5.2 + 0.6).sin()
                + 0.07 * (u * 11.4 - 1.1).cos()
                + 0.03 * (u * 23.0).sin();
            if v < far_h {
                let depth = ((far_h - v) * 3.8).clamp(0.0, 1.0);
                let mist = (1.0 - depth).powf(1.6);
                let m_r = 0.11 + mist * 0.12;
                let m_g = 0.21 + mist * 0.14;
                let m_b = 0.24 + mist * 0.12;
                let a = sstep(0.0, 0.025, far_h - v) * 0.82;
                r = r * (1.0 - a) + m_r * a;
                g = g * (1.0 - a) + m_g * a;
                b = b * (1.0 - a) + m_b * a;
            }

            // 4. Mid malachite mineral peaks with gold-ochre ridge highlight
            let mid_h = 0.37
                + 0.14 * (u * 4.4 - 0.9).sin().abs()
                + 0.06 * (u * 9.8 + 1.4).sin()
                + 0.025 * (u * 19.2).cos();
            if v < mid_h {
                let d = mid_h - v;
                let crest = (1.0 - sstep(0.0, 0.035, d)) * 0.42;
                let m_r = 0.08 + crest * 0.48;
                let m_g = 0.23 + crest * 0.34;
                let m_b = 0.20 + crest * 0.08;
                let a = sstep(0.0, 0.018, d) * 0.90;
                r = r * (1.0 - a) + m_r * a;
                g = g * (1.0 - a) + m_g * a;
                b = b * (1.0 - a) + m_b * a;
            }

            // 5. Drifting golden-ivory cloud mist ribbon separating mid & foreground crags
            let mist_y = 0.29 + 0.025 * (u * 6.5).sin();
            let mist_band = (-((v - mist_y) / 0.055).powi(2)).exp() * 0.26;
            r = r * (1.0 - mist_band) + 0.72 * mist_band;
            g = g * (1.0 - mist_band) + 0.66 * mist_band;
            b = b * (1.0 - mist_band) + 0.50 * mist_band;

            // 6. Near dark pine-ink rocky foreground slopes framing the pedestal
            let near_h = 0.19 + 0.09 * (x * x) + 0.03 * (u * 15.0 + 0.4).sin();
            if v < near_h {
                let a = sstep(0.0, 0.020, near_h - v) * 0.92;
                r = r * (1.0 - a) + 0.045 * a;
                g = g * (1.0 - a) + 0.068 * a;
                b = b * (1.0 - a) + 0.072 * a;
            }

            // 7. Gentle museum vignette + faint antique gold scroll edge border
            let vig = (1.0 - (x * x * 0.36 + y * y * 0.26)).clamp(0.42, 1.0);
            r *= vig;
            g *= vig;
            b *= vig;

            let edge = x.abs().max(y.abs());
            if edge > 0.94 && edge < 0.955 {
                r = r * 0.65 + 0.86 * 0.35;
                g = g * 0.65 + 0.72 * 0.35;
                b = b * 0.65 + 0.40 * 0.35;
            }

            let idx = (py * SZ + px) * 4;
            bytes[idx] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 3] = 255;
        }
    }
    let img = Image::new(
        Extent3d {
            width: SZ as u32,
            height: SZ as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    images.add(img)
}

/// M51: Bakes a deterministic `512×512` woven Northern Song obsidian-silk damask (`玄墨宋锦团花云纹`)
/// backdrop for `KeyC` (`侠客行卷`) — fine silk warp/weft grain, diagonal Song lattice brocade,
/// subtle bronze-gold ruyi cloud medallions, and warm antique parchment-edge patina!
fn bake_drawer_silk_backdrop(images: &mut Assets<Image>) -> Handle<Image> {
    const SZ: usize = 512;
    let mut bytes = vec![0u8; SZ * SZ * 4];
    for py in 0..SZ {
        let v = (py as f32 + 0.5) / SZ as f32;
        for px in 0..SZ {
            let u = (px as f32 + 0.5) / SZ as f32;
            let x = u * 2.0 - 1.0;
            let y = v * 2.0 - 1.0;

            // Fine Song silk damask warp + weft threads + micro organic fiber slub
            let warp = (px as f32 * 1.55).sin() * 0.5 + 0.5;
            let weft = (py as f32 * 1.35 + (px as f32 * 0.12).sin() * 1.4).sin() * 0.5 + 0.5;
            let twill = (((px + py) as f32) * 0.65).sin() * 0.5 + 0.5;
            let fiber = (warp * 0.42 + weft * 0.38 + twill * 0.20) - 0.5;

            // Repeating Northern Song geometric diamond-lattice brocade (`龟背锦纹`)
            let gx = (u * 14.0).fract() - 0.5;
            let gy = (v * 9.0).fract() - 0.5;
            let diamond = (gx.abs() + gy.abs() - 0.44).abs();
            let lattice = 1.0 - sstep(0.014, 0.046, diamond);
            let inner_d = (gx.abs() + gy.abs() - 0.22).abs();
            let floret = (1.0 - sstep(0.012, 0.040, inner_d)) * 0.65;

            // Subtle cloud-scroll watermarks (`云纹暗花`) drifting across upper & lower bands
            let cloud_w = ((u * 18.0 + (v * 9.0).sin() * 1.8).sin()
                * (v * 14.0 + (u * 7.0).cos() * 1.4).cos())
            .abs();
            let damask_sheen = (lattice * 0.55 + floret * 0.45 + cloud_w * 0.28).clamp(0.0, 1.0);

            // Warm museum obsidian-lacquer silk base with subtle top-center lantern glow
            let lamp_d = ((u - 0.50) * 1.1).hypot((v - 0.34) * 1.4);
            let lamp_glow = (-lamp_d * lamp_d * 2.6).exp();
            let mut r = 0.082 + lamp_glow * 0.056 + fiber * 0.032 + damask_sheen * 0.072;
            let mut g = 0.070 + lamp_glow * 0.045 + fiber * 0.026 + damask_sheen * 0.058;
            let mut b = 0.058 + lamp_glow * 0.028 + fiber * 0.020 + damask_sheen * 0.038;

            // Delicate antique-gold double key-fret frame border along outer edges
            let edge = x.abs().max(y.abs());
            if (edge > 0.962 && edge < 0.974) || (edge > 0.940 && edge < 0.946) {
                r = r * 0.58 + 0.84 * 0.42;
                g = g * 0.58 + 0.68 * 0.42;
                b = b * 0.58 + 0.36 * 0.42;
            }

            // Gentle museum vignette framing the scroll
            let vig = (1.0 - (x * x * 0.24 + y * y * 0.20)).clamp(0.62, 1.0);
            r *= vig;
            g *= vig;
            b *= vig;

            let idx = (py * SZ + px) * 4;
            bytes[idx] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
            bytes[idx + 3] = 248;
        }
    }
    let img = Image::new(
        Extent3d {
            width: SZ as u32,
            height: SZ as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    images.add(img)
}
