//! Wave-19 (`W19-4`) Zero-Conflict Universal Anti-Rubber Character PBR & `skin.wesl` Plugin.
//!
//! Registered inside `SongClothPlugin::build` (`song_cloth.rs`) so it requires ZERO edits to
//! `main.rs`, `actors.rs`, `actors/*`, `chargen_v2.rs`, or `companion_render.rs` and collides
//! 0% with concurrent character-casting branches.
//!
//! Responsibilities:
//! 1. **Universal Character Surface Classification (`AntiRubberSurfaceClass`)**:
//!    Deterministic classification across Hero (`PlayerSkinnedRig`), ALL Companions
//!    (`CompanionActorVis`: LinWan / Su / Zhan / future Hu), ALL 27J named cast & bosses
//!    (`Hm08NpcRig`, `NpcRoot`, `BossSkinnedRig`, `Performer`, `LakeResident`), and ALL 132 72J
//!    citizens (`ResidentDnaComponent`, `LiveSong72JRigSpawned`) into:
//!    `Skin`, `Hair`, `Silk`, `Linen`, `Leather`, `MetalTrim`, and `EyeCornea`.
//! 2. **Physical Anti-Rubber Material Calibration (`calibrate_character_material`)**:
//!    - Eliminates double-roughness crush (`perceptual_roughness * ORM_G`) on `lapel`, `boots`,
//!      `court_robe`, 72J `SongSkinPBR`, and tinted garments.
//!    - Lifts untextured roughness into calibrated physical bands (`Linen 0.78..0.88`,
//!      `Silk 0.68..0.76`, `Leather 0.64..0.74`, `Hair 0.62..0.72`, `Skin 0.60..0.68`).
//!    - Zeroes accidental dielectric `metallic` (`0.0`) while preserving true `MetalTrim`
//!      (gold/bronze/iron clasps, armor, hairpins) and leaving `EyeCornea` untouched.
//!    - Clamps dielectric `reflectance` from plastic `0.42..0.68` into physical `0.18..0.34`.
//! 3. **Universal `shaders/skin.wesl` Extension Upgrade (`AntiRubberCharMat`)**:
//!    - Shares the exact `@uniform(100)` `Transport` layout of `actors::skin::Tissue` so Hero,
//!      Companions, 27J Cast, AND 132 72J Citizens all receive shader-resolution woven micro-normal,
//!      always-on photoreal Charlie sheen, Kajiya-Kay dual-lobe hair filaments, pebbled leather
//!      micro-grain, and micro-pore skin warmth — deduplicated in `AntiRubberCharMatCache` for
//!      O(1) post-spawn cost and ZERO hot-loop heap allocations.

use super::CharacterGarmentCloth;
use crate::{
    SimRes,
    actors::{
        BossSkinnedRig, HeroActivityProp, Hm08NpcRig, NpcCarriedFoodBox, NpcRoot, PlayerSkinnedRig,
        skin as actor_skin,
    },
    chargen_v2::{
        CharGenGarmentSlot, LiveSong72JRigSpawned, PreservedActorPropChild, ResidentDnaComponent,
        SeasonalAttireMode, blend_seasonal_garment_material, resolve_seasonal_attire_mode,
    },
    companion_render::{CompanionActorVis, CompanionComboAuraVis, CompanionProp},
    confectionery::performance::Performer,
    guoman_style::ActiveArtStyle,
    wave1_render::LakeResident,
};
use bevy::{
    mesh::skinning::SkinnedMesh,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use jianghu_core::{HeroUniformId, resident_dna::SongFabricWeave};
use jianghu_sim::{LiveActivityGoal, SimWorld};
use jianghu_world::WorldRegionId;
use std::collections::BTreeMap;

/// Shader layer indices matching `rust/assets/shaders/skin.wesl` `Transport.layer`.
pub const SKIN_SHADER_LAYER_SKIN: u32 = 0;
pub const SKIN_SHADER_LAYER_LINEN: u32 = 1;
pub const SKIN_SHADER_LAYER_SILK: u32 = 2;
pub const SKIN_SHADER_LAYER_HAIR: u32 = 3;
pub const SKIN_SHADER_LAYER_LEATHER: u32 = 5;

/// Deterministic character surface classification driving physical roughness/reflectance ranges
/// and `shaders/skin.wesl` micro-detail routing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AntiRubberSurfaceClass {
    /// Human skin (face, neck, hands, arms) — micro-pore normal + warm SSS, `r 0.60..0.68`, `F0 0.30..0.34`.
    Skin,
    /// Hair / topknot / beard — Kajiya-Kay dual-lobe filaments, `r 0.62..0.72`, `F0 0.26..0.30`.
    Hair,
    /// Silk / Feiyu brocade / lapels / mantles / noble gowns — fine twill + Charlie sheen, `r 0.68..0.76`, `F0 0.22..0.26`.
    Silk,
    /// Matte linen / ramie / hemp / tunics / trousers / sashes — coarse warp/weft + matte sheen, `r 0.78..0.88`, `F0 0.18..0.24`.
    Linen,
    /// Boots / shoes / belts / cowhide straps — pebbled leather grain, `r 0.64..0.74`, `F0 0.28..0.32`.
    Leather,
    /// Authentic metallic gold/bronze/iron trims, hairpins, clasps, armor — metallic preserved untouched.
    MetalTrim,
    /// Wet eyes / corneas / irises — glossy catchlights preserved completely untouched.
    EyeCornea,
}

impl AntiRubberSurfaceClass {
    /// Target `(min_roughness, max_roughness)` for scalar-only (untextured ORM) materials.
    #[inline]
    pub const fn untextured_roughness_band(self) -> Option<(f32, f32)> {
        match self {
            Self::Linen => Some((0.78, 0.88)),
            Self::Silk => Some((0.68, 0.76)),
            Self::Leather => Some((0.64, 0.74)),
            Self::Hair => Some((0.62, 0.72)),
            Self::Skin => Some((0.60, 0.68)),
            Self::MetalTrim | Self::EyeCornea => None,
        }
    }

    /// Target `(min_mul, max_mul)` multiplier when `metallic_roughness_texture` is present so
    /// `perceptual_roughness * ORM_G` preserves textured grain WITHOUT double-crushing into rubber,
    /// while leaving canonical Houdini 22 `roughnessFactor = 1.0` ORM maps completely intact!
    #[inline]
    pub const fn textured_orm_multiplier_band(self) -> Option<(f32, f32)> {
        match self {
            Self::Linen | Self::Skin => Some((0.94, 1.0)),
            Self::Silk | Self::Leather | Self::Hair => Some((0.88, 1.0)),
            Self::MetalTrim | Self::EyeCornea => None,
        }
    }

    /// Target `(min_reflectance, max_reflectance)` physical dielectric reflectance band.
    #[inline]
    pub const fn dielectric_reflectance_band(self) -> Option<(f32, f32)> {
        match self {
            Self::Linen => Some((0.18, 0.24)),
            Self::Silk => Some((0.22, 0.26)),
            Self::Hair => Some((0.26, 0.30)),
            Self::Leather => Some((0.28, 0.32)),
            Self::Skin => Some((0.30, 0.34)),
            Self::MetalTrim | Self::EyeCornea => None,
        }
    }

    /// Corresponding `shaders/skin.wesl` `Transport.layer` for opaque dielectric character classes.
    #[inline]
    pub const fn skin_shader_layer(self) -> Option<u32> {
        match self {
            Self::Skin => Some(SKIN_SHADER_LAYER_SKIN),
            Self::Linen => Some(SKIN_SHADER_LAYER_LINEN),
            Self::Silk => Some(SKIN_SHADER_LAYER_SILK),
            Self::Hair => Some(SKIN_SHADER_LAYER_HAIR),
            Self::Leather => Some(SKIN_SHADER_LAYER_LEATHER),
            Self::MetalTrim | Self::EyeCornea => None,
        }
    }

    /// Default `Transport.profile` parameter vector matching `actors/skin.rs` conventions.
    #[inline]
    pub const fn shader_profile(self) -> Vec4 {
        match self {
            Self::Skin => Vec4::new(0.42, 0.22, 0.11, 3.20),
            Self::Hair => Vec4::new(0.58, 0.0, 0.0, 0.0),
            Self::Linen | Self::Silk | Self::Leather | Self::MetalTrim | Self::EyeCornea => {
                Vec4::ZERO
            }
        }
    }
}

/// Extended material binding `StandardMaterial` + `AntiRubberCharSurface` onto `shaders/skin.wesl`.
pub type AntiRubberCharMat = ExtendedMaterial<StandardMaterial, AntiRubberCharSurface>;

