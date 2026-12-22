//! Procedural **Northern Song Ink-Wash × Gilt-Cloisonné Artistic Icon Bakery** (`128 × 128` RGBA).
//!
//! Synthesizes 70 distinct, anti-aliased artistic UI emblems directly into Bevy `Assets<Image>` at
//! startup (100% deterministic, zero binary asset bloat) covering all 8 equipment slots, 9 gems,
//! 8 martial skill categories, 4 misc/curio icons, 6 Song gastronomy categories, 8 biopic
//! medallions, all **6 `WeaponClass` silhouettes**, all **17 `MaterialKind` botanical/ore/culinary
//! silhouettes**, and all **4 `MenpaiId` sect emblems**.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use jianghu_core::{MATERIAL_COUNT, MaterialKind, MenpaiId, WeaponClass};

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
    /// VIS-22 / B8: 6 distinct Northern Song `WeaponClass` silhouettes (`Jian`, `Dadao`, `Qiang`, `Tiegon`, `Tieshan`, `Shuangbi`).
    #[allow(dead_code)]
    pub weapons: [Handle<Image>; 6],
    /// VIS-22 / B8: 17 distinct `MaterialKind` silhouettes (`Honeysuckle`..`SnowPear`).
    #[allow(dead_code)]
    pub materials: [Handle<Image>; MATERIAL_COUNT],
    /// VIS-22 / B8: 4 distinct `MenpaiId` sect emblems (`Gaibang`, `DaliTianlong`, `Wudang`, `Xiaoyao`).
    #[allow(dead_code)]
    pub menpai: [Handle<Image>; 4],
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
        let weapons = [
            bake_icon(images, paint_weapon_jian),
            bake_icon(images, paint_weapon_dadao),
            bake_icon(images, paint_weapon_qiang),
            bake_icon(images, paint_weapon_tiegon),
            bake_icon(images, paint_weapon_tieshan),
            bake_icon(images, paint_weapon_shuangbi),
        ];
        let materials = [
            bake_icon(images, paint_mat_honeysuckle),
            bake_icon(images, paint_mat_wild_ginseng),
            bake_icon(images, paint_mat_purple_reishi),
            bake_icon(images, paint_mat_bamboo_shoot),
            bake_icon(images, paint_mat_canal_carp),
            bake_icon(images, paint_mat_lotus_root),
            bake_icon(images, paint_mat_cold_iron_ore),
            bake_icon(images, paint_mat_cinnabar_ore),
            bake_icon(images, paint_mat_snow_lotus),
            bake_icon(images, paint_mat_camel_date),
            bake_icon(images, paint_mat_mutton_cut),
            bake_icon(images, paint_mat_longjing_tea),
            bake_icon(images, paint_mat_star_iron_shard),
            bake_icon(images, paint_mat_amber_resin),
            bake_icon(images, paint_mat_honey_peach),
            bake_icon(images, paint_mat_mandarin_orange),
            bake_icon(images, paint_mat_snow_pear),
        ];
        let menpai = [
            bake_icon(images, paint_menpai_gaibang),
            bake_icon(images, paint_menpai_dali_tianlong),
            bake_icon(images, paint_menpai_wudang),
            bake_icon(images, paint_menpai_xiaoyao),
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
            weapons,
            materials,
            menpai,
            portrait_backdrop,
            drawer_silk_backdrop,
        }
    }

    #[inline]
    #[allow(dead_code)]
    pub fn weapon_icon(&self, class: WeaponClass) -> &Handle<Image> {
        &self.weapons[class as usize]
    }

    #[inline]
    #[allow(dead_code)]
    pub fn material_icon(&self, kind: MaterialKind) -> &Handle<Image> {
        &self.materials[kind as usize]
    }

    #[inline]
    #[allow(dead_code)]
    pub fn menpai_icon(&self, menpai: MenpaiId) -> &Handle<Image> {
        &self.menpai[menpai as usize]
    }

    #[inline]
    #[allow(dead_code)]
    pub const fn total_unique_icons(&self) -> usize {
        self.equip.len()
            + self.gems.len()
            + self.skills.len()
            + self.misc.len()
            + self.gastro.len()
            + self.biopic.len()
            + self.weapons.len()
            + self.materials.len()
            + self.menpai.len()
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

// =============================================================================
// VIS-22 / B8: 6 Distinct Northern Song Weapon Class Silhouettes
// =============================================================================

fn paint_weapon_jian(x: f32, y: f32) -> [f32; 4] {
    // `青霜长剑` — slender double-edged straight Song Jian with jade pommel & frost-cyan qi slash
    let mut c = ink_canvas(x, y, [0.30, 0.86, 0.96]);
    let u = (x + y) * std::f32::consts::FRAC_1_SQRT_2;
    let v = (y - x) * std::f32::consts::FRAC_1_SQRT_2;
    let arc = (1.0 - sstep(0.02, 0.13, ((x - 0.14).hypot(y - 0.14) - 0.62).abs()))
        * sstep(-0.15, 0.55, u);
    c = blend(c, [0.46, 0.96, 1.0], arc * 0.54);
    let bw = (0.078 * (1.0 - ((u + 0.18) / 1.08).clamp(0.0, 1.0) * 0.86)).max(0.010);
    if u > -0.22 && u < 0.88 {
        let m = 1.0 - sstep(bw - 0.016, bw + 0.016, v.abs());
        let ridge = 1.0 - sstep(0.0, 0.018, v.abs());
        c = blend(
            c,
            [
                0.78 + ridge * 0.22,
                0.88 + ridge * 0.12,
                0.95 + ridge * 0.05,
            ],
            m,
        );
    }
    let gd = sd_box(u + 0.24, v, 0.048, 0.27);
    c = blend(c, [0.94, 0.74, 0.28], 1.0 - sstep(-0.014, 0.018, gd));
    let hilt = sd_box(u + 0.47, v, 0.18, 0.044);
    c = blend(c, [0.16, 0.26, 0.44], 1.0 - sstep(-0.014, 0.018, hilt));
    let pom = (u + 0.68).hypot(v) - 0.072;
    c = blend(c, [0.30, 0.88, 0.72], 1.0 - sstep(-0.014, 0.018, pom));
    let tas = sd_seg(x, y, -0.49, -0.49, -0.66, -0.18) - 0.028;
    c = blend(c, [0.90, 0.24, 0.16], 1.0 - sstep(-0.012, 0.018, tas));
    c
}

fn paint_weapon_dadao(x: f32, y: f32) -> [f32; 4] {
    // `斩马大刀` — heavy broad-tipped curved single-edge saber with spine rings & amber cleave arc
    let mut c = ink_canvas(x, y, [0.98, 0.56, 0.20]);
    let u = (x + y) * std::f32::consts::FRAC_1_SQRT_2;
    let v = (y - x) * std::f32::consts::FRAC_1_SQRT_2;
    let curve_center = 0.09 * ((u + 0.12).max(0.0)).powf(1.6);
    let belly = 0.10 + 0.13 * ((u + 0.16) / 0.96).clamp(0.0, 1.0).powf(1.2);
    if u > -0.20 && u < 0.82 {
        let local_v = v - curve_center;
        let in_blade = local_v > -0.055 && local_v < belly;
        let tip_clip = u < 0.74 || local_v < belly * (1.0 - (u - 0.74) / 0.09);
        if in_blade && tip_clip {
            let edge_hi = 1.0 - sstep(0.0, 0.055, (belly - local_v).abs());
            c = blend(
                c,
                [
                    0.56 + edge_hi * 0.40,
                    0.58 + edge_hi * 0.36,
                    0.62 + edge_hi * 0.32,
                ],
                0.96,
            );
        }
    }
    // Spine fuller bronze ring-guard + brass pommel ring
    let gd = sd_box(u + 0.22, v, 0.055, 0.20);
    c = blend(c, [0.92, 0.68, 0.24], 1.0 - sstep(-0.015, 0.02, gd));
    let hilt = sd_box(u + 0.46, v, 0.20, 0.056);
    c = blend(c, [0.42, 0.16, 0.12], 1.0 - sstep(-0.015, 0.02, hilt));
    let ring = ((u + 0.70).hypot(v) - 0.095).abs() - 0.026;
    c = blend(c, [0.96, 0.78, 0.30], 1.0 - sstep(-0.012, 0.018, ring));
    // Flaming cleave arc along outer edge
    let slash =
        (1.0 - sstep(0.02, 0.11, ((x + 0.16).hypot(y - 0.22) - 0.66).abs())) * sstep(-0.1, 0.5, u);
    c = blend(c, [1.0, 0.66, 0.24], slash * 0.65);
    c
}

fn paint_weapon_qiang(x: f32, y: f32) -> [f32; 4] {
    // `银龙长枪` — full-span diagonal spear shaft, leaf-blade silver head & crimson horsehair tassel
    let mut c = ink_canvas(x, y, [0.92, 0.32, 0.24]);
    let u = (x + y) * std::f32::consts::FRAC_1_SQRT_2;
    let v = (y - x) * std::f32::consts::FRAC_1_SQRT_2;
    // Long seasoned ash-wood spear shaft
    let shaft = sd_box(u + 0.24, v, 0.68, 0.036);
    c = blend(c, [0.54, 0.36, 0.18], 1.0 - sstep(-0.012, 0.016, shaft));
    // Butt cap ferrule
    let butt = sd_box(u + 0.88, v, 0.06, 0.046);
    c = blend(c, [0.88, 0.72, 0.30], 1.0 - sstep(-0.012, 0.016, butt));
    // Crimson horsehair tassel (`红缨`) flaring behind the spearhead
    let tassel_u = u - 0.34;
    if tassel_u > -0.18 && tassel_u < 0.06 {
        let tw = 0.05 + ((-tassel_u + 0.06) / 0.24) * 0.16;
        let m = 1.0 - sstep(tw - 0.025, tw + 0.025, v.abs());
        let hair = 0.82 + 0.18 * (v * 42.0).sin();
        c = blend(c, [0.92 * hair, 0.18 * hair, 0.14 * hair], m * 0.95);
    }
    // Leaf-shaped silver-steel spearhead (`枪头`)
    let head_u = u - 0.44;
    if head_u > 0.0 && head_u < 0.48 {
        let hw = (0.13 * (head_u / 0.14).min(1.0) * (1.0 - ((head_u - 0.12).max(0.0) / 0.36)))
            .max(0.010);
        let m = 1.0 - sstep(hw - 0.016, hw + 0.016, v.abs());
        let ridge = 1.0 - sstep(0.0, 0.02, v.abs());
        c = blend(c, [0.84 + ridge * 0.16, 0.90 + ridge * 0.10, 0.96], m);
    }
    c
}

fn paint_weapon_tiegon(x: f32, y: f32) -> [f32; 4] {
    // `打狗盘龙棍` — emerald bamboo-iron segmented staff with brass nodes & coiled dragon aura
    let mut c = ink_canvas(x, y, [0.24, 0.90, 0.56]);
    let u = (x + y) * std::f32::consts::FRAC_1_SQRT_2;
    let v = (y - x) * std::f32::consts::FRAC_1_SQRT_2;
    let staff = sd_box(u, v, 0.84, 0.058);
    let shade = 0.78 + 0.26 * (1.0 - (v / 0.06).abs()).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.18 * shade, 0.66 * shade, 0.38 * shade],
        1.0 - sstep(-0.015, 0.02, staff),
    );
    // Bamboo & brass ferrule node rings along the staff
    for nu in [-0.78f32, -0.36, 0.0, 0.36, 0.78] {
        let node = sd_box(u - nu, v, 0.032, 0.076);
        c = blend(c, [0.94, 0.76, 0.30], 1.0 - sstep(-0.012, 0.016, node));
    }
    // Coiling golden dragon qi ribbon wrapping the staff
    let wave_v = (u * 7.5).sin() * 0.24;
    if u.abs() < 0.72 {
        let rib = (v - wave_v).abs();
        c = blend(
            c,
            [0.98, 0.86, 0.38],
            (1.0 - sstep(0.016, 0.044, rib)) * 0.82,
        );
    }
    c
}

fn paint_weapon_tieshan(x: f32, y: f32) -> [f32; 4] {
    // `逍遥铁扇` — open 7-rib folding iron war-fan with Song ink landscape & golden spokes
    let mut c = ink_canvas(x, y, [0.34, 0.84, 0.78]);
    let ox = x;
    let oy = y + 0.46;
    let r = ox.hypot(oy);
    let ang = oy.atan2(ox) - std::f32::consts::FRAC_PI_2;
    let in_sector = ang.abs() < 1.08 && r > 0.28 && r < 0.94;
    if in_sector {
        let leaf_a = (1.0 - sstep(0.90, 0.95, r))
            * sstep(0.27, 0.32, r)
            * (1.0 - sstep(1.02, 1.09, ang.abs()));
        // Delicate ink-wash mountain band painted across the silk fan leaf
        let mtn = 0.62 + 0.08 * (ang * 5.0).sin() + 0.04 * (ang * 11.0).cos();
        let is_mtn = r < mtn;
        let leaf_col = if is_mtn {
            [0.24, 0.44, 0.48]
        } else {
            [0.92, 0.88, 0.78]
        };
        c = blend(c, leaf_col, leaf_a * 0.95);
        // Razor steel outer rim on the iron fan
        let rim = 1.0 - sstep(0.012, 0.032, (r - 0.91).abs());
        c = blend(c, [0.86, 0.92, 0.96], rim * leaf_a);
    }
    // 7 gilded iron fan ribs converging to pivot rivet
    for i in 0..7 {
        let a = -1.04 + (i as f32 / 6.0) * 2.08 + std::f32::consts::FRAC_PI_2;
        let d = sd_seg(x, y, 0.0, -0.46, a.cos() * 0.92, -0.46 + a.sin() * 0.92);
        c = blend(c, [0.88, 0.70, 0.28], 1.0 - sstep(0.012, 0.026, d));
    }
    let rivet = ox.hypot(oy) - 0.075;
    c = blend(c, [0.96, 0.82, 0.36], 1.0 - sstep(-0.012, 0.018, rivet));
    c
}