/// Uniform-compatible `MaterialExtension` mirroring `actors::skin::Tissue` (`@uniform(100)`),
/// bringing universal anti-rubber micro-weave, Charlie sheen, Kajiya-Kay hair filaments,
/// pebbled leather, and warm skin pores to every character mesh without modifying `actors/skin.rs`.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct AntiRubberCharSurface {
    #[uniform(100)]
    pub profile: Vec4,
    #[uniform(100)]
    pub wash: f32,
    #[uniform(100)]
    pub layer: u32,
}

impl MaterialExtension for AntiRubberCharSurface {
    fn fragment_shader() -> ShaderRef {
        "shaders/skin.wesl".into()
    }
}

/// One-shot marker stamping calibrated character meshes so idle frames perform O(0) work.
#[derive(Component, Clone, Copy, Debug)]
pub struct AntiRubberCharacterCalibrated {
    pub class: AntiRubberSurfaceClass,
}

/// Exact Hero outfit state key matching `actors::wardrobe::Outfit` (`uniform`, `season`, `region`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeroOutfitKey {
    uniform: HeroUniformId,
    season: SeasonalAttireMode,
    region: WorldRegionId,
}

impl Default for HeroOutfitKey {
    fn default() -> Self {
        Self {
            uniform: HeroUniformId::XingzheCloth,
            season: SeasonalAttireMode::Standard,
            region: WorldRegionId::QingheTown,
        }
    }
}

#[inline]
fn current_hero_outfit_key(sim: &SimWorld) -> HeroOutfitKey {
    let season = resolve_seasonal_attire_mode(
        sim.player_needs.has_winter_cloak,
        sim.player_needs.has_summer_gauze,
        sim.life_sim.weather,
        LiveActivityGoal::Commuting,
    );
    HeroOutfitKey {
        uniform: sim.hero_build.uniform,
        season,
        region: sim.active_region,
    }
}

/// Guard stored on `PlayerSkinnedRig` garments upgraded to `AntiRubberCharMat` so mid-session
/// Hero uniform, seasonal-attire, or region transitions cleanly hand back to `wardrobe::dress`.
#[derive(Component, Clone, Debug)]
struct AntiRubberHeroOutfitGuard {
    outfit: HeroOutfitKey,
    original: Handle<StandardMaterial>,
}

/// Tracks a 72J citizen garment's active `SeasonalAttireMode` so seasonal wardrobe re-tints
/// refresh `AntiRubberCharMat` cleanly without losing tactile micro-weave shading.
#[derive(Component, Clone, Copy, Debug)]
struct AntiRubberCitizenSeasonStamp {
    seasonal_attire: SeasonalAttireMode,
}

/// Deduplicated cache `(source_std_mat_id, class) -> Handle<AntiRubberCharMat>` ensuring 132
/// 72J citizens and repeated cast members share minimal GPU material bindings with zero churn.
#[derive(Resource, Default)]
pub struct AntiRubberCharMatCache {
    by_source:
        BTreeMap<(AssetId<StandardMaterial>, AntiRubberSurfaceClass), Handle<AntiRubberCharMat>>,
}

/// Tracks the last synced `ActiveArtStyle.guoman_blend` so `sync_anti_rubber_art_style_wash`
/// runs in O(1) when art style is unchanged.
#[derive(Resource, Default)]
struct AntiRubberWashState {
    last_wash: f32,
}

#[inline]
fn style_wash(style: Option<&ActiveArtStyle>) -> f32 {
    style
        .map(|s| s.guoman_blend)
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
        .clamp(0.0, 1.0)
}

/// Returns `true` if a node/mesh name belongs to a non-garment held prop, weapon, aura, or mount
/// that must stay untouched by character surface calibration.
pub fn is_excluded_character_prop_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let low = name.to_ascii_lowercase();
    const PROP_TOKENS: &[&str] = &[
        "umbrella",
        "lantern",
        "foodbox",
        "weapon",
        "sword",
        "blade",
        "spear",
        "halberd",
        "dagger",
        "bow",
        "arrow",
        "quiver",
        "fan",
        "teapot",
        "teacup",
        "tray",
        "zither",
        "guqin",
        "flute",
        "lute",
        "pipa",
        "scroll",
        "basket",
        "saddle",
        "bridle",
        "rein",
        "horse",
        "steed",
        "aura",
        "halo",
        "telegraph",
        "vfx",
        "shadow_blob",
    ];
    PROP_TOKENS.iter().any(|tok| low.contains(tok))
}

/// Pure, deterministic classifier mapping any character mesh/node name, optional 72J `SongFabricWeave`,
/// and `StandardMaterial` properties onto its exact physical `AntiRubberSurfaceClass`.
pub fn classify_character_surface(
    node_name: &str,
    parent_name: &str,
    weave_hint: Option<SongFabricWeave>,
    is_trim_slot: bool,
    mat: &StandardMaterial,
) -> AntiRubberSurfaceClass {
    let combined_owned = if parent_name.is_empty() {
        node_name.to_ascii_lowercase()
    } else if node_name.is_empty() {
        parent_name.to_ascii_lowercase()
    } else {
        format!(
            "{} {}",
            node_name.to_ascii_lowercase(),
            parent_name.to_ascii_lowercase()
        )
    };
    let s = combined_owned.as_str();

    // 1. Wet Eyes / Cornea — ALWAYS untouched glossy catchlights (exclude `BootEyelet`).
    let is_eye = (s.contains("cornea")
        || s.contains("iris")
        || s.contains("sclera")
        || s.contains("pupil")
        || s.contains("eye"))
        && !s.contains("eyelet")
        && !s.contains("eyebrow")
        && !s.contains("eyelash");
    if is_eye {
        return AntiRubberSurfaceClass::EyeCornea;
    }

    // 2. Hair / Topknot / Coiffure / Hairbuns / Facial hair (before metal check so `Topknot` / `MaidenBun` never misroute).
    const HAIR_TOKENS: &[&str] = &[
        "songhaircap",
        "maidenbackhair",
        "haircard",
        "groomhair",
        "templelock",
        "hairstrand",
        "topknot",
        "hair",
        "bun",
        "faji",
        "chignon",
        "coiffure",
        "braid",
        "ponytail",
        "bangs",
        "beard",
        "moustache",
        "mustache",
        "whisker",
        "eyebrow",
        "eyelash",
    ];
    if HAIR_TOKENS.iter().any(|t| s.contains(t))
        && !s.contains("bundle")
        && !s.contains("hairpin")
        && !s.contains("haircomb")
    {
        return AntiRubberSurfaceClass::Hair;
    }

    // 3. Authentic Metal Trims / Armor / Hairpins / Clasps (preserve genuine metallic luster!).
    const METAL_TOKENS: &[&str] = &[
        "hairpin",
        "haircomb",
        "coronet",
        "crown",
        "buckle",
        "clasp",
        "medallion",
        "badge",
        "stud",
        "rivet",
        "pauldron",
        "greave",
        "chainmail",
        "lamellar",
        "armor",
        "armour",
        "bronze",
        "brass",
        "iron",
        "steel",
        "silver",
        "copper",
        "metal",
        "gilt",
        "jade",
        "celadon",
    ];
    const DIELECTRIC_CLOTH_TOKENS: &[&str] = &[
        "brocade",
        "lapel",
        "outergarment",
        "innershirt",
        "innercollar",
        "robe",
        "tunic",
        "coat",
        "mantle",
        "cloak",
        "sash",
        "trouser",
        "xingteng",
        "apron",
        "silk",
        "linen",
        "hemp",
        "cotton",
        "cloth",
        "fabric",
    ];
    let has_dielectric_cloth_name = DIELECTRIC_CLOTH_TOKENS.iter().any(|t| s.contains(t));
    let has_dielectric_any_name = has_dielectric_cloth_name
        || s.contains("skin")
        || s.contains("bodymesh")
        || s.contains("leather")
        || s.contains("boot")
        || s.contains("shoe");
    let has_metal_name = METAL_TOKENS.iter().any(|t| s.contains(t))
        || (s.contains("gold") && !has_dielectric_any_name);
    // In glTF 2.0, `metallicFactor = 1.0` alongside an ORM texture (`metallic_roughness_texture`)
    // is the canonical pass-through multiplier for per-texel ORM.b masking (e.g., Houdini 22
    // silk/leather with gold-thread embroidery or belt studs), NOT a solid-metal indicator!
    if has_metal_name
        || (mat.metallic >= 0.45
            && mat.metallic_roughness_texture.is_none()
            && !has_dielectric_any_name)
        || (matches!(weave_hint, Some(SongFabricWeave::LamellarIron)) && mat.metallic >= 0.40)
    {
        return AntiRubberSurfaceClass::MetalTrim;
    }

    // 4. Organic Human Skin (`BodyMesh`, `Skin`, `Face`, `Head`, `Hands` — exclude headgear/armor).
    let is_headgear_or_prop = s.contains("headgear")
        || s.contains("headband")
        || s.contains("headscarf")
        || s.contains("handprop")
        || s.contains("armband")
        || s.contains("armguard");
    const SKIN_TOKENS: &[&str] = &[
        "bodymesh", "songskin", "skin", "face", "neck", "flesh", "cheek", "body", "head", "hand",
    ];
    if !is_headgear_or_prop
        && !has_dielectric_cloth_name
        && SKIN_TOKENS.iter().any(|t| s.contains(t))
    {
        return AntiRubberSurfaceClass::Skin;
    }

    // 5. Leather / Boots / Shoes / Straps / Belts (layer 5 pebbled cowhide).
    const LEATHER_TOKENS: &[&str] = &[
        "boot", "shoe", "footwear", "sandal", "slipper", "sole", "welt", "leather", "belt",
        "strap", "girdle", "glove", "gauntlet", "pouch", "satchel",
    ];
    if LEATHER_TOKENS.iter().any(|t| s.contains(t))
        || matches!(weave_hint, Some(SongFabricWeave::LacquerLeather))
    {
        return AntiRubberSurfaceClass::Leather;
    }

    // 6. Silk / Feiyu Brocade / Lapels / Mantles / Noble Gowns / Cuffs (layer 2 silk twill + sheen).
    const SILK_TOKENS: &[&str] = &[
        "feiyu",
        "brocade",
        "silk",
        "satin",
        "mantle",
        "daoistmantle",
        "bossmantle",
        "cloak",
        "cape",
        "lapel",
        "jiaoling",
        "cuff",
        "shawl",
        "ribbon",
        "veil",
        "court",
        "imperial",
        "gown",
        "skirt",
        "sleeve",
        "drape",
    ];
    let is_hero_outer = s.contains("song_hero_xingzhe_27j_outergarment");
    let is_inner_linen = s.contains("innershirt")
        || s.contains("innercollar")
        || s.contains("trouser")
        || s.contains("xingteng")
        || s.contains("apron")
        || s.contains("waistsash");
    if is_hero_outer
        || (!is_inner_linen && SILK_TOKENS.iter().any(|t| s.contains(t)))
        || matches!(
            weave_hint,
            Some(SongFabricWeave::SongJinBrocade | SongFabricWeave::RawSilkLing)
        )
        || (is_trim_slot && !is_inner_linen && s.contains("trim"))
    {
        return AntiRubberSurfaceClass::Silk;
    }

    // 7. Matte Woven Song Linen / Ramie / Hemp / Trousers / Tunics / Sashes (default character cloth).
    AntiRubberSurfaceClass::Linen
}

/// Returns `true` when a cloth/leather material carries an authored Copernicus ORM texture with
/// `metallic >= 0.50` so its ORM blue channel drives true metallic gold-thread embroidery / gilt
/// studs while non-embroidered cloth texels stay `0.0` dielectric. Accidental low metallic noise
/// (`< 0.50`, e.g., legacy `0.02..0.22`) is still cleanly zeroed!
#[inline]
pub fn preserves_orm_metallic(class: AntiRubberSurfaceClass, mat: &StandardMaterial) -> bool {
    mat.metallic_roughness_texture.is_some()
        && mat.metallic >= 0.50
        && matches!(
            class,
            AntiRubberSurfaceClass::Silk
                | AntiRubberSurfaceClass::Linen
                | AntiRubberSurfaceClass::Leather
        )
}

/// Returns `true` iff `mat` currently falls outside its calibrated anti-rubber physical band
/// (allows O(1) read-only short-circuiting with ZERO spurious `AssetEvent::Modified` churn!).
pub fn material_needs_calibration(class: AntiRubberSurfaceClass, mat: &StandardMaterial) -> bool {
    let Some((min_refl, max_refl)) = class.dielectric_reflectance_band() else {
        return false;
    };
    if !preserves_orm_metallic(class, mat) && mat.metallic > 1e-4 {
        return true;
    }
    if mat.reflectance < min_refl - 1e-4 || mat.reflectance > max_refl + 1e-4 {
        return true;
    }
    let band = if mat.metallic_roughness_texture.is_some() {
        class.textured_orm_multiplier_band()
    } else {
        class.untextured_roughness_band()
    };
    if let Some((min_r, max_r)) = band
        && (mat.perceptual_roughness < min_r - 1e-4 || mat.perceptual_roughness > max_r + 1e-4)
    {
        return true;
    }
    false
}

/// Applies deterministic physical anti-rubber calibration in-place onto `mat`:
/// - Fixes double-roughness crush when `metallic_roughness_texture` is present.
/// - Lifts rubber-band scalar roughness into physical Song textile/hair/leather/skin bands.
/// - Zeroes accidental dielectric `metallic` (`< 0.50`) while preserving ORM-masked gold-thread
///   embroidery (`ORM + metallic >= 0.50`), `MetalTrim`, celadon `Jade`, & `EyeCornea` untouched.
/// - Clamps dielectric `reflectance` into physical `0.18..0.34`.
///
/// Returns `true` iff any field was modified.
pub fn calibrate_character_material(
    class: AntiRubberSurfaceClass,
    mat: &mut StandardMaterial,
) -> bool {
    let Some((min_refl, max_refl)) = class.dielectric_reflectance_band() else {
        return false;
    };
    let mut changed = false;

    if !preserves_orm_metallic(class, mat) && mat.metallic != 0.0 {
        mat.metallic = 0.0;
        changed = true;
    }

    let target_refl = mat.reflectance.clamp(min_refl, max_refl);
    if (mat.reflectance - target_refl).abs() > 1e-5 {
        mat.reflectance = target_refl;
        changed = true;
    }

    let rough_band = if mat.metallic_roughness_texture.is_some() {
        class.textured_orm_multiplier_band()
    } else {
        class.untextured_roughness_band()
    };
    if let Some((min_r, max_r)) = rough_band {
        let target_rough = mat.perceptual_roughness.clamp(min_r, max_r);
        if (mat.perceptual_roughness - target_rough).abs() > 1e-5 {
            mat.perceptual_roughness = target_rough;
            changed = true;
        }
    }

    changed
}

/// Builds a calibrated `AntiRubberCharMat` wrapping `base` onto `shaders/skin.wesl` for `class`.
pub fn build_anti_rubber_char_material(
    class: AntiRubberSurfaceClass,
    mut base: StandardMaterial,
    wash: f32,
    has_uv1_gauge: bool,
) -> AntiRubberCharMat {
    let _ = calibrate_character_material(class, &mut base);
    let layer = class.skin_shader_layer().unwrap_or(SKIN_SHADER_LAYER_LINEN);
    if class == AntiRubberSurfaceClass::Hair {
        base.anisotropy_strength = base.anisotropy_strength.max(0.64);
        if matches!(base.alpha_mode, AlphaMode::Mask(_)) {
            base.double_sided = true;
            base.cull_mode = None;
        }
    } else if class == AntiRubberSurfaceClass::Skin && has_uv1_gauge {
        base.diffuse_transmission = base.diffuse_transmission.max(0.10);
        base.thickness = base.thickness.max(0.028);
    } else if class == AntiRubberSurfaceClass::Skin {
        // Without measured UV1 thickness, keep `diffuse_transmission = 0.0` so rear sky never
        // bleeds through unmeasured cheeks; `skin.wesl` supplies warm terminator scatter instead!
        base.diffuse_transmission = 0.0;
    }
    AntiRubberCharMat {
        base,
        extension: AntiRubberCharSurface {
            profile: class.shader_profile(),
            wash: wash.clamp(0.0, 1.0),
            layer,
        },
    }
}

/// Plugin registering `AntiRubberCharMat` (`shaders/skin.wesl`) and zero-churn universal
/// character calibration systems. Wired cleanly inside `SongClothPlugin::build`.
///
/// Schedule order (prevents `SpawnScene -> PostUpdate` starvation of `Update::actors::skin::attach`):
/// - `Update` (after `actor_skin::attach` & `chargen_v2::sync_chargen_v2_residents`):
///   `attach_and_calibrate_character_pbr` -> `restore_hero_outfit_on_uniform_change`
/// - `PostUpdate` (after `actor_skin::refresh`, before `VisibilityPropagate`):
///   `calibrate_fitted_skin_materials` -> `sync_anti_rubber_citizen_seasons` -> `sync_anti_rubber_art_style_wash`
pub struct AntiRubberPbrPlugin;