fn paint_weapon_shuangbi(x: f32, y: f32) -> [f32; 4] {
    // `幽影双匕` — twin crossed curved assassin daggers with violet-indigo shadow trails
    let mut c = ink_canvas(x, y, [0.66, 0.40, 0.96]);
    for sign in [-1.0_f32, 1.0_f32] {
        let sx = x * sign;
        let u = (sx + y) * std::f32::consts::FRAC_1_SQRT_2;
        let v = (y - sx) * std::f32::consts::FRAC_1_SQRT_2;
        let curve = 0.06 * ((u + 0.1).max(0.0)).powi(2);
        let bw = (0.072 * (1.0 - ((u + 0.14) / 0.82).clamp(0.0, 1.0) * 0.85)).max(0.010);
        if u > -0.16 && u < 0.68 {
            let m = 1.0 - sstep(bw - 0.016, bw + 0.016, (v - curve).abs());
            let edge = 1.0 - sstep(0.0, 0.025, (v - curve - bw * 0.4).abs());
            c = blend(
                c,
                [0.52 + edge * 0.44, 0.46 + edge * 0.44, 0.72 + edge * 0.26],
                m,
            );
        }
        let gd = sd_box(u + 0.18, v, 0.042, 0.17);
        c = blend(c, [0.92, 0.74, 0.30], 1.0 - sstep(-0.012, 0.016, gd));
        let hilt = sd_box(u + 0.38, v, 0.15, 0.040);
        c = blend(c, [0.18, 0.14, 0.28], 1.0 - sstep(-0.012, 0.016, hilt));
    }
    c
}

// =============================================================================
// VIS-22 / B8: 17 Distinct `MaterialKind` Northern Song Silhouettes
// =============================================================================

fn paint_mat_honeysuckle(x: f32, y: f32) -> [f32; 4] {
    // `金银花` — twin golden-and-ivory blossoms on emerald vine
    let mut c = ink_canvas(x, y, [0.94, 0.84, 0.32]);
    let vine =
        sd_seg(x, y, -0.45, -0.58, 0.12, 0.12).min(sd_seg(x, y, 0.12, 0.12, 0.46, -0.18)) - 0.030;
    c = blend(c, [0.24, 0.68, 0.34], 1.0 - sstep(-0.014, 0.018, vine));
    for &(bx, by, col) in &[
        (-0.22_f32, 0.24_f32, [0.98_f32, 0.82, 0.24]),
        (0.28, 0.22, [0.96, 0.94, 0.84]),
    ] {
        let r = (x - bx).hypot(y - by);
        let ang = (y - by).atan2(x - bx);
        let pet = 0.20 + 0.11 * (ang * 2.5).cos().abs();
        c = blend(c, col, 1.0 - sstep(pet - 0.02, pet + 0.025, r));
        c = blend(c, [0.92, 0.56, 0.16], 1.0 - sstep(0.05, 0.08, r));
    }
    c
}