impl Plugin for AntiRubberPbrPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<AntiRubberCharMat>::default())
            .init_resource::<AntiRubberCharMatCache>()
            .init_resource::<AntiRubberWashState>()
            .add_systems(
                Update,
                (
                    attach_and_calibrate_character_pbr,
                    restore_hero_outfit_on_uniform_change,
                )
                    .chain()
                    .after(actor_skin::attach)
                    .after(crate::chargen_v2::sync_chargen_v2_residents),
            )
            .add_systems(
                PostUpdate,
                (
                    calibrate_fitted_skin_materials,
                    sync_anti_rubber_citizen_seasons,
                    sync_anti_rubber_art_style_wash,
                )
                    .chain()
                    .after(actor_skin::refresh)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
    }
}

/// If the player's outfit key `(uniform, season, region)` transitions mid-session, restores Hero
/// boots/trousers/cuffs to their original `MeshMaterial3d<StandardMaterial>` right before
/// `PostUpdate::wardrobe::dress` swaps the new outfit material; the next `Update` tick cleanly
/// re-upgrades them via `attach_and_calibrate_character_pbr`.
fn restore_hero_outfit_on_uniform_change(
    mut commands: Commands,
    sim_res: Option<Res<SimRes>>,
    guards: Query<(Entity, &AntiRubberHeroOutfitGuard)>,
) {
    let Some(sim) = sim_res else {
        return;
    };
    let current_outfit = current_hero_outfit_key(&sim.0);
    for (ent, guard) in &guards {
        if guard.outfit != current_outfit {
            commands
                .entity(ent)
                .remove::<MeshMaterial3d<AntiRubberCharMat>>()
                .remove::<AntiRubberCharacterCalibrated>()
                .remove::<AntiRubberHeroOutfitGuard>()
                .insert(MeshMaterial3d(guard.original.clone()));
        }
    }
}

/// Calibrates Hero / Boatman / Performer surfaces that already own `MeshMaterial3d<actors::skin::Skin>`
/// (such as `SongHairCap`, `Topknot`, `feiyu.lapel`, `court_robe`, `BodyMesh`) in-place inside
/// `Assets<actors::skin::Skin>.base` using a read-only pre-check so idle frames trigger ZERO
/// `AssetEvent::Modified` / GPU re-upload churn.
#[allow(clippy::type_complexity)]
fn calibrate_fitted_skin_materials(
    active: Query<
        (
            &MeshMaterial3d<actor_skin::Skin>,
            &actor_skin::Source,
            Option<&Name>,
            Option<&ChildOf>,
        ),
        With<SkinnedMesh>,
    >,
    names: Query<&Name>,
    skins: Option<ResMut<Assets<actor_skin::Skin>>>,
) {
    let Some(mut skins) = skins else {
        return;
    };
    for (handle, source, self_name, parent) in &active {
        let node_str = self_name.map(Name::as_str).unwrap_or("");
        let parent_str = parent
            .and_then(|p| names.get(p.parent()).ok())
            .map(Name::as_str)
            .unwrap_or("");
        let Some(existing) = skins.get(handle.id()) else {
            continue;
        };
        let class = if source.is_skin() {
            AntiRubberSurfaceClass::Skin
        } else {
            classify_character_surface(node_str, parent_str, None, false, &existing.base)
        };
        if !material_needs_calibration(class, &existing.base) {
            continue;
        }
        if let Some(mut skin_mat) = skins.get_mut(handle.id()) {
            let _ = calibrate_character_material(class, &mut skin_mat.base);
        }
    }
}

#[derive(Clone, Copy)]
struct CharacterAncestorInfo {
    is_character: bool,
    is_hero: bool,
    waiting_for_chargen: bool,
    excluded_prop: bool,
    weave_hint: Option<SongFabricWeave>,
    seasonal_attire: Option<SeasonalAttireMode>,
}

type CharacterCandidates<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MeshMaterial3d<StandardMaterial>,
        Option<&'static Mesh3d>,
        Option<&'static Name>,
        Option<&'static ChildOf>,
        Option<&'static CharGenGarmentSlot>,
        Has<CharacterGarmentCloth>,
    ),
    (
        Without<AntiRubberCharacterCalibrated>,
        Without<actor_skin::Source>,
        Without<PreservedActorPropChild>,
        Without<HeroActivityProp>,
        Without<NpcCarriedFoodBox>,
        Without<CompanionProp>,
        Without<CompanionComboAuraVis>,
    ),
>;

type CharacterAncestorFlags<'w, 's> = Query<
    'w,
    's,
    (
        Has<PlayerSkinnedRig>,
        Has<Hm08NpcRig>,
        Has<NpcRoot>,
        Has<BossSkinnedRig>,
        Has<LiveSong72JRigSpawned>,
        Has<CompanionActorVis>,
        Has<Performer>,
        Has<LakeResident>,
        Option<&'static ResidentDnaComponent>,
        Has<PreservedActorPropChild>,
        Has<HeroActivityProp>,
        Has<NpcCarriedFoodBox>,
        Has<CompanionProp>,
        Has<CompanionComboAuraVis>,
    ),
>;

/// One-shot O(1) post-spawn character surface calibrator & `AntiRubberCharMat` (`shaders/skin.wesl`)
/// attacher covering Hero non-`Skin` pieces (boots, trousers, cuffs), ALL Companions (LinWan/Su/Zhan/Hu),
/// ALL 27J named cast & bosses, AND all 132 72J citizens!
#[allow(clippy::too_many_arguments)]
fn attach_and_calibrate_character_pbr(
    mut commands: Commands,
    candidates: CharacterCandidates,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    ancestors: CharacterAncestorFlags,
    meshes: Option<Res<Assets<Mesh>>>,
    std_mats: Option<ResMut<Assets<StandardMaterial>>>,
    char_mats: Option<ResMut<Assets<AntiRubberCharMat>>>,
    mut cache: ResMut<AntiRubberCharMatCache>,
    style: Option<Res<ActiveArtStyle>>,
    sim_res: Option<Res<SimRes>>,
) {
    let (Some(mut std_mats), Some(mut char_mats)) = (std_mats, char_mats) else {
        return;
    };
    let wash = style_wash(style.as_deref());
    let hero_outfit = sim_res
        .as_deref()
        .map(|s| current_hero_outfit_key(&s.0))
        .unwrap_or_default();

    for (ent, mat_h, mesh_h, self_name, parent, garment_slot, is_flowing_cloth) in &candidates {
        let mut info = CharacterAncestorInfo {
            is_character: false,
            is_hero: false,
            waiting_for_chargen: false,
            excluded_prop: false,
            weave_hint: None,
            seasonal_attire: None,
        };
        for anc in parents.iter_ancestors(ent) {
            if let Ok((
                is_hero,
                is_hm08,
                is_npc,
                is_boss,
                is_72j,
                is_comp,
                is_perf,
                is_lake,
                maybe_dna,
                is_prop,
                is_act_prop,
                is_food,
                is_companion_prop,
                is_aura,
            )) = ancestors.get(anc)
            {
                if is_prop || is_act_prop || is_food || is_companion_prop || is_aura {
                    info.excluded_prop = true;
                    break;
                }
                if is_hero {
                    info.is_hero = true;
                    info.is_character = true;
                }
                if is_hm08 || is_npc || is_boss || is_72j || is_comp || is_perf || is_lake {
                    info.is_character = true;
                }
                if let Some(dna) = maybe_dna {
                    info.is_character = true;
                    if !dna.applied_visuals {
                        info.waiting_for_chargen = true;
                    }
                    info.weave_hint = Some(dna.wardrobe.fabric_weave);
                    info.seasonal_attire = Some(dna.seasonal_attire);
                }
            }
        }

        if info.excluded_prop || !info.is_character {
            // Non-character world geometry/props/mounts: stamp ignored? No — wait only for actors!
            // Skip silently without inserting components on thousands of world meshes.
            continue;
        }
        if info.waiting_for_chargen {
            // Let `chargen_v2::sync_chargen_v2_residents` finish its unique citizen dye pass first!
            continue;
        }

        let node_str = self_name.map(Name::as_str).unwrap_or("");
        let parent_str = parent
            .and_then(|p| names.get(p.parent()).ok())
            .map(Name::as_str)
            .unwrap_or("");
        if is_excluded_character_prop_name(node_str) || is_excluded_character_prop_name(parent_str)
        {
            commands.entity(ent).insert(AntiRubberCharacterCalibrated {
                class: AntiRubberSurfaceClass::MetalTrim,
            });
            continue;
        }

        let Some(base_snapshot) = std_mats.get(mat_h.id()).cloned() else {
            continue;
        };

        let is_trim = garment_slot.is_some_and(|s| s.is_trim);
        let class = classify_character_surface(
            node_str,
            parent_str,
            info.weave_hint,
            is_trim,
            &base_snapshot,
        );

        // Preserve wet Eyes/Cornea and genuine MetalTrim completely untouched!
        if matches!(
            class,
            AntiRubberSurfaceClass::EyeCornea | AntiRubberSurfaceClass::MetalTrim
        ) {
            commands
                .entity(ent)
                .insert(AntiRubberCharacterCalibrated { class });
            continue;
        }

        // Flowing dynamic cloth (`CharacterGarmentCloth`) must keep `MeshMaterial3d<StandardMaterial>`
        // because `actors::wardrobe::dress` queries `With<MeshMaterial3d<StandardMaterial>>` on it;
        // blended transparent materials (eyelashes, alpha veils) also stay `StandardMaterial`,
        // while Houdini 22 Groom `AlphaMode::Mask` hair cards upgrade cleanly into `AntiRubberCharMat`!
        let allow_masked_hair = class == AntiRubberSurfaceClass::Hair
            && matches!(base_snapshot.alpha_mode, AlphaMode::Mask(_));
        if is_flowing_cloth || (base_snapshot.alpha_mode != AlphaMode::Opaque && !allow_masked_hair)
        {
            if material_needs_calibration(class, &base_snapshot)
                && let Some(mut mat_mut) = std_mats.get_mut(mat_h.id())
            {
                let _ = calibrate_character_material(class, &mut mat_mut);
            }
            commands
                .entity(ent)
                .insert(AntiRubberCharacterCalibrated { class });
            continue;
        }

        let has_uv1_gauge = mesh_h
            .and_then(|m| meshes.as_deref().and_then(|a| a.get(m.id())))
            .is_some_and(|m| m.contains_attribute(Mesh::ATTRIBUTE_UV_1));

        let cache_key = (mat_h.id(), class);
        let ext_handle = if let Some(existing) = cache.by_source.get(&cache_key) {
            existing.clone()
        } else {
            let built = build_anti_rubber_char_material(class, base_snapshot, wash, has_uv1_gauge);
            let h = char_mats.add(built);
            cache.by_source.insert(cache_key, h.clone());
            h
        };

        let mut ecmd = commands.entity(ent);
        ecmd.remove::<MeshMaterial3d<StandardMaterial>>().insert((
            MeshMaterial3d(ext_handle),
            AntiRubberCharacterCalibrated { class },
        ));
        if info.is_hero {
            ecmd.insert(AntiRubberHeroOutfitGuard {
                outfit: hero_outfit,
                original: mat_h.0.clone(),
            });
        }
        if let Some(attire) = info.seasonal_attire
            && garment_slot.is_some()
        {
            ecmd.insert(AntiRubberCitizenSeasonStamp {
                seasonal_attire: attire,
            });
        }
    }
}