fn paint_mat_wild_ginseng(x: f32, y: f32) -> [f32; 4] {
    // `野山参` — forked ivory taproot with crimson berry crown & emerald leaves
    let mut c = ink_canvas(x, y, [0.88, 0.72, 0.38]);
    let body = sd_seg(x, y, 0.0, 0.14, 0.0, -0.18) - 0.13;
    let leg_l = sd_seg(x, y, -0.04, -0.16, -0.32, -0.62) - 0.065;
    let leg_r = sd_seg(x, y, 0.04, -0.16, 0.30, -0.60) - 0.065;
    let arm_l = sd_seg(x, y, -0.08, 0.04, -0.38, -0.06) - 0.042;
    let arm_r = sd_seg(x, y, 0.08, 0.04, 0.38, -0.02) - 0.042;
    let root = body.min(leg_l).min(leg_r).min(arm_l).min(arm_r);
    c = blend(c, [0.90, 0.82, 0.62], 1.0 - sstep(-0.018, 0.024, root));
    let stem = sd_seg(x, y, 0.0, 0.18, 0.0, 0.48) - 0.025;
    let lf_l = sd_seg(x, y, 0.0, 0.36, -0.34, 0.52) - 0.055;
    let lf_r = sd_seg(x, y, 0.0, 0.36, 0.34, 0.52) - 0.055;
    c = blend(
        c,
        [0.24, 0.68, 0.34],
        1.0 - sstep(-0.015, 0.02, stem.min(lf_l).min(lf_r)),
    );
    for &(rx, ry) in &[(-0.08_f32, 0.56_f32), (0.08, 0.56), (0.0, 0.66)] {
        c = blend(
            c,
            [0.92, 0.20, 0.16],
            1.0 - sstep(0.06, 0.09, (x - rx).hypot(y - ry)),
        );
    }
    c
}

fn paint_mat_purple_reishi(x: f32, y: f32) -> [f32; 4] {
    // `紫云灵芝` — tiered glossy violet-crimson lingzhi cap with gilded rings
    let mut c = ink_canvas(x, y, [0.74, 0.34, 0.90]);
    let stipe = sd_seg(x, y, -0.08, -0.58, 0.0, 0.10) - 0.095;
    c = blend(c, [0.46, 0.16, 0.36], 1.0 - sstep(-0.015, 0.02, stipe));
    let cap1 = ((x / 0.64).hypot((y - 0.18) / 0.28)) - 1.0;
    let cap2 = (((x + 0.22) / 0.36).hypot((y + 0.14) / 0.17)) - 1.0;
    let cap = cap1.min(cap2);
    let sheen = 0.72 + 0.34 * ((x * 5.0).cos() * 0.5 + 0.5);
    c = blend(
        c,
        [0.64 * sheen, 0.20 * sheen, 0.74 * sheen],
        1.0 - sstep(-0.02, 0.025, cap),
    );
    let rim = (cap1.abs() - 0.045).max(y - 0.26);
    c = blend(
        c,
        [0.96, 0.80, 0.36],
        (1.0 - sstep(-0.02, 0.03, rim)) * 0.85,
    );
    c
}

fn paint_mat_bamboo_shoot(x: f32, y: f32) -> [f32; 4] {
    // `鲜嫩春笋` — conical golden-brown husked bamboo shoot with fresh jade sprout tip
    let mut c = ink_canvas(x, y, [0.42, 0.84, 0.38]);
    let t = ((y + 0.58) / 1.24).clamp(0.0, 1.0);
    let half_w = 0.44 * (1.0 - t * 0.88);
    if y > -0.60 && y < 0.66 {
        let body = 1.0 - sstep(half_w - 0.022, half_w + 0.022, x.abs());
        let husk = ((y * 12.0 + x.abs() * 5.0).sin() * 0.5 + 0.5).powf(0.7);
        let col = if t > 0.68 {
            [0.44, 0.84, 0.38]
        } else {
            [0.66 - husk * 0.16, 0.46 - husk * 0.10, 0.22]
        };
        c = blend(c, col, body);
    }
    c
}

fn paint_mat_canal_carp(x: f32, y: f32) -> [f32; 4] {
    // `汴河青鲤` — leaping arched blue-green carp with flared tail fin & water ripple
    let mut c = ink_canvas(x, y, [0.24, 0.74, 0.94]);
    let arch_y = y - 0.18 * (1.0 - (x * 1.4).powi(2));
    let body = ((x / 0.52).hypot(arch_y / 0.22)) - 1.0;
    let tail = sd_seg(x, y, -0.46, -0.02, -0.72, 0.24)
        .min(sd_seg(x, y, -0.46, -0.02, -0.72, -0.26))
        - 0.065;
    let fin = sd_seg(x, y, -0.06, 0.26, 0.18, 0.46) - 0.055;
    let fish = body.min(tail).min(fin);
    let scale = 0.84 + 0.16 * (x * 24.0).sin() * (y * 24.0).cos();
    c = blend(
        c,
        [0.24 * scale, 0.64 * scale, 0.78 * scale],
        1.0 - sstep(-0.02, 0.025, fish),
    );
    c = blend(
        c,
        [0.98, 0.92, 0.64],
        1.0 - sstep(0.04, 0.07, (x - 0.32).hypot(y - 0.12)),
    );
    let ripple = ((x / 0.64).hypot((y + 0.52) / 0.12) - 1.0).abs();
    c = blend(
        c,
        [0.64, 0.92, 1.0],
        (1.0 - sstep(0.02, 0.06, ripple)) * 0.75,
    );
    c
}