/// Keeps upgraded 72J citizen garments in sync when a resident's `SeasonalAttireMode` transitions
/// (e.g. ClearMild -> WinterCloak or SummerHeat -> SummerGauze) with ZERO per-frame work when unchanged.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_anti_rubber_citizen_seasons(
    changed_residents: Query<(Entity, &ResidentDnaComponent), Changed<ResidentDnaComponent>>,
    children_q: Query<&Children>,
    mut garments: Query<(
        &mut MeshMaterial3d<AntiRubberCharMat>,
        &mut AntiRubberCitizenSeasonStamp,
        &CharGenGarmentSlot,
        &AntiRubberCharacterCalibrated,
    )>,
    std_mats: Option<Res<Assets<StandardMaterial>>>,
    char_mats: Option<ResMut<Assets<AntiRubberCharMat>>>,
    style: Option<Res<ActiveArtStyle>>,
) {
    let (Some(std_mats), Some(mut char_mats)) = (std_mats, char_mats) else {
        return;
    };
    let wash = style_wash(style.as_deref());
    for (root, comp) in &changed_residents {
        if !comp.applied_visuals {
            continue;
        }
        for desc in children_q.iter_descendants(root) {
            let Ok((mut mat_h, mut stamp, slot, cal)) = garments.get_mut(desc) else {
                continue;
            };
            if stamp.seasonal_attire == comp.seasonal_attire {
                continue;
            }
            let Some(orig_base) = std_mats.get(&slot.base_mat) else {
                continue;
            };
            let styled = blend_seasonal_garment_material(
                orig_base,
                &comp.dna,
                &comp.wardrobe,
                comp.seasonal_attire,
                slot.is_trim,
            );
            let rebuilt = build_anti_rubber_char_material(cal.class, styled, wash, false);
            mat_h.0 = char_mats.add(rebuilt);
            stamp.seasonal_attire = comp.seasonal_attire;
        }
    }
}