fn paint_mat_lotus_root(x: f32, y: f32) -> [f32; 4] {
    // `白莲藕节` — crisp ivory lotus root cross-section showing 7 radial air holes
    let mut c = ink_canvas(x, y, [0.90, 0.82, 0.68]);
    let r = x.hypot(y);
    let disc = 1.0 - sstep(0.56, 0.61, r);
    c = blend(c, [0.82, 0.72, 0.56], disc);
    let inner = 1.0 - sstep(0.49, 0.54, r);
    c = blend(c, [0.95, 0.91, 0.82], inner);
    // Center hole + 6 surrounding radial chambers
    c = blend(c, [0.22, 0.16, 0.12], 1.0 - sstep(0.055, 0.078, r));
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0;
        let hx = a.cos() * 0.28;
        let hy = a.sin() * 0.28;
        c = blend(
            c,
            [0.22, 0.16, 0.12],
            1.0 - sstep(0.085, 0.115, (x - hx).hypot(y - hy)),
        );
    }
    c
}

fn paint_mat_cold_iron_ore(x: f32, y: f32) -> [f32; 4] {
    // `寒铁矿石` — angular faceted slate-steel iron ore nugget with icy blue mineral veins
    let mut c = ink_canvas(x, y, [0.40, 0.72, 0.96]);
    let chunk = ((x * 0.95 + y * 0.25).abs().max((x * 0.35 - y * 0.92).abs()))
        .max((x - 0.12).hypot(y + 0.06) * 0.88)
        - 0.56;
    let facet = 0.62 + 0.38 * ((x * 4.5 - y * 3.5).sin() * 0.5 + 0.5);
    c = blend(
        c,
        [0.28 * facet, 0.36 * facet, 0.46 * facet],
        1.0 - sstep(-0.02, 0.025, chunk),
    );
    let v1 = sd_seg(x, y, -0.34, 0.22, 0.24, -0.14);
    let v2 = sd_seg(x, y, -0.10, -0.32, 0.36, 0.20);
    c = blend(
        c,
        [0.54, 0.88, 1.0],
        (1.0 - sstep(0.02, 0.055, v1.min(v2))) * (1.0 - sstep(-0.02, 0.02, chunk)),
    );
    c
}

fn paint_mat_cinnabar_ore(x: f32, y: f32) -> [f32; 4] {
    // `赤铜精砂` — jagged vermilion-crimson cinnabar crystal cluster rising from dark stone
    let mut c = ink_canvas(x, y, [0.96, 0.28, 0.18]);
    let base = ((x / 0.58).hypot((y + 0.34) / 0.26)) - 1.0;
    c = blend(c, [0.22, 0.18, 0.18], 1.0 - sstep(-0.02, 0.025, base));
    for &(ax, ay, bx, by, w) in &[
        (-0.24_f32, -0.22_f32, -0.40_f32, 0.36_f32, 0.12_f32),
        (0.0, -0.20, 0.04, 0.58, 0.14),
        (0.24, -0.22, 0.42, 0.28, 0.11),
    ] {
        let d = sd_seg(x, y, ax, ay, bx, by) - w;
        let hi = 0.78 + 0.22 * (y + 0.5).clamp(0.0, 1.0);
        c = blend(
            c,
            [0.94 * hi, 0.20 * hi, 0.14 * hi],
            1.0 - sstep(-0.018, 0.022, d),
        );
    }
    c
}

fn paint_mat_snow_lotus(x: f32, y: f32) -> [f32; 4] {
    // `天山雪莲` — luminous icy-white alpine snow lotus rosette over glacier blue
    let mut c = ink_canvas(x, y, [0.58, 0.90, 1.0]);
    let r = x.hypot(y);
    let ang = y.atan2(x);
    let outer = 0.44 + 0.22 * (ang * 5.0).cos().abs();
    c = blend(
        c,
        [0.74, 0.92, 1.0],
        1.0 - sstep(outer - 0.025, outer + 0.025, r),
    );
    let inner = 0.26 + 0.14 * (ang * 5.0 + 0.62).cos().abs();
    c = blend(
        c,
        [0.96, 0.98, 1.0],
        1.0 - sstep(inner - 0.02, inner + 0.025, r),
    );
    c = blend(c, [0.98, 0.86, 0.44], 1.0 - sstep(0.09, 0.14, r));
    c
}

fn paint_mat_camel_date(x: f32, y: f32) -> [f32; 4] {
    // `西域胡枣` — cluster of 3 glossy mahogany-red desert dates with amber twig
    let mut c = ink_canvas(x, y, [0.90, 0.44, 0.22]);
    let twig = sd_seg(x, y, 0.0, 0.58, -0.26, 0.10)
        .min(sd_seg(x, y, 0.0, 0.58, 0.28, 0.14))
        .min(sd_seg(x, y, 0.0, 0.58, 0.02, -0.14))
        - 0.024;
    c = blend(c, [0.56, 0.38, 0.18], 1.0 - sstep(-0.012, 0.016, twig));
    for &(dx, dy) in &[(-0.30_f32, -0.06_f32), (0.30, -0.02), (0.0, -0.34)] {
        let d = ((x - dx) / 0.20).hypot((y - dy) / 0.28) - 1.0;
        let gloss = (-((x - dx + 0.06).hypot(y - dy - 0.08) * 9.0)).exp();
        c = blend(
            c,
            [
                0.64 + gloss * 0.34,
                0.16 + gloss * 0.26,
                0.10 + gloss * 0.14,
            ],
            1.0 - sstep(-0.02, 0.025, d),
        );
    }
    c
}