/// Propagates `ActiveArtStyle::guoman_blend` changes (`song_photoreal` <-> `guoman_huijuan`) to
/// ALL live `AntiRubberCharMat` handles (both cached & seasonally-rebuilt citizen materials),
/// doing O(0) work on idle frames.
fn sync_anti_rubber_art_style_wash(
    style: Option<Res<ActiveArtStyle>>,
    mut wash_state: ResMut<AntiRubberWashState>,
    char_mats: Option<ResMut<Assets<AntiRubberCharMat>>>,
) {
    let wash = style_wash(style.as_deref());
    if (wash - wash_state.last_wash).abs() <= 1e-4 {
        return;
    }
    let Some(mut char_mats) = char_mats else {
        return;
    };
    wash_state.last_wash = wash;
    for (_, mat) in char_mats.iter_mut() {
        mat.extension.wash = wash;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::user_options::ArtStyleOption;

    fn sample_mat(rough: f32, metal: f32, refl: f32, textured_orm: bool) -> StandardMaterial {
        StandardMaterial {
            base_color: Color::srgb(0.42, 0.35, 0.30),
            perceptual_roughness: rough,
            metallic: metal,
            reflectance: refl,
            metallic_roughness_texture: textured_orm.then(Handle::default),
            ..default()
        }
    }

    #[test]
    fn w19_classifier_covers_all_seven_character_surface_classes() {
        let dielectric = sample_mat(0.50, 0.0, 0.50, false);
        let metallic_gold = sample_mat(0.30, 0.85, 0.50, false);

        assert_eq!(
            classify_character_surface(
                "",
                "song_hero_xingzhe_27j_BodyMesh",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Skin
        );
        assert_eq!(
            classify_character_surface(
                "",
                "song_hero_xingzhe_27j_SongHairCap",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Hair
        );
        assert_eq!(
            classify_character_surface("MaidenBackHair", "linwan_27j", None, false, &dielectric),
            AntiRubberSurfaceClass::Hair
        );
        assert_eq!(
            classify_character_surface("MaidenBun", "song_citizen_72j", None, false, &dielectric),
            AntiRubberSurfaceClass::Hair
        );
        assert_eq!(
            classify_character_surface(
                "PearlCourtBun",
                "song_citizen_72j",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Hair
        );
        assert_eq!(
            classify_character_surface("ClothBundle", "song_citizen_72j", None, false, &dielectric),
            AntiRubberSurfaceClass::Linen
        );
        assert_eq!(
            classify_character_surface(
                "",
                "song_hero_xingzhe_27j_OuterGarment",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Silk
        );
        assert_eq!(
            classify_character_surface(
                "",
                "song_hero_xingzhe_27j_SongJiaolingLapel",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Silk
        );
        assert_eq!(
            classify_character_surface(
                "",
                "song_citizen_72j_OuterGarment",
                Some(SongFabricWeave::HempHomespun),
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Linen
        );
        assert_eq!(
            classify_character_surface(
                "",
                "song_hero_xingzhe_27j_Trousers",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Linen
        );
        assert_eq!(
            classify_character_surface(
                "",
                "song_hero_xingzhe_27j_BootUpper_L",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Leather
        );
        assert_eq!(
            classify_character_surface("GoldHairpin", "Head", None, false, &metallic_gold),
            AntiRubberSurfaceClass::MetalTrim
        );
        assert_eq!(
            classify_character_surface("BeltBuckle", "Waist", None, false, &metallic_gold),
            AntiRubberSurfaceClass::MetalTrim
        );
        assert_eq!(
            classify_character_surface(
                "Cornea_L",
                "song_hero_xingzhe_27j_Eyes",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::EyeCornea
        );
        // BootEyelet must NOT misclassify as EyeCornea!
        assert_eq!(
            classify_character_surface("BootEyelet_L", "Boots", None, false, &dielectric),
            AntiRubberSurfaceClass::Leather
        );
    }

    #[test]
    fn w19_hairbun_nodes_classify_as_hair_while_cloth_bundle_stays_linen() {
        let dielectric = sample_mat(0.46, 0.0, 0.44, false);
        assert_eq!(
            classify_character_surface("MaidenBun", "song_citizen_72j", None, false, &dielectric),
            AntiRubberSurfaceClass::Hair
        );
        assert_eq!(
            classify_character_surface(
                "PearlCourtBun",
                "song_citizen_72j",
                None,
                false,
                &dielectric
            ),
            AntiRubberSurfaceClass::Hair
        );
        assert_eq!(
            classify_character_surface("ClothBundle", "song_citizen_72j", None, false, &dielectric),
            AntiRubberSurfaceClass::Linen
        );
    }

    #[test]
    fn w19_calibrator_fixes_double_roughness_and_preserves_metal_and_eyes() {
        // 1. Hero `feiyu.lapel` double-roughness + accidental dielectric metallic + glossy reflectance
        let mut lapel = sample_mat(0.38, 0.22, 0.48, true);
        assert!(calibrate_character_material(
            AntiRubberSurfaceClass::Silk,
            &mut lapel
        ));
        assert_eq!(lapel.metallic, 0.0);
        assert!((0.88..=0.96).contains(&lapel.perceptual_roughness));
        assert!((0.22..=0.26).contains(&lapel.reflectance));
        assert!(!material_needs_calibration(
            AntiRubberSurfaceClass::Silk,
            &lapel
        ));

        // 2. Hero `feiyu.boots` double-roughness leather galosh rescue
        let mut boots = sample_mat(0.48, 0.02, 0.38, true);
        assert!(calibrate_character_material(
            AntiRubberSurfaceClass::Leather,
            &mut boots
        ));
        assert_eq!(boots.metallic, 0.0);
        assert!((0.88..=0.96).contains(&boots.perceptual_roughness));
        assert!((0.28..=0.32).contains(&boots.reflectance));

        // 3. Hero `court_robe` untextured roughness lift (`0.52 -> 0.68..0.76`)
        let mut robe = sample_mat(0.52, 0.0, 0.42, false);
        assert!(calibrate_character_material(
            AntiRubberSurfaceClass::Silk,
            &mut robe
        ));
        assert!((0.68..=0.76).contains(&robe.perceptual_roughness));
        assert!((0.22..=0.26).contains(&robe.reflectance));

        // 4. 72J citizen Hair swim-cap rescue (`0.48 / 0.44 -> 0.62..0.72 / 0.26..0.30`)
        let mut hair = sample_mat(0.48, 0.0, 0.44, false);
        assert!(calibrate_character_material(
            AntiRubberSurfaceClass::Hair,
            &mut hair
        ));
        assert!((0.62..=0.72).contains(&hair.perceptual_roughness));
        assert!((0.26..=0.30).contains(&hair.reflectance));

        // 5. 72J citizen Skin vinyl rescue (`0.54` with ORM -> `>= 0.94` multiplier, `refl 0.30..0.34`)
        let mut skin_orm = sample_mat(0.54, 0.0, 0.42, true);
        assert!(calibrate_character_material(
            AntiRubberSurfaceClass::Skin,
            &mut skin_orm
        ));
        assert!((0.94..=1.0).contains(&skin_orm.perceptual_roughness));
        assert!((0.30..=0.34).contains(&skin_orm.reflectance));

        // 6. Linen/Sash rescue (`0.57 / 0.64 -> 0.78..0.88 / 0.18..0.24`)
        let mut sash = sample_mat(0.57, 0.08, 0.64, false);
        assert!(calibrate_character_material(
            AntiRubberSurfaceClass::Linen,
            &mut sash
        ));
        assert_eq!(sash.metallic, 0.0);
        assert!((0.78..=0.88).contains(&sash.perceptual_roughness));
        assert!((0.18..=0.24).contains(&sash.reflectance));

        // 7. Gold/Metal trim MUST preserve metallic & roughness untouched!
        let mut gold = sample_mat(0.28, 0.88, 0.50, false);
        assert!(!calibrate_character_material(
            AntiRubberSurfaceClass::MetalTrim,
            &mut gold
        ));
        assert_eq!(gold.metallic, 0.88);
        assert_eq!(gold.perceptual_roughness, 0.28);

        // 8. Eyes/Cornea MUST preserve glossy specular untouched!
        let mut eye = sample_mat(0.09, 0.0, 0.72, false);
        assert!(!calibrate_character_material(
            AntiRubberSurfaceClass::EyeCornea,
            &mut eye
        ));
        assert_eq!(eye.perceptual_roughness, 0.09);
        assert_eq!(eye.reflectance, 0.72);
    }

    #[test]
    fn w19_ecs_post_spawn_upgrades_hero_boots_companions_and_72j_citizens_with_zero_churn() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<AntiRubberCharMat>>()
            .init_resource::<Assets<actor_skin::Skin>>()
            .init_resource::<AntiRubberCharMatCache>()
            .init_resource::<AntiRubberWashState>()
            .insert_resource(ActiveArtStyle::new(ArtStyleOption::SongPhotoreal))
            .add_systems(
                Update,
                (
                    calibrate_fitted_skin_materials,
                    attach_and_calibrate_character_pbr,
                    sync_anti_rubber_art_style_wash,
                )
                    .chain(),
            );

        let boot_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.48, 0.02, 0.38, true));
        let hair_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.46, 0.0, 0.44, false));
        let eye_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.10, 0.0, 0.70, false));
        let gold_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.28, 0.88, 0.50, false));

        // Spawn Hero rig with Boot, Hair, Eye, and Gold Hairpin primitives
        let comp_root = app
            .world_mut()
            .spawn((Name::new("Hero_Xingzhe"), PlayerSkinnedRig))
            .id();
        let boot_node = app
            .world_mut()
            .spawn((
                Name::new("song_hero_xingzhe_27j_BootUpper_L"),
                ChildOf(comp_root),
            ))
            .id();
        let boot_prim = app
            .world_mut()
            .spawn((MeshMaterial3d(boot_std.clone()), ChildOf(boot_node)))
            .id();
        let hair_node = app
            .world_mut()
            .spawn((Name::new("linwan_27j_MaidenBackHair"), ChildOf(comp_root)))
            .id();
        let hair_prim = app
            .world_mut()
            .spawn((MeshMaterial3d(hair_std.clone()), ChildOf(hair_node)))
            .id();
        let eye_node = app
            .world_mut()
            .spawn((Name::new("linwan_27j_Eyes"), ChildOf(comp_root)))
            .id();
        let eye_prim = app
            .world_mut()
            .spawn((MeshMaterial3d(eye_std.clone()), ChildOf(eye_node)))
            .id();
        let pin_node = app
            .world_mut()
            .spawn((Name::new("GoldHairpin"), ChildOf(comp_root)))
            .id();
        let pin_prim = app
            .world_mut()
            .spawn((MeshMaterial3d(gold_std.clone()), ChildOf(pin_node)))
            .id();

        // A held prop can have a material on the socket or on a glTF
        // descendant. Even a boot-like name must keep the prop material.
        let fittings = [
            CompanionProp::Umbrella(0),
            CompanionProp::FrostJian,
            CompanionProp::Guqin(comp_root),
            CompanionProp::Chain(comp_root),
        ]
        .map(|prop| {
            let root = app
                .world_mut()
                .spawn((
                    prop,
                    ChildOf(comp_root),
                    Name::new("BootUpper_R"),
                    MeshMaterial3d(boot_std.clone()),
                ))
                .id();
            let child = app
                .world_mut()
                .spawn((
                    ChildOf(root),
                    Name::new("BootUpper_L"),
                    MeshMaterial3d(boot_std.clone()),
                ))
                .id();
            [root, child]
        });

        // Spawn second actor (`NpcRoot`) sharing `hair_std` to verify cache deduplication!
        let npc_root = app
            .world_mut()
            .spawn((
                Name::new("Guard_27j"),
                NpcRoot {
                    idx: 0,
                    is_wildling: false,
                    base_scale: 1.0,
                },
            ))
            .id();
        let npc_hair_node = app
            .world_mut()
            .spawn((Name::new("guard_27j_SongHairCap"), ChildOf(npc_root)))
            .id();
        let npc_hair_prim = app
            .world_mut()
            .spawn((MeshMaterial3d(hair_std.clone()), ChildOf(npc_hair_node)))
            .id();

        // Spawn a 72J citizen whose `applied_visuals` is initially false, verifying we wait for chargen_v2!
        let citizen_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.45, 0.0, 0.52, false));
        let citizen_dna = jianghu_core::ResidentDNA::generate_regional_cohort_132(42)[0];
        let citizen_root = app
            .world_mut()
            .spawn((
                Name::new("Citizen_72j"),
                ResidentDnaComponent::from_dna(citizen_dna, Vec3::ONE),
                LiveSong72JRigSpawned,
            ))
            .id();
        let citizen_robe_node = app
            .world_mut()
            .spawn((
                Name::new("song_citizen_72j_OuterGarment"),
                ChildOf(citizen_root),
            ))
            .id();
        let citizen_robe_prim = app
            .world_mut()
            .spawn((
                MeshMaterial3d(citizen_std.clone()),
                ChildOf(citizen_robe_node),
            ))
            .id();

        app.update();

        for id in fittings.into_iter().flatten() {
            let fitting = app.world().entity(id);
            assert_eq!(
                fitting
                    .get::<MeshMaterial3d<StandardMaterial>>()
                    .unwrap()
                    .id(),
                boot_std.id()
            );
            assert!(!fitting.contains::<AntiRubberCharacterCalibrated>());
        }

        // 72J citizen must wait until `applied_visuals == true` before upgrading!
        assert!(
            app.world()
                .entity(citizen_robe_prim)
                .get::<MeshMaterial3d<StandardMaterial>>()
                .is_some(),
            "72J citizen garment must wait for chargen_v2 applied_visuals before upgrading"
        );
        app.world_mut()
            .entity_mut(citizen_root)
            .get_mut::<ResidentDnaComponent>()
            .unwrap()
            .applied_visuals = true;
        app.update();
        assert!(
            app.world()
                .entity(citizen_robe_prim)
                .get::<MeshMaterial3d<AntiRubberCharMat>>()
                .is_some(),
            "72J citizen garment must upgrade to AntiRubberCharMat once applied_visuals is true"
        );

        // Boots upgraded to `AntiRubberCharMat` (layer 5 Leather) with double-roughness fixed!
        let boot_ext = app
            .world()
            .entity(boot_prim)
            .get::<MeshMaterial3d<AntiRubberCharMat>>()
            .expect("hero boots must upgrade to AntiRubberCharMat");
        assert!(
            app.world()
                .entity(boot_prim)
                .get::<MeshMaterial3d<StandardMaterial>>()
                .is_none()
        );
        let boot_mat = app
            .world()
            .resource::<Assets<AntiRubberCharMat>>()
            .get(boot_ext.id())
            .unwrap();
        assert_eq!(boot_mat.extension.layer, SKIN_SHADER_LAYER_LEATHER);
        assert_eq!(boot_mat.base.metallic, 0.0);
        assert!((0.88..=0.96).contains(&boot_mat.base.perceptual_roughness));
        assert!((0.28..=0.32).contains(&boot_mat.base.reflectance));

        // Hair upgraded to `AntiRubberCharMat` (layer 3 Hair) AND deduplicated across actors!
        let hair_ext_a_id = app
            .world()
            .entity(hair_prim)
            .get::<MeshMaterial3d<AntiRubberCharMat>>()
            .expect("hero/companion hair must upgrade to AntiRubberCharMat")
            .id();
        let hair_ext_b_id = app
            .world()
            .entity(npc_hair_prim)
            .get::<MeshMaterial3d<AntiRubberCharMat>>()
            .expect("npc hair must upgrade to AntiRubberCharMat")
            .id();
        assert_eq!(
            hair_ext_a_id, hair_ext_b_id,
            "shared source StandardMaterial + class must share one cached AntiRubberCharMat handle"
        );
        let hair_mat = app
            .world()
            .resource::<Assets<AntiRubberCharMat>>()
            .get(hair_ext_a_id)
            .unwrap();
        assert_eq!(hair_mat.extension.layer, SKIN_SHADER_LAYER_HAIR);
        assert!((0.62..=0.72).contains(&hair_mat.base.perceptual_roughness));
        assert!((0.26..=0.30).contains(&hair_mat.base.reflectance));

        // Eyes & GoldHairpin stay untouched StandardMaterial!
        assert!(
            app.world()
                .entity(eye_prim)
                .get::<MeshMaterial3d<StandardMaterial>>()
                .is_some()
        );
        assert!(
            app.world()
                .entity(pin_prim)
                .get::<MeshMaterial3d<StandardMaterial>>()
                .is_some()
        );
        let eye_after = app
            .world()
            .resource::<Assets<StandardMaterial>>()
            .get(&eye_std)
            .unwrap();
        assert_eq!(eye_after.perceptual_roughness, 0.10);
        assert_eq!(eye_after.reflectance, 0.70);

        // Switching ActiveArtStyle propagates `wash` cleanly to cached materials!
        *app.world_mut().resource_mut::<ActiveArtStyle>() =
            ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan);
        app.update();
        let hair_mat_guoman = app
            .world()
            .resource::<Assets<AntiRubberCharMat>>()
            .get(hair_ext_a_id)
            .unwrap();
        assert!(
            hair_mat_guoman.extension.wash > 0.9,
            "Guoman style switch must sync wash to AntiRubberCharMat"
        );
    }

    #[test]
    fn w19_actor_skin_attach_wins_hero_riding_coat_while_anti_rubber_upgrades_boots_and_calibrates_skin()
     {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<AntiRubberCharMat>>()
            .init_resource::<Assets<actor_skin::Skin>>()
            .init_resource::<AntiRubberCharMatCache>()
            .init_resource::<AntiRubberWashState>()
            .insert_resource(ActiveArtStyle::new(ArtStyleOption::SongPhotoreal))
            .add_systems(
                Update,
                (
                    actor_skin::attach,
                    attach_and_calibrate_character_pbr.after(actor_skin::attach),
                ),
            )
            .add_systems(PostUpdate, calibrate_fitted_skin_materials);

        let dummy_mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Mesh::from(Cuboid::from_size(Vec3::splat(0.2))));
        let coat_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.52, 0.0, 0.42, false));
        let hair_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.48, 0.0, 0.44, false));
        let boot_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.48, 0.02, 0.38, true));

        let hero_root = app
            .world_mut()
            .spawn((
                Name::new("Hero_Xingzhe"),
                PlayerSkinnedRig,
                Performer::new(false),
            ))
            .id();

        let coat_node = app
            .world_mut()
            .spawn((
                Name::new("song_hero_xingzhe_27j_OuterGarment"),
                ChildOf(hero_root),
            ))
            .id();
        let coat_prim = app
            .world_mut()
            .spawn((
                Mesh3d(dummy_mesh.clone()),
                MeshMaterial3d(coat_std),
                SkinnedMesh::default(),
                ChildOf(coat_node),
            ))
            .id();

        let hair_node = app
            .world_mut()
            .spawn((
                Name::new("song_hero_xingzhe_27j_SongHairCap"),
                ChildOf(hero_root),
            ))
            .id();
        let hair_prim = app
            .world_mut()
            .spawn((
                Mesh3d(dummy_mesh.clone()),
                MeshMaterial3d(hair_std),
                SkinnedMesh::default(),
                ChildOf(hair_node),
            ))
            .id();

        let boot_node = app
            .world_mut()
            .spawn((
                Name::new("song_hero_xingzhe_27j_BootUpper_L"),
                ChildOf(hero_root),
            ))
            .id();
        let boot_prim = app
            .world_mut()
            .spawn((
                Mesh3d(dummy_mesh),
                MeshMaterial3d(boot_std),
                SkinnedMesh::default(),
                ChildOf(boot_node),
            ))
            .id();

        app.update();

        // 1. Hero `OuterGarment` MUST be claimed by `actor_skin::attach` (NOT stolen by AntiRubberCharMat),
        //    preserving `actor_skin::Source`, `double_sided == true`, `cull_mode == None`, AND calibrated by `PostUpdate`!
        assert!(
            app.world()
                .entity(coat_prim)
                .get::<actor_skin::Source>()
                .is_some(),
            "Hero OuterGarment must keep actor_skin::Source intact"
        );
        assert!(
            app.world()
                .entity(coat_prim)
                .get::<MeshMaterial3d<AntiRubberCharMat>>()
                .is_none(),
            "Hero OuterGarment must NOT be stolen into AntiRubberCharMat"
        );
        let coat_skin_h = app
            .world()
            .entity(coat_prim)
            .get::<MeshMaterial3d<actor_skin::Skin>>()
            .expect("Hero OuterGarment must own actor_skin::Skin")
            .id();
        let coat_skin = app
            .world()
            .resource::<Assets<actor_skin::Skin>>()
            .get(coat_skin_h)
            .unwrap();
        assert!(
            coat_skin.base.double_sided,
            "Hero RidingCoat double_sided must stay true"
        );
        assert_eq!(
            coat_skin.base.cull_mode, None,
            "Hero RidingCoat cull_mode must stay None"
        );
        assert!((0.68..=0.76).contains(&coat_skin.base.perceptual_roughness));
        assert!((0.22..=0.26).contains(&coat_skin.base.reflectance));
        assert_eq!(coat_skin.base.metallic, 0.0);

        // 2. Hero `SongHairCap` MUST stay on `actor_skin::Skin` AND get calibrated out of swim-cap roughness!
        let hair_skin_h = app
            .world()
            .entity(hair_prim)
            .get::<MeshMaterial3d<actor_skin::Skin>>()
            .expect("Hero SongHairCap must own actor_skin::Skin")
            .id();
        let hair_skin = app
            .world()
            .resource::<Assets<actor_skin::Skin>>()
            .get(hair_skin_h)
            .unwrap();
        assert!((0.62..=0.72).contains(&hair_skin.base.perceptual_roughness));
        assert!((0.26..=0.30).contains(&hair_skin.base.reflectance));

        // 3. Hero `BootUpper_L` (not claimed by `actor_skin`) upgrades cleanly to `AntiRubberCharMat` (layer 5)!
        let boot_ext_h = app
            .world()
            .entity(boot_prim)
            .get::<MeshMaterial3d<AntiRubberCharMat>>()
            .expect("Hero BootUpper_L must upgrade to AntiRubberCharMat")
            .id();
        let boot_ext = app
            .world()
            .resource::<Assets<AntiRubberCharMat>>()
            .get(boot_ext_h)
            .unwrap();
        assert_eq!(boot_ext.extension.layer, SKIN_SHADER_LAYER_LEATHER);
        assert!((0.88..=0.96).contains(&boot_ext.base.perceptual_roughness));
        assert!((0.28..=0.32).contains(&boot_ext.base.reflectance));
        assert_eq!(boot_ext.base.metallic, 0.0);
    }

    #[test]
    fn w19_seasonally_rebuilt_72j_citizen_material_syncs_art_style_wash() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<AntiRubberCharMat>>()
            .init_resource::<AntiRubberCharMatCache>()
            .init_resource::<AntiRubberWashState>()
            .insert_resource(ActiveArtStyle::new(ArtStyleOption::SongPhotoreal))
            .add_systems(Update, attach_and_calibrate_character_pbr)
            .add_systems(
                PostUpdate,
                (
                    sync_anti_rubber_citizen_seasons,
                    sync_anti_rubber_art_style_wash,
                )
                    .chain(),
            );

        let orig_std = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(sample_mat(0.55, 0.0, 0.45, false));
        let citizen_dna = jianghu_core::ResidentDNA::generate_regional_cohort_132(77)[0];
        let mut dna_comp = ResidentDnaComponent::from_dna(citizen_dna, Vec3::ONE);
        dna_comp.applied_visuals = true;
        let citizen_root = app
            .world_mut()
            .spawn((
                Name::new("Citizen_Seasonal"),
                dna_comp,
                LiveSong72JRigSpawned,
            ))
            .id();
        let robe_node = app
            .world_mut()
            .spawn((
                Name::new("song_citizen_72j_OuterGarment"),
                ChildOf(citizen_root),
            ))
            .id();
        let robe_prim = app
            .world_mut()
            .spawn((
                MeshMaterial3d(orig_std.clone()),
                CharGenGarmentSlot {
                    base_mat: orig_std,
                    is_trim: false,
                },
                ChildOf(robe_node),
            ))
            .id();

        app.update();
        let initial_ext_id = app
            .world()
            .entity(robe_prim)
            .get::<MeshMaterial3d<AntiRubberCharMat>>()
            .expect("citizen robe must upgrade to AntiRubberCharMat")
            .id();

        // Trigger seasonal attire switch -> rebuilds a brand-new `AntiRubberCharMat` handle!
        app.world_mut()
            .entity_mut(citizen_root)
            .get_mut::<ResidentDnaComponent>()
            .unwrap()
            .seasonal_attire = SeasonalAttireMode::WinterCloak;
        app.update();
        let seasonal_ext_id = app
            .world()
            .entity(robe_prim)
            .get::<MeshMaterial3d<AntiRubberCharMat>>()
            .unwrap()
            .id();
        assert_ne!(
            initial_ext_id, seasonal_ext_id,
            "seasonal switch must swap to a freshly rebuilt calibrated AntiRubberCharMat"
        );

        // Toggle ActiveArtStyle -> seasonally rebuilt material MUST receive `wash` sync!
        *app.world_mut().resource_mut::<ActiveArtStyle>() =
            ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan);
        app.update();
        let guoman_wash = app
            .world()
            .resource::<Assets<AntiRubberCharMat>>()
            .get(seasonal_ext_id)
            .unwrap()
            .extension
            .wash;
        assert!(
            guoman_wash > 0.9,
            "seasonally rebuilt 72J AntiRubberCharMat must receive Guoman wash sync (got {guoman_wash})"
        );

        // Toggle back to SongPhotoreal -> wash returns cleanly to 0.0!
        *app.world_mut().resource_mut::<ActiveArtStyle>() =
            ActiveArtStyle::new(ArtStyleOption::SongPhotoreal);
        app.update();
        let photo_wash = app
            .world()
            .resource::<Assets<AntiRubberCharMat>>()
            .get(seasonal_ext_id)
            .unwrap()
            .extension
            .wash;
        assert!(
            photo_wash < 0.05,
            "seasonally rebuilt 72J AntiRubberCharMat must return to photoreal wash=0 (got {photo_wash})"
        );
    }

    #[test]
    fn w23_calibrator_preserves_gold_embroidery_orm_metallic_jade_and_groom_hair_cards() {
        // 1. Houdini 22 gold-thread embroidered silk & belt (`metallic = 0.85..1.0` + ORM blue mask)
        //    MUST route to Silk/Leather (NOT MetalTrim!) AND preserve metallic & `1.0` ORM roughness!
        let mut gold_silk = sample_mat(1.0, 1.0, 0.25, true);
        assert_eq!(
            classify_character_surface("song_hero_xingzhe_27j_Cuff_L", "", None, false, &gold_silk),
            AntiRubberSurfaceClass::Silk
        );
        assert_eq!(
            classify_character_surface(
                "song_hero_xingzhe_27j_SongDiexieBelt",
                "",
                None,
                false,
                &gold_silk
            ),
            AntiRubberSurfaceClass::Leather
        );
        assert!(preserves_orm_metallic(
            AntiRubberSurfaceClass::Silk,
            &gold_silk
        ));
        assert!(!material_needs_calibration(
            AntiRubberSurfaceClass::Silk,
            &gold_silk
        ));
        assert!(!calibrate_character_material(
            AntiRubberSurfaceClass::Silk,
            &mut gold_silk
        ));
        assert_eq!(gold_silk.metallic, 1.0);
        assert_eq!(gold_silk.perceptual_roughness, 1.0);

        // 2. Celadon jade pendant stays untouched (`rough = 0.18`).
        let mut jade = sample_mat(0.18, 0.0, 0.45, true);
        assert_eq!(
            classify_character_surface("CeladonJadePendant", "Belt", None, false, &jade),
            AntiRubberSurfaceClass::MetalTrim
        );
        assert!(!calibrate_character_material(
            AntiRubberSurfaceClass::MetalTrim,
            &mut jade
        ));
        assert_eq!(jade.perceptual_roughness, 0.18);

        // 3. Groom `AlphaMode::Mask` hair cards build double-sided anisotropic `AntiRubberCharMat`.
        let mut card_std = sample_mat(1.0, 0.0, 0.28, true);
        card_std.alpha_mode = AlphaMode::Mask(0.45);
        assert_eq!(
            classify_character_surface("song_boss_dugu_27j_HairCards", "", None, false, &card_std),
            AntiRubberSurfaceClass::Hair
        );
        let built =
            build_anti_rubber_char_material(AntiRubberSurfaceClass::Hair, card_std, 0.0, false);
        assert_eq!(built.base.alpha_mode, AlphaMode::Mask(0.45));
        assert!(built.base.double_sided && built.base.cull_mode.is_none());
        assert!(built.base.anisotropy_strength >= 0.64);
        assert_eq!(built.base.perceptual_roughness, 1.0);
    }
}