fn paint_mat_mutton_cut(x: f32, y: f32) -> [f32; 4] {
    // `塞外羊腿` — bone-in roasted frontier leg of lamb with white marrow bone & glaze
    let mut c = ink_canvas(x, y, [0.92, 0.46, 0.24]);
    let u = (x + y) * std::f32::consts::FRAC_1_SQRT_2;
    let v = (y - x) * std::f32::consts::FRAC_1_SQRT_2;
    let bone = sd_box(u + 0.42, v, 0.28, 0.068)
        .min((u + 0.68).hypot(v - 0.06) - 0.075)
        .min((u + 0.68).hypot(v + 0.06) - 0.075);
    c = blend(c, [0.94, 0.90, 0.80], 1.0 - sstep(-0.015, 0.02, bone));
    let roast = ((u - 0.18) / 0.46).hypot(v / 0.28) - 1.0;
    let char_glaze = 0.78 + 0.22 * (v * 9.0).cos();
    c = blend(
        c,
        [0.74 * char_glaze, 0.28 * char_glaze, 0.16 * char_glaze],
        1.0 - sstep(-0.02, 0.025, roast),
    );
    let fat_ring = ((u + 0.18) / 0.14).hypot(v / 0.19) - 1.0;
    c = blend(
        c,
        [0.96, 0.88, 0.74],
        (1.0 - sstep(-0.02, 0.025, fat_ring)) * 0.85,
    );
    c
}

fn paint_mat_longjing_tea(x: f32, y: f32) -> [f32; 4] {
    // `明前龙井` — crisp trio of flat sword-shaped emerald West Lake tea buds (`一芽两叶`)
    let mut c = ink_canvas(x, y, [0.30, 0.88, 0.48]);
    for &(ax, ay, bx, by, w) in &[
        (0.0_f32, -0.52_f32, 0.0_f32, 0.56_f32, 0.10_f32),
        (-0.04, -0.44, -0.46, 0.30, 0.095),
        (0.04, -0.44, 0.46, 0.28, 0.095),
    ] {
        let d = sd_seg(x, y, ax, ay, bx, by) - w;
        let vein = sd_seg(x, y, ax, ay, bx, by) - 0.014;
        c = blend(c, [0.22, 0.74, 0.38], 1.0 - sstep(-0.015, 0.02, d));
        c = blend(c, [0.68, 0.96, 0.62], 1.0 - sstep(-0.01, 0.015, vein));
    }
    c
}

fn paint_mat_star_iron_shard(x: f32, y: f32) -> [f32; 4] {
    // `天外陨铁` — sharp cosmic indigo-silver meteorite shard with golden starburst fractures
    let mut c = ink_canvas(x, y, [0.56, 0.50, 0.98]);
    let s1 = sd_seg(x, y, -0.44, -0.52, 0.42, 0.56) - 0.22;
    let s2 = sd_seg(x, y, -0.22, 0.34, 0.38, -0.34) - 0.16;
    let shard = s1.min(s2);
    c = blend(c, [0.20, 0.22, 0.38], 1.0 - sstep(-0.02, 0.025, shard));
    let crack = sd_seg(x, y, -0.18, -0.24, 0.24, 0.32).min(sd_seg(x, y, -0.24, 0.12, 0.28, -0.14));
    c = blend(c, [1.0, 0.88, 0.42], 1.0 - sstep(0.012, 0.032, crack));
    let star = (-((x - 0.12).hypot(y - 0.18) * 10.0)).exp();
    c = blend(c, [1.0, 0.96, 0.72], star * 0.95);
    c
}

fn paint_mat_amber_resin(x: f32, y: f32) -> [f32; 4] {
    // `松烟琥珀` — translucent honey-gold teardrop amber gem with suspended pine motif
    let mut c = ink_canvas(x, y, [0.98, 0.68, 0.16]);
    let taper = 0.44 * (1.0 - ((y + 0.24) / 0.88).clamp(0.0, 1.0) * 0.72);
    let drop = ((x / taper.max(0.06)).hypot((y + 0.08) / 0.56)) - 1.0;
    let glow = 0.68 + 0.38 * (1.0 - (x + 0.08).hypot(y + 0.12)).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.98 * glow, 0.62 * glow, 0.10 * glow],
        1.0 - sstep(-0.02, 0.025, drop),
    );
    let needle = sd_seg(x, y, -0.16, -0.24, 0.14, 0.18) - 0.018;
    c = blend(
        c,
        [0.34, 0.18, 0.06],
        (1.0 - sstep(-0.01, 0.016, needle)) * 0.80,
    );
    let spec = (-((x + 0.16).hypot(y - 0.08) * 8.0)).exp();
    c = blend(c, [1.0, 0.96, 0.76], spec * 0.92);
    c
}

fn paint_mat_honey_peach(x: f32, y: f32) -> [f32; 4] {
    // `姑苏水蜜桃` — pointed blush-pink Jiangnan honey peach with twin green leaves
    let mut c = ink_canvas(x, y, [0.98, 0.56, 0.62]);
    let lobe_l = (x + 0.16).hypot(y + 0.08) - 0.36;
    let lobe_r = (x - 0.16).hypot(y + 0.08) - 0.36;
    let tip = sd_seg(x, y, 0.0, 0.04, 0.0, 0.48) - 0.14;
    let peach = lobe_l.min(lobe_r).min(tip);
    let blush = ((y + 0.36) / 0.84).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.98, 0.78 - blush * 0.36, 0.74 - blush * 0.26],
        1.0 - sstep(-0.02, 0.025, peach),
    );
    let lf =
        sd_seg(x, y, 0.0, -0.44, 0.42, -0.56).min(sd_seg(x, y, 0.0, -0.44, -0.40, -0.54)) - 0.065;
    c = blend(c, [0.26, 0.74, 0.36], 1.0 - sstep(-0.015, 0.02, lf));
    c
}

fn paint_mat_mandarin_orange(x: f32, y: f32) -> [f32; 4] {
    // `洞庭蜜柑` — bright dimpled tangerine mandarin with calyx star & citrus leaf
    let mut c = ink_canvas(x, y, [0.98, 0.56, 0.12]);
    let fruit = ((x / 0.54).hypot((y + 0.08) / 0.46)) - 1.0;
    let dimple = 0.90 + 0.10 * ((x * 26.0).sin() * (y * 26.0).cos());
    c = blend(
        c,
        [0.98 * dimple, 0.52 * dimple, 0.08 * dimple],
        1.0 - sstep(-0.02, 0.025, fruit),
    );
    let stem = sd_seg(x, y, 0.0, 0.38, 0.04, 0.58) - 0.028;
    let leaf = sd_seg(x, y, 0.04, 0.50, 0.42, 0.62) - 0.075;
    c = blend(
        c,
        [0.24, 0.74, 0.32],
        1.0 - sstep(-0.015, 0.02, stem.min(leaf)),
    );
    c
}

fn paint_mat_snow_pear(x: f32, y: f32) -> [f32; 4] {
    // `雪花冰梨` — tall pale-ivory gourd-waisted snow pear with curved twig
    let mut c = ink_canvas(x, y, [0.92, 0.90, 0.64]);
    let base = x.hypot(y + 0.24) - 0.38;
    let neck = x.hypot(y - 0.18) - 0.24;
    let pear = base.min(neck);
    let sheen = 0.84 + 0.16 * (0.4 - x * 0.6 + y * 0.4).clamp(0.0, 1.0);
    c = blend(
        c,
        [0.96 * sheen, 0.93 * sheen, 0.72 * sheen],
        1.0 - sstep(-0.02, 0.025, pear),
    );
    let twig = sd_seg(x, y, 0.0, 0.42, 0.14, 0.66) - 0.028;
    c = blend(c, [0.46, 0.30, 0.16], 1.0 - sstep(-0.012, 0.016, twig));
    c
}

// =============================================================================
// VIS-22 / B8: 4 Distinct `MenpaiId` Sect Emblems
// =============================================================================

fn paint_menpai_gaibang(x: f32, y: f32) -> [f32; 4] {
    // `丐帮` — emerald bamboo dog-beating rod crossed with golden wine gourd (`降龙打狗`)
    let mut c = ink_canvas(x, y, [0.24, 0.94, 0.64]);
    let rod = sd_seg(x, y, -0.62, -0.54, 0.62, 0.56) - 0.055;
    c = blend(c, [0.20, 0.78, 0.44], 1.0 - sstep(-0.015, 0.02, rod));
    let gourd = (x - 0.18).hypot(y + 0.24) - 0.24;
    let gourd_top = (x - 0.04).hypot(y - 0.04) - 0.14;
    c = blend(
        c,
        [0.94, 0.74, 0.26],
        1.0 - sstep(-0.015, 0.02, gourd.min(gourd_top)),
    );
    let ring = 1.0 - sstep(0.018, 0.048, (x.hypot(y) - 0.66).abs());
    c = blend(c, [0.30, 0.96, 0.66], ring * 0.72);
    c
}

fn paint_menpai_dali_tianlong(x: f32, y: f32) -> [f32; 4] {
    // `大理天龙` — imperial golden six-meridian starburst mandala (`枯荣六脉`)
    let mut c = ink_canvas(x, y, [0.98, 0.78, 0.30]);
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::TAU / 6.0;
        let ray = sd_seg(x, y, 0.0, 0.0, a.cos() * 0.72, a.sin() * 0.72);
        c = blend(c, [0.98, 0.82, 0.32], 1.0 - sstep(0.018, 0.048, ray));
        c = blend(c, [1.0, 0.96, 0.80], 1.0 - sstep(0.008, 0.020, ray));
    }
    let lotus = 1.0 - sstep(0.24, 0.29, x.hypot(y));
    c = blend(c, [0.96, 0.64, 0.20], lotus);
    c = blend(c, [1.0, 0.94, 0.68], 1.0 - sstep(0.11, 0.15, x.hypot(y)));
    c
}

fn paint_menpai_wudang(x: f32, y: f32) -> [f32; 4] {
    // `武当派` — Taiji Yin-Yang disc crowned by cerulean cloud wings & twin summit stars (`紫霄太极`)
    let mut c = ink_canvas(x, y, [0.44, 0.84, 1.0]);
    let r = x.hypot(y + 0.04);
    let disc = 1.0 - sstep(0.44, 0.48, r);
    let yy = y + 0.04;
    let yang = if yy > 0.0 {
        x > -(0.22_f32.powi(2) - (yy - 0.22).powi(2)).max(0.0).sqrt()
    } else {
        x > (0.22_f32.powi(2) - (yy + 0.22).powi(2)).max(0.0).sqrt()
    };
    c = blend(
        c,
        if yang {
            [0.94, 0.96, 1.0]
        } else {
            [0.10, 0.16, 0.26]
        },
        disc,
    );
    let ring = 1.0 - sstep(0.016, 0.040, (r - 0.48).abs());
    c = blend(c, [0.48, 0.88, 1.0], ring);
    for sx in [-0.46_f32, 0.0, 0.46] {
        let star = (-((x - sx).hypot(y - 0.60) * 14.0)).exp();
        c = blend(c, [1.0, 0.94, 0.68], star * 0.95);
    }
    c
}

fn paint_menpai_xiaoyao(x: f32, y: f32) -> [f32; 4] {
    // `逍遥派` — crimson-gold Bagua octagon ring framing twin flame-frost spirals (`凌波八阵`)
    let mut c = ink_canvas(x, y, [0.98, 0.46, 0.24]);
    let oct = (x.abs() * 0.92 + y.abs() * 0.38)
        .max(x.abs() * 0.38 + y.abs() * 0.92)
        .max(x.abs())
        .max(y.abs());
    let ring = 1.0 - sstep(0.022, 0.055, (oct - 0.62).abs());
    c = blend(c, [0.96, 0.76, 0.32], ring);
    let l_swirl = 1.0 - sstep(0.18, 0.24, (x + 0.20).hypot(y));
    let r_swirl = 1.0 - sstep(0.18, 0.24, (x - 0.20).hypot(y));
    c = blend(c, [0.98, 0.38, 0.16], l_swirl * 0.92);
    c = blend(c, [0.32, 0.86, 0.96], r_swirl * 0.92);
    c = blend(c, [1.0, 0.92, 0.56], 1.0 - sstep(0.07, 0.12, x.hypot(y)));
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn image_bytes<'a>(images: &'a Assets<Image>, handle: &Handle<Image>) -> &'a [u8] {
        images
            .get(handle)
            .and_then(|img| img.data.as_deref())
            .expect("baked icon image must hold RGBA bytes")
    }

    fn fnv1a_64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h
    }

    fn mean_abs_rgb_diff(a: &[u8], b: &[u8]) -> f32 {
        assert_eq!(a.len(), b.len());
        let mut sum = 0u64;
        let mut count = 0u64;
        for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
            sum += u64::from(pa[0].abs_diff(pb[0]))
                + u64::from(pa[1].abs_diff(pb[1]))
                + u64::from(pa[2].abs_diff(pb[2]));
            count += 3;
        }
        (sum as f32) / (count as f32 * 255.0)
    }

    #[test]
    fn vis22_wuxia_icon_atlas_has_unique_non_colliding_weapons_materials_and_menpai() {
        let mut images = Assets::<Image>::default();
        let atlas = WuxiaIconAtlas::build(&mut images);

        assert_eq!(atlas.weapons.len(), WeaponClass::ALL.len());
        assert_eq!(atlas.materials.len(), MaterialKind::ALL.len());
        assert_eq!(atlas.menpai.len(), MenpaiId::ALL.len());
        assert_eq!(atlas.total_unique_icons(), 70);

        // Verify typed accessors map every variant cleanly with distinct visual silhouettes
        let weapon_bufs: Vec<&[u8]> = WeaponClass::ALL
            .iter()
            .map(|&w| image_bytes(&images, atlas.weapon_icon(w)))
            .collect();
        for i in 0..weapon_bufs.len() {
            assert_eq!(weapon_bufs[i].len(), ICON_SZ * ICON_SZ * 4);
            for j in (i + 1)..weapon_bufs.len() {
                let diff = mean_abs_rgb_diff(weapon_bufs[i], weapon_bufs[j]);
                assert!(
                    diff > 0.015,
                    "weapon classes {:?} vs {:?} too visually similar (diff={diff:.4})",
                    WeaponClass::ALL[i],
                    WeaponClass::ALL[j]
                );
            }
        }

        let mat_bufs: Vec<&[u8]> = MaterialKind::ALL
            .iter()
            .map(|&m| image_bytes(&images, atlas.material_icon(m)))
            .collect();
        for i in 0..mat_bufs.len() {
            assert_eq!(mat_bufs[i].len(), ICON_SZ * ICON_SZ * 4);
            for j in (i + 1)..mat_bufs.len() {
                let diff = mean_abs_rgb_diff(mat_bufs[i], mat_bufs[j]);
                assert!(
                    diff > 0.012,
                    "materials {:?} vs {:?} too visually similar (diff={diff:.4})",
                    MaterialKind::ALL[i],
                    MaterialKind::ALL[j]
                );
            }
        }

        let menpai_bufs: Vec<&[u8]> = MenpaiId::ALL
            .iter()
            .map(|&mp| image_bytes(&images, atlas.menpai_icon(mp)))
            .collect();
        for i in 0..menpai_bufs.len() {
            for j in (i + 1)..menpai_bufs.len() {
                let diff = mean_abs_rgb_diff(menpai_bufs[i], menpai_bufs[j]);
                assert!(
                    diff > 0.018,
                    "menpai emblems {:?} vs {:?} too visually similar (diff={diff:.4})",
                    MenpaiId::ALL[i],
                    MenpaiId::ALL[j]
                );
            }
        }

        // Global non-collision check across ALL 70 icons in the atlas
        let mut hashes = HashSet::new();
        for h in atlas
            .equip
            .iter()
            .chain(atlas.gems.iter())
            .chain(atlas.skills.iter())
            .chain(atlas.misc.iter())
            .chain(atlas.gastro.iter())
            .chain(atlas.biopic.iter())
            .chain(atlas.weapons.iter())
            .chain(atlas.materials.iter())
            .chain(atlas.menpai.iter())
        {
            let digest = fnv1a_64(image_bytes(&images, h));
            assert!(
                hashes.insert(digest),
                "duplicate icon pixel buffer detected in WuxiaIconAtlas!"
            );
        }
        assert_eq!(hashes.len(), atlas.total_unique_icons());
    }
}
