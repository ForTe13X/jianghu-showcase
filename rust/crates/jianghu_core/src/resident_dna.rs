//! M98 — `CharGen-ECS v2.0`: Exact 64-Byte Deterministic `ResidentDNA`, 72-Joint Northern Song
//! Skeletal Rig Descriptor, 24-Channel FACS Targets, and Modular Song Wardrobe Compiler
//! (`大宋六十四字节基因谱系 · 七十二关节骨骼与二十四通道表情服饰内核`).
//!
//! Directly closes Report-70 Critical Gap #1 (`CHARGEN_BIOMECH_V2`, breaking the 4-clone HM08
//! ceiling across all 31 Song regions and 100k+ SoA populations):
//! - **Pure Deterministic Integer / Fixed-Point Math (`AGENTS.md` #1–#3)**: ZERO floats (`f32`/`f64`),
//!   ZERO transcendentals, ZERO SceneTree coupling, ZERO ambient randomness (`randi`/`randf`/`thread_rng`).
//!   All derivation flows through BLAKE3 domain-separated with `RngStreamId::AgentVariation`.
//! - **Exact Single Cache Line (`#[repr(C)]`, `64` bytes, `8`-byte aligned, `0` padding bytes)**:
//!   `1,000,000` residents occupy strictly `64 MB` with zero heap allocations.
//! - **Complete Morphological & Cultural Expressivity**:
//!   1. Somatotype in millimeters & basis points (`height_mm`, `shoulder_bps`, `waist_bps`, `limb_ratio_bps`).
//!   2. 8-axis quantized craniofacial PCA weights (`face_pca: [i8; 8]`).
//!   3. Monotonic age cohort (`8..=95` years) driving posture stoop, dermal wrinkles, and hair greying.
//!   4. 24-channel FACS neutral/expressive targets (`[u16; 24]` in `0..=10_000` bps) + 10-channel HM08 projection.
//!   5. 72-joint Northern Song skeletal rig schema (Core/Spine, Dual Eye Gaze + Eyelids + Jaw + 4 Brows,
//!      Arms, 10 articulated fingers × 3 phalanges = 30 finger joints, Legs/Feet, and 6 Song robe/hair bones).
//!   6. Modular Song wardrobe slots (`outer_robe`, `inner_collar`, `sash_style`, `headgear`, `footwear`,
//!      32 Northern Song mineral/botanical dyes for primary & contrasting trim, and 8 micro-PBR fabric weaves).
//! - **Anti-Tautology Diversity Auditor (`CharGenCohortAudit`)**: Verifies 132/132 unique regional
//!   citizens, 10,000/10,000 SoA stress scalability, pure-integer Shannon entropy `> 4.500` bits across
//!   visual wardrobe+somatotype buckets, and bit-exact `StateHash`, while strictly rejecting 4-clone
//!   baseline rosters (even when naively salted with distinct IDs).

use crate::{RngStreamId, StateHash, StateHasher, rng::mix_u64};
use blake3::Hasher;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};

/// Canonical size of `ResidentDNA` in bytes (exact single CPU cache line).
pub const RESIDENT_DNA_BYTES: usize = 64;
/// Canonical count of regional live citizens audited across the Northern Song empire.
pub const REGIONAL_COHORT_SIZE: usize = 132;
/// Total playable Song Dynasty regions represented in the world atlas (`0..31`).
pub const SONG_REGION_COUNT: u8 = 31;
/// Exact articulated joint count of the `CharGen-ECS v2.0` Northern Song skeletal rig.
pub const SONG_RIG_72_JOINT_COUNT: usize = 72;
/// Exact ARKit/Song facial action coding channels evaluated per LOD0 citizen.
pub const FACS_24_CHANNEL_COUNT: usize = 24;
/// Minimum required Shannon entropy in milli-bits (`4_500` = `4.500` bits) to pass the diversity gate.
pub const MIN_ENTROPY_MILLI_BITS: u32 = 4_500;
/// Reference Song human stature in millimeters matching AR7 metric parity (`1.720 m`).
pub const AR7_REF_HEIGHT_MM: u16 = 1_720;

/// Bitflag indicating full 72-joint skeletal rig expansion is active.
pub const RIG_FLAG_72_JOINT_ENABLED: u16 = 1 << 0;
/// Bitflag indicating 24-channel FACS expression targets are active.
pub const RIG_FLAG_FACS_24_ENABLED: u16 = 1 << 1;
/// Bitflag indicating modular KTX2 wardrobe layering is active.
pub const RIG_FLAG_MODULAR_WARDROBE: u16 = 1 << 2;
/// Bitflag indicating left-handedness (minor population variation).
pub const RIG_FLAG_LEFT_HANDED: u16 = 1 << 3;
/// Bitflag indicating rain/weather cloak or oiled-paper umbrella readiness.
pub const RIG_FLAG_WEATHER_CLOAK_READY: u16 = 1 << 4;
/// Bitflag indicating scholar crystal spectacles / reading monocle (*aidai*).
pub const RIG_FLAG_SCHOLAR_SPECTACLES: u16 = 1 << 5;
/// Bitflag indicating martial stance / weapon-carry posture readiness.
pub const RIG_FLAG_MARTIAL_BEARING: u16 = 1 << 6;
/// Bitflag indicating `CharGen-ECS v2.1` `45.0°` A-pose shoulder corrective calibration is active.
pub const RIG_FLAG_APOSE_45_CALIBRATED: u16 = 1 << 7;

/// Canonical `CharGen-ECS v2.1` A-pose shoulder abduction below horizontal T-pose (`45.0°` = `785 mrad`).
pub const APOSE_45_SHOULDER_ABDUCTION_MRAD: i16 = 785;
/// Canonical `CharGen-ECS v2.1` A-pose rest angle in decidegrees (`450` = `45.0°`).
pub const APOSE_45_REST_ANGLE_DEG_X10: i16 = 450;
/// Canonical relaxed standing arm drop from horizontal T-pose in decidegrees (`760` = `76.0°`, Report 75).
pub const APOSE_45_RELAXED_STANDING_DROP_DEG_X10: i16 = 760;
/// Canonical full vertical arm adduction from horizontal T-pose in decidegrees (`900` = `90.0°`).
pub const APOSE_45_FULL_ADDUCTION_DEG_X10: i16 = 900;
/// Canonical default clavicle elevation neutralization in milliradians (`87 mrad` ≈ `5.0°`).
pub const APOSE_45_DEFAULT_CLAVICLE_LIFT_MRAD: i16 = 87;
/// Canonical default natural forearm flexion in milliradians (`140 mrad` ≈ `8.0°`).
pub const APOSE_45_DEFAULT_ELBOW_BEND_MRAD: i16 = 140;
/// Canonical default stance hip abduction in milliradians (`105 mrad` ≈ `6.0°`).
pub const APOSE_45_DEFAULT_HIP_ABDUCTION_MRAD: i16 = 105;
/// Unclamped vertical sole-plane clearance guard in millimeters (`+1 mm` floor safety margin).
pub const APOSE_45_SOLE_GUARD_MM: i16 = 1;
/// Canonical cohort size for `v2.1` historical garment/footwear coherence verification (`10,000`).
pub const COHERENCE_AUDIT_COHORT_SIZE: usize = 10_000;

/// Historical Northern Song social class shaping silhouette, wardrobe eligibility, and posture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SongSocialClass {
    /// `士人` — Imperial academy scholar, literati, calligraphy master
    Scholar = 0,
    /// `百工` — Master artisan, potter, silk weaver, smith, culinary chef
    Artisan = 1,
    /// `商贾` — Guild merchant, tea-horse trader, maritime shipmaster
    Merchant = 2,
    /// `捕快` — Six Doors constable, magistrate bailiff, frontier garrison
    Constable = 3,
    /// `僧道` — Chan Buddhist monk or Daoist mountain cultivator
    Monk = 4,
    /// `农渔` — Peasant farmer, canal boatman, fisherman, salt worker
    Peasant = 5,
    /// `官宦` — Imperial official, gentry noble, circuit commissioner
    Noble = 6,
    /// `伶人` — Washi storyteller, pipa musician, festival dancer
    Performer = 7,
}

impl SongSocialClass {
    pub const COUNT: usize = 8;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Scholar,
        Self::Artisan,
        Self::Merchant,
        Self::Constable,
        Self::Monk,
        Self::Peasant,
        Self::Noble,
        Self::Performer,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::COUNT]
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Scholar => "Scholar",
            Self::Artisan => "Artisan",
            Self::Merchant => "Merchant",
            Self::Constable => "Constable",
            Self::Monk => "Monastic",
            Self::Peasant => "Peasant/Boatman",
            Self::Noble => "Official/Gentry",
            Self::Performer => "Performer",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Scholar => "士人",
            Self::Artisan => "百工",
            Self::Merchant => "商贾",
            Self::Constable => "捕快军士",
            Self::Monk => "僧道",
            Self::Peasant => "农渔船户",
            Self::Noble => "官宦士绅",
            Self::Performer => "瓦舍伶人",
        }
    }
}

/// Gender presentation driving anatomical stature/shoulder priors and traditional Song coiffures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum GenderPresentation {
    Feminine = 0,
    Masculine = 1,
    Androgynous = 2,
}

impl GenderPresentation {
    pub const COUNT: usize = 3;

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 3 {
            0 => Self::Feminine,
            1 => Self::Masculine,
            _ => Self::Androgynous,
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Feminine => "Feminine",
            Self::Masculine => "Masculine",
            Self::Androgynous => "Androgynous",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Feminine => "女相",
            Self::Masculine => "男相",
            Self::Androgynous => "清雅中性",
        }
    }
}

/// Physiological age cohort derived deterministically from `age_years` (`8..=95`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum AgeCohort {
    /// `8..=17` years — Juvenile / apprentice
    Youth = 0,
    /// `18..=29` years — Young adult
    YoungAdult = 1,
    /// `30..=49` years — Prime adult
    PrimeAdult = 2,
    /// `50..=64` years — Mature elder artisan / official
    Mature = 3,
    /// `65..=95` years — Venerable elder
    Elder = 4,
}

impl AgeCohort {
    #[inline]
    pub const fn from_age_years(age_years: u8) -> Self {
        match age_years {
            0..=17 => Self::Youth,
            18..=29 => Self::YoungAdult,
            30..=49 => Self::PrimeAdult,
            50..=64 => Self::Mature,
            _ => Self::Elder,
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Youth => "Youth",
            Self::YoungAdult => "Young Adult",
            Self::PrimeAdult => "Prime Adult",
            Self::Mature => "Mature",
            Self::Elder => "Elder",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Youth => "少年",
            Self::YoungAdult => "青年",
            Self::PrimeAdult => "壮年",
            Self::Mature => "中年",
            Self::Elder => "长者",
        }
    }
}

/// 8 orthogonal craniofacial PCA axis names encoded in `ResidentDNA::face_pca`.
pub const FACE_PCA_AXIS_NAMES: [&str; 8] = [
    "jaw_width",
    "nose_bridge_height",
    "brow_ridge_prominence",
    "eye_aperture_slant",
    "cheekbone_arch",
    "lip_fullness",
    "craniofacial_length",
    "chin_projection",
];

/// Exact 64-byte (`#[repr(C)]`, single cache line, zero padding) deterministic citizen genome.
///
/// Every field uses pure integer / fixed-point units (`mm`, `bps`, quantized `i8`/`u8`) so
/// headless simulation, 100k+ SoA crowds, and client rendering share bit-exact identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(C)]
pub struct ResidentDNA {
    /// Offset `0..8`: Deterministic 64-bit BLAKE3 master identity hash.
    pub dna_hash: u64,
    /// Offset `8..12`: Canonical citizen identifier within world/cohort.
    pub citizen_id: u32,
    /// Offset `12`: Song region index (`0..31`).
    pub region_id: u8,
    /// Offset `13`: Encoded `SongSocialClass` (`0..8`).
    pub social_class: u8,
    /// Offset `14`: Encoded `GenderPresentation` (`0..3`).
    pub gender: u8,
    /// Offset `15`: Chronological age in years (`8..=95`).
    pub age_years: u8,

    /// Offset `16..18`: Standing stature in millimeters (`1_460..=1_960` mm, AR7 ref = `1_720` mm).
    pub height_mm: u16,
    /// Offset `18..20`: Biacromial shoulder width multiplier in bps (`8_200..=12_200`, `10_000` = 1.0x).
    pub shoulder_bps: u16,
    /// Offset `20..22`: Waist/torso girth multiplier in bps (`8_000..=12_500`, `10_000` = 1.0x).
    pub waist_bps: u16,
    /// Offset `22..24`: Limb-to-torso length proportion in bps (`9_000..=11_200`, `10_000` = 1.0x).
    pub limb_ratio_bps: u16,

    /// Offset `24..32`: 8 orthogonal quantized craniofacial PCA weights (`-127..=127`).
    pub face_pca: [i8; 8],

    /// Offset `32..34`: Signed thoracic posture stoop/poise in bps (`-600..=1_800`, `+` = elder stoop).
    pub posture_stoop_bps: i16,
    /// Offset `34`: Age & weathering dermal wrinkle depth (`0..=255`).
    pub wrinkle_depth_u8: u8,
    /// Offset `35`: Hair silvering/greying ratio (`0..=255`).
    pub hair_grey_u8: u8,
    /// Offset `36`: Regional melanin & undertone palette index (`0..=31`).
    pub skin_tone_idx: u8,
    /// Offset `37`: Iris pigment luminance/hue index (`0..=15`).
    pub eye_iris_idx: u8,
    /// Offset `38`: CC0 modular Song hairstyle / coiffure / tonsure ID (`0..=47`).
    pub hair_style_id: u8,
    /// Offset `39`: Beard / mustache / brow trim ID (`0..=15`).
    pub facial_hair_id: u8,

    /// Offset `40`: Modular Song outer robe silhouette (`0..=15`).
    pub outer_robe: u8,
    /// Offset `41`: Modular inner collar / lapel cut (`0..=7`).
    pub inner_collar: u8,
    /// Offset `42`: Modular waist sash / *geidai* belt style (`0..=7`).
    pub sash_style: u8,
    /// Offset `43`: Modular Song headgear / hair ornament (`0..=15`).
    pub headgear: u8,
    /// Offset `44`: Modular Song footwear slot (low bits map `0..=4` onto `SongFootwearArch`, high bits trim).
    pub footwear: u8,
    /// Offset `45`: Primary Song mineral/botanical dye index (`0..=31`).
    pub primary_pigment: u8,
    /// Offset `46`: Contrasting trim/collar/sash dye index (`0..=31`, guaranteed `!= primary_pigment`).
    pub trim_pigment: u8,
    /// Offset `47`: Micro-PBR textile weave & KTX2 atlas layer index (`0..=7`).
    pub fabric_weave: u8,

    /// Offset `48..54`: 6 compact neutral-expression FACS temperament axes (`-127..=127`).
    pub facs_neutral_bias: [i8; 6],
    /// Offset `54..58`: Dual eye saccade/convergence, jaw relax, brow rest pitch biases (`-127..=127`).
    pub gaze_jaw_brow_bias: [i8; 4],
    /// Offset `58..60`: Left & right 5-finger natural rest curl posture seeds.
    pub finger_curl_bias: [u8; 2],
    /// Offset `60..62`: Rig/FACS/wardrobe feature flags (`RIG_FLAG_*`).
    pub rig_profile_flags: u16,
    /// Offset `62..64`: Natural stride cadence multiplier in bps (`8_200..=11_800`).
    pub gait_cadence_bps: u16,
}

// Compile-time structural invariants: exact 64-byte single cache line, 8-byte alignment.
const _: () = assert!(core::mem::size_of::<ResidentDNA>() == RESIDENT_DNA_BYTES);
const _: () = assert!(core::mem::align_of::<ResidentDNA>() == 8);

/// 5 authentic Northern Song footwear classes matching `jianghu_client::biomech_v11::SongFootwearClass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SongFootwearArch {
    /// `云履` — Embroidered silk cloud-toe slippers (`18 mm` heel)
    SilkCloudSlipper = 0,
    /// `官靴` — Stiff black-leather Song magistrate & constable boots (`34 mm` heel)
    OfficialLeatherBoot = 1,
    /// `草鞋` — Flexible woven straw sandals (`12 mm` heel)
    WovenStrawSandal = 2,
    /// `绣花鞋` — Modest Song embroidered court shoes (`32 mm` heel)
    EmbroideredCourtShoe = 3,
    /// `铁甲战靴` — Heavy lamellar iron garrison war boots (`42 mm` heel)
    HeavyIronWarBoot = 4,
}

impl SongFootwearArch {
    pub const COUNT: usize = 5;

    pub const ALL: [Self; Self::COUNT] = [
        Self::SilkCloudSlipper,
        Self::OfficialLeatherBoot,
        Self::WovenStrawSandal,
        Self::EmbroideredCourtShoe,
        Self::HeavyIronWarBoot,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::COUNT]
    }

    #[inline]
    pub const fn heel_height_mm(self) -> u16 {
        match self {
            Self::WovenStrawSandal => 12,
            Self::SilkCloudSlipper => 18,
            Self::EmbroideredCourtShoe => 32,
            Self::OfficialLeatherBoot => 34,
            Self::HeavyIronWarBoot => 42,
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::SilkCloudSlipper => "Silk Cloud Slipper",
            Self::OfficialLeatherBoot => "Official Leather Boot",
            Self::WovenStrawSandal => "Woven Straw Sandal",
            Self::EmbroideredCourtShoe => "Embroidered Court Shoe",
            Self::HeavyIronWarBoot => "Heavy Iron War Boot",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SilkCloudSlipper => "云履",
            Self::OfficialLeatherBoot => "官靴",
            Self::WovenStrawSandal => "草鞋",
            Self::EmbroideredCourtShoe => "绣花鞋",
            Self::HeavyIronWarBoot => "铁甲战靴",
        }
    }
}

/// 8 authentic Northern Song micro-PBR fabric weaves with integer roughness/metallic/sheen parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SongFabricWeave {
    SongJinBrocade = 0,
    RawSilkLing = 1,
    RamieLinen = 2,
    HempHomespun = 3,
    OiledCotton = 4,
    LacquerLeather = 5,
    LamellarIron = 6,
    MonasticWool = 7,
}

impl SongFabricWeave {
    pub const COUNT: usize = 8;

    pub const ALL: [Self; Self::COUNT] = [
        Self::SongJinBrocade,
        Self::RawSilkLing,
        Self::RamieLinen,
        Self::HempHomespun,
        Self::OiledCotton,
        Self::LacquerLeather,
        Self::LamellarIron,
        Self::MonasticWool,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::COUNT]
    }

    /// Perceptual roughness in basis points (`0..=10_000`).
    pub const fn roughness_bps(self) -> u16 {
        match self {
            Self::SongJinBrocade => 5_400,
            Self::RawSilkLing => 4_800,
            Self::RamieLinen => 8_100,
            Self::HempHomespun => 8_900,
            Self::OiledCotton => 7_200,
            Self::LacquerLeather => 4_200,
            Self::LamellarIron => 3_600,
            Self::MonasticWool => 8_600,
        }
    }

    /// Metallic reflectance in basis points (`0..=10_000`).
    pub const fn metallic_bps(self) -> u16 {
        match self {
            Self::SongJinBrocade => 1_200, // Subtle woven gold thread
            Self::LamellarIron => 7_800,
            Self::LacquerLeather => 800,
            _ => 0,
        }
    }

    /// Velvet/silk Fresnel grazing sheen weight in basis points (`0..=10_000`, Report 70 §2.2).
    pub const fn sheen_bps(self) -> u16 {
        match self {
            Self::SongJinBrocade => 7_200,
            Self::RawSilkLing => 6_800,
            Self::RamieLinen => 4_200,
            Self::MonasticWool => 5_500,
            Self::HempHomespun => 3_400,
            Self::OiledCotton => 2_800,
            Self::LacquerLeather => 1_500,
            Self::LamellarIron => 600,
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::SongJinBrocade => "Song-Jin Brocade",
            Self::RawSilkLing => "Raw Silk Ling",
            Self::RamieLinen => "Ramie Linen",
            Self::HempHomespun => "Hemp Homespun",
            Self::OiledCotton => "Oiled Cotton",
            Self::LacquerLeather => "Lacquer Leather",
            Self::LamellarIron => "Lamellar Iron",
            Self::MonasticWool => "Monastic Wool",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SongJinBrocade => "宋锦织金",
            Self::RawSilkLing => "素绫罗纱",
            Self::RamieLinen => "苎麻夏布",
            Self::HempHomespun => "粗麻布衣",
            Self::OiledCotton => "桐油棉布",
            Self::LacquerLeather => "漆皮护甲",
            Self::LamellarIron => "山文铁甲",
            Self::MonasticWool => "僧伽褐呢",
        }
    }
}

/// Curated Northern Song mineral & botanical dye specification (exact integer sRGB `[u8; 3]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SongPigmentSpec {
    pub index: u8,
    pub name_en: &'static str,
    pub name_zh: &'static str,
    pub srgb: [u8; 3],
}

/// 32 historically attested Northern Song mineral & botanical textile dyes.
pub const SONG_PIGMENT_PALETTE_32: [SongPigmentSpec; 32] = [
    SongPigmentSpec {
        index: 0,
        name_en: "Ru Celadon",
        name_zh: "天青汝窑",
        srgb: [132, 168, 174],
    },
    SongPigmentSpec {
        index: 1,
        name_en: "Song Indigo",
        name_zh: "靛青蓝",
        srgb: [46, 74, 114],
    },
    SongPigmentSpec {
        index: 2,
        name_en: "Moonlight White",
        name_zh: "月白绫",
        srgb: [216, 224, 226],
    },
    SongPigmentSpec {
        index: 3,
        name_en: "Madder Crimson",
        name_zh: "茜草绯",
        srgb: [158, 54, 52],
    },
    SongPigmentSpec {
        index: 4,
        name_en: "Ink Pine",
        name_zh: "松烟墨",
        srgb: [44, 52, 56],
    },
    SongPigmentSpec {
        index: 5,
        name_en: "Tea Brown",
        name_zh: "茶褐",
        srgb: [112, 82, 56],
    },
    SongPigmentSpec {
        index: 6,
        name_en: "Bamboo Jade",
        name_zh: "竹青",
        srgb: [94, 134, 102],
    },
    SongPigmentSpec {
        index: 7,
        name_en: "Imperial Ochre",
        name_zh: "赭黄",
        srgb: [176, 126, 62],
    },
    SongPigmentSpec {
        index: 8,
        name_en: "Lotus Blush",
        name_zh: "藕荷粉",
        srgb: [194, 146, 152],
    },
    SongPigmentSpec {
        index: 9,
        name_en: "Cinnabar Vermilion",
        name_zh: "朱砂红",
        srgb: [178, 58, 44],
    },
    SongPigmentSpec {
        index: 10,
        name_en: "Slate Ash",
        name_zh: "青灰",
        srgb: [108, 118, 124],
    },
    SongPigmentSpec {
        index: 11,
        name_en: "Gardenia Amber",
        name_zh: "栀子鹅黄",
        srgb: [204, 168, 86],
    },
    SongPigmentSpec {
        index: 12,
        name_en: "Mulberry Purple",
        name_zh: "紫檀绯",
        srgb: [102, 62, 88],
    },
    SongPigmentSpec {
        index: 13,
        name_en: "Deep Cyan",
        name_zh: "石青",
        srgb: [52, 102, 118],
    },
    SongPigmentSpec {
        index: 14,
        name_en: "Hemp Sand",
        name_zh: "本色麻",
        srgb: [178, 162, 134],
    },
    SongPigmentSpec {
        index: 15,
        name_en: "Wisteria Mist",
        name_zh: "丁香淡紫",
        srgb: [152, 136, 168],
    },
    SongPigmentSpec {
        index: 16,
        name_en: "Cypress Moss",
        name_zh: "苍柏绿",
        srgb: [66, 98, 72],
    },
    SongPigmentSpec {
        index: 17,
        name_en: "Bronze Umber",
        name_zh: "古铜褐",
        srgb: [106, 74, 48],
    },
    SongPigmentSpec {
        index: 18,
        name_en: "Alum Ivory",
        name_zh: "宣纸素",
        srgb: [224, 216, 198],
    },
    SongPigmentSpec {
        index: 19,
        name_en: "Persimmon Rust",
        name_zh: "柿漆红",
        srgb: [154, 78, 48],
    },
    SongPigmentSpec {
        index: 20,
        name_en: "Canal Teal",
        name_zh: "碧波青",
        srgb: [64, 128, 126],
    },
    SongPigmentSpec {
        index: 21,
        name_en: "Saffron Gold",
        name_zh: "郁金黄",
        srgb: [196, 148, 56],
    },
    SongPigmentSpec {
        index: 22,
        name_en: "Iron Slate",
        name_zh: "玄铁青",
        srgb: [56, 64, 74],
    },
    SongPigmentSpec {
        index: 23,
        name_en: "Plum Wine",
        name_zh: "绛梅紫",
        srgb: [122, 54, 68],
    },
    SongPigmentSpec {
        index: 24,
        name_en: "Willow Sprout",
        name_zh: "柳芽绿",
        srgb: [138, 162, 102],
    },
    SongPigmentSpec {
        index: 25,
        name_en: "Desert Ochre",
        name_zh: "大漠土黄",
        srgb: [182, 140, 92],
    },
    SongPigmentSpec {
        index: 26,
        name_en: "Peony Coral",
        name_zh: "牡丹珊瑚",
        srgb: [192, 102, 94],
    },
    SongPigmentSpec {
        index: 27,
        name_en: "Cloud Silver",
        name_zh: "云水银灰",
        srgb: [168, 174, 180],
    },
    SongPigmentSpec {
        index: 28,
        name_en: "Lacquer Black",
        name_zh: "乌漆玄",
        srgb: [36, 38, 44],
    },
    SongPigmentSpec {
        index: 29,
        name_en: "Pomegranate Red",
        name_zh: "石榴红",
        srgb: [168, 48, 56],
    },
    SongPigmentSpec {
        index: 30,
        name_en: "Longjing Leaf",
        name_zh: "龙井嫩青",
        srgb: [112, 148, 92],
    },
    SongPigmentSpec {
        index: 31,
        name_en: "Brocade Gilt",
        name_zh: "赤金织锦",
        srgb: [192, 158, 84],
    },
];

/// 16 modular Northern Song outer-robe silhouette names (EN-first).
pub const SONG_OUTER_ROBE_NAMES: [&str; 16] = [
    "Beizi Open Coat (褙子)",
    "Yuanlingpao Round-Collar Robe (圆领袍)",
    "Lanshan Scholar Gown (襕衫)",
    "Daopao Side-Slit Robe (道袍)",
    "Zhiduo Straight Robe (直裰)",
    "Duanhe Working Tunic (短褐)",
    "Banbi Half-Sleeve Vest (半臂)",
    "Banjia Guard Surcoat (袢甲)",
    "Shanwenjia Lamellar Coat (山文甲)",
    "Kasaya Monastic Mantle (袈裟)",
    "Ruqun Pleated Jacket-Skirt (襦裙)",
    "Daxiu Ceremonial Gown (大袖衫)",
    "Panling Merchant Coat (盘领商袍)",
    "Youbu Canal Rain-Cape (油布蓑衣)",
    "Xixia Caravan Overcoat (胡风翻领袍)",
    "Jinpao Brocade Tunic (锦绣公服)",
];

/// 8 modular Song inner-collar styles.
pub const SONG_INNER_COLLAR_NAMES: [&str; 8] = [
    "Crossed Jiaoling (交领右衽)",
    "Round Yuanling (圆领护颈)",
    "Parallel Duijin (对襟直领)",
    "Brocade Trim Stand Collar (立领锦边)",
    "Layered Cloud Collar (云肩叠领)",
    "Monastic Rolled Hem (僧领素边)",
    "Fur-Lined Frontier Collar (毛边护领)",
    "Silk-Edged V-Placket (素绫斜襟)",
];

/// 8 modular Song waist sash / belt styles.
pub const SONG_SASH_STYLE_NAMES: [&str; 8] = [
    "Silk Palace Ribbon (宫绦)",
    "Jade-Plaque Geidai Belt (玉革带)",
    "Leather Constable Belt (黑革公带)",
    "Braided Hemp Cord (麻绳束带)",
    "Cloud-Tassel Scholar Sash (云纹绶带)",
    "Iron-Buckle Garrison Belt (铁扣战带)",
    "Brocade Apron Tie (织锦围裙带)",
    "Mercantile Coin-Pouch Sash (算袋商带)",
];

/// 16 modular Song headgear / coiffure ornament styles.
pub const SONG_HEADGEAR_NAMES: [&str; 16] = [
    "Bare Topknot (束发无冠)",
    "Dongpojin Scholar Cap (东坡巾)",
    "Zhanjiao Futou Winged Cap (展脚幞头)",
    "Bamboo Douli Rain Hat (竹编斗笠)",
    "Jade Hairpin Crown (白玉发冠)",
    "Peony Floral Haircomb (牡丹花钗)",
    "Indigo Artisan Kerchief (青布包头)",
    "Felt Caravan Hat (毡帽)",
    "Lotus Daoist Coronet (莲花道冠)",
    "Monastic Clean Tonsure (净发禅相)",
    "Silk Ribbon Chignon (素绫发带)",
    "Four-Corner Sifangjin (四方平定巾)",
    "Lacquered Bamboo Cap (漆纱笼巾)",
    "Iron Kettle Helmet (铁兜鍪)",
    "Pearl-Pinned Court Bun (珍珠挑心髻)",
    "Reed Boatman Sun-Hat (苇编渔笠)",
];

/// Expanded modular Song Dynasty wardrobe specification decoded deterministically from `ResidentDNA`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongWardrobeDescriptor {
    pub outer_robe_id: u8,
    pub inner_collar_id: u8,
    pub sash_style_id: u8,
    pub headgear_id: u8,
    pub footwear_arch: SongFootwearArch,
    pub footwear_trim_variant: u8,
    pub primary_pigment: SongPigmentSpec,
    pub trim_pigment: SongPigmentSpec,
    pub fabric_weave: SongFabricWeave,
    pub ktx2_atlas_layer: u8,
    pub wardrobe_signature: u64,
}

impl SongWardrobeDescriptor {
    pub const fn outer_robe_name(&self) -> &'static str {
        SONG_OUTER_ROBE_NAMES[(self.outer_robe_id as usize) % SONG_OUTER_ROBE_NAMES.len()]
    }

    pub const fn inner_collar_name(&self) -> &'static str {
        SONG_INNER_COLLAR_NAMES[(self.inner_collar_id as usize) % SONG_INNER_COLLAR_NAMES.len()]
    }

    pub const fn sash_name(&self) -> &'static str {
        SONG_SASH_STYLE_NAMES[(self.sash_style_id as usize) % SONG_SASH_STYLE_NAMES.len()]
    }

    pub const fn headgear_name(&self) -> &'static str {
        SONG_HEADGEAR_NAMES[(self.headgear_id as usize) % SONG_HEADGEAR_NAMES.len()]
    }
}

/// Deterministic seasonal & utilitarian Northern Song attire palette (`VAR-4` / `M117`).
///
/// Pure integer (`0` floats, `0` heap): pairs historically attested `SONG_PIGMENT_PALETTE_32`
/// primary/trim dyes (`primary != trim`), regional mineral/botanical accent dyes, and micro-PBR
/// fabric weave cues so Phase-3 renderers can visibly reflect `has_winter_cloak`, `has_summer_gauze`,
/// and `WorkTunic` across Qinghe and all 31 Song regions without changing `ResidentDNA`'s 64-byte layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeasonalAttirePalette {
    pub primary_pigment: SongPigmentSpec,
    pub trim_pigment: SongPigmentSpec,
    pub regional_accent: SongPigmentSpec,
    pub fabric_weave: SongFabricWeave,
    /// Blend strength (`0..=10_000` bps) when tinting an actor's outer garment toward seasonal attire.
    pub mantle_tint_bps: u16,
    /// Velvet/silk Fresnel sheen target in basis points (`0..=10_000`).
    pub sheen_bps: u16,
    /// Perceptual micro-PBR roughness target in basis points (`0..=10_000`).
    pub roughness_bps: u16,
}

impl SeasonalAttirePalette {
    /// Approximate perceived Rec.709 integer luminance (`0..=255`) of `primary_pigment`.
    #[inline]
    pub const fn primary_luma_u8(&self) -> u8 {
        let [r, g, b] = self.primary_pigment.srgb;
        ((r as u32 * 2126 + g as u32 * 7152 + b as u32 * 722) / 10_000) as u8
    }
}

/// Regional mineral & botanical accent dye index table across all 31 Northern Song regions (`0..31`).
const REGIONAL_ACCENT_PIGMENT_IDX_31: [u8; SONG_REGION_COUNT as usize] = [
    0,  // 0: QingheTown — Ru Celadon (天青汝窑)
    1,  // 1: NorthernFrontier — Song Indigo (靛青蓝)
    6,  // 2: BambooShrine — Bamboo Jade (竹青)
    20, // 3: SouthFishery — Canal Teal (碧波青)
    24, // 4: QixiaAcademy — Willow Sprout (柳芽绿)
    30, // 5: LinanWestLake — Longjing Leaf (龙井嫩青)
    27, // 6: SuzhouPingjiang — Cloud Silver (云水银灰)
    31, // 7: BianjingCapital — Brocade Gilt (赤金织锦)
    4,  // 8: WudangPeak — Ink Pine (松烟墨)
    26, // 9: LuoyangPeony — Peony Coral (牡丹珊瑚)
    25, // 10: DunhuangOasis — Desert Ochre (大漠土黄)
    13, // 11: QuanzhouPort — Deep Cyan (石青)
    23, // 12: BashuBrocade — Plum Wine (绛梅紫)
    22, // 13: TaiyuanForge — Iron Slate (玄铁青)
    19, // 14: WuchangCrane — Persimmon Rust (柿漆红)
    0,  // 15: JingdezhenKiln — Ru Celadon (天青汝窑)
    21, // 16: YangzhouCanal — Saffron Gold (郁金黄)
    16, // 17: JianmenPass — Cypress Moss (苍柏绿)
    11, // 18: LuzhouTeaPost — Gardenia Amber (栀子鹅黄)
    18, // 19: ZigongSaltWell — Alum Ivory (宣纸素)
    2,  // 20: LushanWhiteDeer — Moonlight White (月白绫)
    15, // 21: HengshanYuelu — Wisteria Mist (丁香淡紫)
    6,  // 22: EmeiCloudMist — Bamboo Jade (竹青)
    3,  // 23: KaifengFancheng — Madder Crimson (茜草绯)
    20, // 24: HangzhouQiantang — Canal Teal (碧波青)
    12, // 25: ChengduJiaozi — Mulberry Purple (紫檀绯)
    29, // 26: ChangshaTongguan — Pomegranate Red (石榴红)
    17, // 27: FuzhouMinjiang — Bronze Umber (古铜褐)
    13, // 28: GuangzhouNanhai — Deep Cyan (石青)
    5,  // 29: ChanganGuazhong — Tea Brown (茶褐)
    9,  // 30: DaliErhai — Cinnabar Vermilion (朱砂红)
];

/// Resolves the deterministic regional accent dye (`SONG_PIGMENT_PALETTE_32`) for a Song region ID (`0..31`).
#[inline]
pub const fn regional_accent_pigment(region_id: u8) -> SongPigmentSpec {
    let idx = REGIONAL_ACCENT_PIGMENT_IDX_31[(region_id as usize) % (SONG_REGION_COUNT as usize)];
    SONG_PIGMENT_PALETTE_32[(idx as usize) % 32]
}

#[inline]
const fn pick_distinct_pigment(
    primary_idx: u8,
    candidates: &[u8],
    selector: u64,
) -> SongPigmentSpec {
    let len = candidates.len();
    let start = (selector as usize) % len;
    let mut offset = 0usize;
    while offset < len {
        let idx = candidates[(start + offset) % len] % 32;
        if idx != primary_idx {
            return SONG_PIGMENT_PALETTE_32[idx as usize];
        }
        offset += 1;
    }
    SONG_PIGMENT_PALETTE_32[((primary_idx as usize) + 1) % 32]
}

/// Deterministically derives a warm winter cloak / brocade mantle palette (`寒氅`, `VAR-4`)
/// from a citizen's `ResidentDNA` social class, identity hash, and region accent (`0` floats).
pub const fn winter_cloak_palette(dna: &ResidentDNA) -> SeasonalAttirePalette {
    let sel_p = dna.dna_hash ^ (dna.citizen_id as u64).wrapping_mul(0x9E37_79B9);
    let sel_t = dna.dna_hash.rotate_right(19) ^ (dna.region_id as u64);
    let (primary_pool, trim_pool, weave): (&[u8], &[u8], SongFabricWeave) =
        match SongSocialClass::from_u8(dna.social_class) {
            SongSocialClass::Monk => (
                &[5, 16, 17, 4],
                &[14, 10, 18],
                SongFabricWeave::MonasticWool,
            ),
            SongSocialClass::Noble | SongSocialClass::Scholar => (
                &[12, 23, 1, 4, 13],
                &[31, 21, 7, 18],
                SongFabricWeave::SongJinBrocade,
            ),
            SongSocialClass::Constable => (
                &[22, 28, 1, 4],
                &[3, 9, 31],
                SongFabricWeave::LacquerLeather,
            ),
            SongSocialClass::Merchant | SongSocialClass::Performer => (
                &[3, 23, 13, 12, 29],
                &[31, 11, 21, 18],
                SongFabricWeave::SongJinBrocade,
            ),
            SongSocialClass::Artisan | SongSocialClass::Peasant => (
                &[5, 4, 19, 16, 17],
                &[14, 7, 10, 18],
                SongFabricWeave::MonasticWool,
            ),
        };
    let primary_idx = primary_pool[(sel_p as usize) % primary_pool.len()];
    let primary_pigment = SONG_PIGMENT_PALETTE_32[primary_idx as usize];
    let trim_pigment = pick_distinct_pigment(primary_idx, trim_pool, sel_t);
    let regional_accent = regional_accent_pigment(dna.region_id);
    SeasonalAttirePalette {
        primary_pigment,
        trim_pigment,
        regional_accent,
        fabric_weave: weave,
        mantle_tint_bps: 7_600,
        sheen_bps: weave.sheen_bps(),
        roughness_bps: weave.roughness_bps(),
    }
}

/// Deterministically derives an airy summer silk-gauze / ramie-linen palette (`蝉翼暑纱`, `VAR-4`)
/// from a citizen's `ResidentDNA` social class, identity hash, and region accent (`0` floats).
pub const fn summer_gauze_palette(dna: &ResidentDNA) -> SeasonalAttirePalette {
    let sel_p = dna.dna_hash.rotate_right(11) ^ (dna.citizen_id as u64).wrapping_mul(0x517C_C1B7);
    let sel_t = dna.dna_hash.rotate_right(29) ^ (dna.region_id as u64);
    let (primary_pool, trim_pool, weave): (&[u8], &[u8], SongFabricWeave) =
        match SongSocialClass::from_u8(dna.social_class) {
            SongSocialClass::Monk => (&[18, 14, 27], &[10, 5, 6], SongFabricWeave::RamieLinen),
            SongSocialClass::Noble | SongSocialClass::Scholar | SongSocialClass::Performer => (
                &[0, 2, 18, 8, 15, 27],
                &[6, 24, 20, 30, 11],
                SongFabricWeave::RawSilkLing,
            ),
            SongSocialClass::Merchant => (
                &[0, 18, 2, 27, 24],
                &[20, 30, 1, 11],
                SongFabricWeave::RawSilkLing,
            ),
            SongSocialClass::Constable | SongSocialClass::Artisan | SongSocialClass::Peasant => (
                &[18, 27, 0, 14, 30],
                &[1, 20, 6, 10],
                SongFabricWeave::RamieLinen,
            ),
        };
    let primary_idx = primary_pool[(sel_p as usize) % primary_pool.len()];
    let primary_pigment = SONG_PIGMENT_PALETTE_32[primary_idx as usize];
    let trim_pigment = pick_distinct_pigment(primary_idx, trim_pool, sel_t);
    let regional_accent = regional_accent_pigment(dna.region_id);
    SeasonalAttirePalette {
        primary_pigment,
        trim_pigment,
        regional_accent,
        fabric_weave: weave,
        mantle_tint_bps: 6_800,
        sheen_bps: weave.sheen_bps(),
        roughness_bps: weave.roughness_bps(),
    }
}

/// Deterministically derives a durable utilitarian Song work-tunic palette (`青布短打工衣`, `VAR-4`)
/// from a citizen's `ResidentDNA` social class, identity hash, and region accent (`0` floats).
pub const fn work_tunic_palette(dna: &ResidentDNA) -> SeasonalAttirePalette {
    let sel_p = dna.dna_hash.rotate_right(23) ^ (dna.citizen_id as u64).wrapping_mul(0xA24B_AED5);
    let sel_t = dna.dna_hash.rotate_right(41) ^ (dna.region_id as u64);
    let (primary_pool, trim_pool, weave): (&[u8], &[u8], SongFabricWeave) =
        match SongSocialClass::from_u8(dna.social_class) {
            SongSocialClass::Constable => {
                (&[1, 22, 4, 10], &[14, 18, 3], SongFabricWeave::OiledCotton)
            }
            SongSocialClass::Artisan => (
                &[1, 10, 5, 19, 22],
                &[14, 18, 7, 27],
                SongFabricWeave::OiledCotton,
            ),
            SongSocialClass::Monk => (&[5, 10, 14], &[18, 17, 16], SongFabricWeave::HempHomespun),
            _ => (
                &[1, 10, 14, 5, 16, 22],
                &[18, 14, 17, 7, 27],
                SongFabricWeave::HempHomespun,
            ),
        };
    let primary_idx = primary_pool[(sel_p as usize) % primary_pool.len()];
    let primary_pigment = SONG_PIGMENT_PALETTE_32[primary_idx as usize];
    let trim_pigment = pick_distinct_pigment(primary_idx, trim_pool, sel_t);
    let regional_accent = regional_accent_pigment(dna.region_id);
    SeasonalAttirePalette {
        primary_pigment,
        trim_pigment,
        regional_accent,
        fabric_weave: weave,
        mantle_tint_bps: 7_200,
        sheen_bps: weave.sheen_bps(),
        roughness_bps: weave.roughness_bps(),
    }
}

/// 24 canonical ARKit/Song FACS channel names.
pub const FACS_24_CHANNEL_NAMES: [&str; FACS_24_CHANNEL_COUNT] = [
    "EyeBlinkLeft",
    "EyeBlinkRight",
    "EyeWideLeft",
    "EyeWideRight",
    "EyeSquintLeft",
    "EyeSquintRight",
    "EyeLookInOut",
    "EyeLookUpDown",
    "BrowInnerUp",
    "BrowOuterUpLeft",
    "BrowOuterUpRight",
    "BrowDownLeft",
    "BrowDownRight",
    "CheekSquintLeft",
    "CheekSquintRight",
    "NoseSneer",
    "JawOpen",
    "MouthSmileLeft",
    "MouthSmileRight",
    "MouthFrownLeft",
    "MouthFrownRight",
    "MouthPucker",
    "MouthStretch",
    "MouthDimpleAsym",
];

/// High-level expressive mood state driving 24-channel FACS targets in integer bps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FacsMood {
    Serene = 0,
    Joyful = 1,
    Focused = 2,
    Fierce = 3,
    Melancholy = 4,
    Awe = 5,
}

impl FacsMood {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 6 {
            0 => Self::Serene,
            1 => Self::Joyful,
            2 => Self::Focused,
            3 => Self::Fierce,
            4 => Self::Melancholy,
            _ => Self::Awe,
        }
    }
}

/// Pure-integer 24-channel FACS morph target vector (`0..=10_000` bps per channel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facs24Targets {
    pub weights_bps: [u16; FACS_24_CHANNEL_COUNT],
}

impl Default for Facs24Targets {
    fn default() -> Self {
        Self {
            weights_bps: [0u16; FACS_24_CHANNEL_COUNT],
        }
    }
}

impl Facs24Targets {
    /// Projects the full 24-channel FACS state onto the legacy 10-channel HM08 target layout:
    /// `[Blink, Smile, TalkOpen, BrowRaise, BrowFurrow, MouthPucker, FrownSad, SneerAngry, SmirkAsym, WideAwe]`.
    pub const fn to_hm08_10_bps(&self) -> [u16; 10] {
        let blink = ((self.weights_bps[0] as u32 + self.weights_bps[1] as u32) / 2) as u16;
        let smile = ((self.weights_bps[17] as u32 + self.weights_bps[18] as u32) / 2) as u16;
        let talk_open = self.weights_bps[16];
        let brow_raise = ((self.weights_bps[8] as u32
            + self.weights_bps[9] as u32
            + self.weights_bps[10] as u32)
            / 3) as u16;
        let brow_furrow = ((self.weights_bps[11] as u32 + self.weights_bps[12] as u32) / 2) as u16;
        let mouth_pucker = self.weights_bps[21];
        let frown_sad = ((self.weights_bps[19] as u32 + self.weights_bps[20] as u32) / 2) as u16;
        let sneer_angry = self.weights_bps[15];
        let smirk_asym = self.weights_bps[23];
        let wide_awe = ((self.weights_bps[2] as u32 + self.weights_bps[3] as u32) / 2) as u16;
        [
            blink,
            smile,
            talk_open,
            brow_raise,
            brow_furrow,
            mouth_pucker,
            frown_sad,
            sneer_angry,
            smirk_asym,
            wide_awe,
        ]
    }
}

/// Functional anatomical group inside the 72-joint Song skeletal rig.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SongJointGroup {
    CoreSpine = 0,
    CraniofacialEyeJawBrow = 1,
    Arms = 2,
    FingersLeft = 3,
    FingersRight = 4,
    LegsFeet = 5,
    SongGarmentHair = 6,
}

/// Static schema entry for one joint in the 72-joint Northern Song rig.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongJointSpec {
    pub index: u8,
    pub parent: i8,
    pub name: &'static str,
    pub group: SongJointGroup,
}

/// Authoritative 72-joint Northern Song skeletal hierarchy (7 Core/Spine + 9 Eye/Jaw/Brow +
/// 10 Arms + 30 Articulated 10-Finger Phalanges + 10 Legs/Feet + 6 Song Garment/Hair Secondary = 72).
pub const SONG_RIG_72_SCHEMA: [SongJointSpec; SONG_RIG_72_JOINT_COUNT] = [
    // Core & Spine (0..7)
    SongJointSpec {
        index: 0,
        parent: -1,
        name: "Root",
        group: SongJointGroup::CoreSpine,
    },
    SongJointSpec {
        index: 1,
        parent: 0,
        name: "Pelvis",
        group: SongJointGroup::CoreSpine,
    },
    SongJointSpec {
        index: 2,
        parent: 1,
        name: "Spine01",
        group: SongJointGroup::CoreSpine,
    },
    SongJointSpec {
        index: 3,
        parent: 2,
        name: "Spine02",
        group: SongJointGroup::CoreSpine,
    },
    SongJointSpec {
        index: 4,
        parent: 3,
        name: "Spine03",
        group: SongJointGroup::CoreSpine,
    },
    SongJointSpec {
        index: 5,
        parent: 4,
        name: "Neck01",
        group: SongJointGroup::CoreSpine,
    },
    SongJointSpec {
        index: 6,
        parent: 5,
        name: "Head",
        group: SongJointGroup::CoreSpine,
    },
    // Craniofacial: Jaw, Dual Eye Gaze, Eyelids, 4 Brow Joints (7..16)
    SongJointSpec {
        index: 7,
        parent: 6,
        name: "Jaw",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 8,
        parent: 6,
        name: "EyeL",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 9,
        parent: 6,
        name: "EyeR",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 10,
        parent: 6,
        name: "EyelidL",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 11,
        parent: 6,
        name: "EyelidR",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 12,
        parent: 6,
        name: "BrowInnerL",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 13,
        parent: 6,
        name: "BrowInnerR",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 14,
        parent: 6,
        name: "BrowOuterL",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    SongJointSpec {
        index: 15,
        parent: 6,
        name: "BrowOuterR",
        group: SongJointGroup::CraniofacialEyeJawBrow,
    },
    // Arms (16..26)
    SongJointSpec {
        index: 16,
        parent: 4,
        name: "ClavicleL",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 17,
        parent: 16,
        name: "UpperArmL",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 18,
        parent: 17,
        name: "ForearmL",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 19,
        parent: 18,
        name: "WristTwistL",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 20,
        parent: 19,
        name: "HandL",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 21,
        parent: 4,
        name: "ClavicleR",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 22,
        parent: 21,
        name: "UpperArmR",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 23,
        parent: 22,
        name: "ForearmR",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 24,
        parent: 23,
        name: "WristTwistR",
        group: SongJointGroup::Arms,
    },
    SongJointSpec {
        index: 25,
        parent: 24,
        name: "HandR",
        group: SongJointGroup::Arms,
    },
    // Left 5 Fingers × 3 Phalanges (26..41)
    SongJointSpec {
        index: 26,
        parent: 20,
        name: "Thumb01L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 27,
        parent: 26,
        name: "Thumb02L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 28,
        parent: 27,
        name: "Thumb03L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 29,
        parent: 20,
        name: "Index01L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 30,
        parent: 29,
        name: "Index02L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 31,
        parent: 30,
        name: "Index03L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 32,
        parent: 20,
        name: "Middle01L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 33,
        parent: 32,
        name: "Middle02L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 34,
        parent: 33,
        name: "Middle03L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 35,
        parent: 20,
        name: "Ring01L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 36,
        parent: 35,
        name: "Ring02L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 37,
        parent: 36,
        name: "Ring03L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 38,
        parent: 20,
        name: "Pinky01L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 39,
        parent: 38,
        name: "Pinky02L",
        group: SongJointGroup::FingersLeft,
    },
    SongJointSpec {
        index: 40,
        parent: 39,
        name: "Pinky03L",
        group: SongJointGroup::FingersLeft,
    },
    // Right 5 Fingers × 3 Phalanges (41..56)
    SongJointSpec {
        index: 41,
        parent: 25,
        name: "Thumb01R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 42,
        parent: 41,
        name: "Thumb02R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 43,
        parent: 42,
        name: "Thumb03R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 44,
        parent: 25,
        name: "Index01R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 45,
        parent: 44,
        name: "Index02R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 46,
        parent: 45,
        name: "Index03R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 47,
        parent: 25,
        name: "Middle01R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 48,
        parent: 47,
        name: "Middle02R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 49,
        parent: 48,
        name: "Middle03R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 50,
        parent: 25,
        name: "Ring01R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 51,
        parent: 50,
        name: "Ring02R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 52,
        parent: 51,
        name: "Ring03R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 53,
        parent: 25,
        name: "Pinky01R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 54,
        parent: 53,
        name: "Pinky02R",
        group: SongJointGroup::FingersRight,
    },
    SongJointSpec {
        index: 55,
        parent: 54,
        name: "Pinky03R",
        group: SongJointGroup::FingersRight,
    },
    // Legs & Feet (56..66)
    SongJointSpec {
        index: 56,
        parent: 1,
        name: "ThighL",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 57,
        parent: 56,
        name: "ShinL",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 58,
        parent: 57,
        name: "AnkleL",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 59,
        parent: 58,
        name: "FootBallL",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 60,
        parent: 59,
        name: "ToeTipL",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 61,
        parent: 1,
        name: "ThighR",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 62,
        parent: 61,
        name: "ShinR",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 63,
        parent: 62,
        name: "AnkleR",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 64,
        parent: 63,
        name: "FootBallR",
        group: SongJointGroup::LegsFeet,
    },
    SongJointSpec {
        index: 65,
        parent: 64,
        name: "ToeTipR",
        group: SongJointGroup::LegsFeet,
    },
    // Song Garment & Hair Secondary Bones (66..72)
    SongJointSpec {
        index: 66,
        parent: 18,
        name: "SleeveDrapeL",
        group: SongJointGroup::SongGarmentHair,
    },
    SongJointSpec {
        index: 67,
        parent: 23,
        name: "SleeveDrapeR",
        group: SongJointGroup::SongGarmentHair,
    },
    SongJointSpec {
        index: 68,
        parent: 1,
        name: "RobeHemFront",
        group: SongJointGroup::SongGarmentHair,
    },
    SongJointSpec {
        index: 69,
        parent: 1,
        name: "RobeHemBack",
        group: SongJointGroup::SongGarmentHair,
    },
    SongJointSpec {
        index: 70,
        parent: 1,
        name: "SashTail",
        group: SongJointGroup::SongGarmentHair,
    },
    SongJointSpec {
        index: 71,
        parent: 6,
        name: "TopknotHair",
        group: SongJointGroup::SongGarmentHair,
    },
];

/// Per-citizen 72-joint Song skeletal rig descriptor computed deterministically in integer millimeters & bps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SongRig72Descriptor {
    pub joint_count: u8,
    pub height_mm: u16,
    pub pelvis_height_mm: u16,
    pub thigh_len_mm: u16,
    pub shin_len_mm: u16,
    pub upper_arm_len_mm: u16,
    pub forearm_len_mm: u16,
    pub shoulder_half_span_mm: u16,
    /// Rest curl targets (`0..=10_000` bps) for all 10 fingers (`[L_Thumb..L_Pinky, R_Thumb..R_Pinky]`).
    pub finger_curl_bps: [u16; 10],
    /// Dual eye horizontal VOR gaze rest offset in bps (`[EyeL, EyeR]`).
    pub eye_gaze_yaw_bps: [i16; 2],
    /// Dual eye vertical gaze rest offset in bps (`[EyeL, EyeR]`).
    pub eye_gaze_pitch_bps: [i16; 2],
    /// Jaw neutral opening clearance in bps (`0..=1_500`).
    pub jaw_rest_open_bps: u16,
    /// Four brow joint rest pitch cues in bps (`[BrowInnerL, BrowInnerR, BrowOuterL, BrowOuterR]`).
    pub brow_rest_pitch_bps: [i16; 4],
    /// Thoracic spine kyphosis / posture cue in bps.
    pub spine_kyphosis_bps: i16,
    /// Bit-exact BLAKE3 digest of this 72-joint anatomical rig.
    pub rig_hash: StateHash,
}

impl ResidentDNA {
    /// Deterministically derives an exact 64-byte `ResidentDNA` from world seed, citizen identity,
    /// Song region, social class, gender presentation, and chronological age (`8..=95`).
    pub fn derive(
        seed: u64,
        citizen_id: u32,
        region_id: u8,
        social_class: SongSocialClass,
        gender: GenderPresentation,
        age_years: u8,
    ) -> Self {
        let clamped_age = age_years.clamp(8, 95);
        let region = region_id % SONG_REGION_COUNT;

        // Domain-separated BLAKE3 stream keyed by `RngStreamId::AgentVariation` (zero global RNG!)
        let mut hasher = Hasher::new();
        hasher.update(b"jianghu.chargen_v2.resident_dna:");
        hasher.update(RngStreamId::AgentVariation.tag().as_bytes());
        hasher.update(&seed.to_le_bytes());
        hasher.update(&citizen_id.to_le_bytes());
        hasher.update(&[region, social_class as u8, gender as u8, clamped_age]);
        let mut xof = hasher.finalize_xof();
        let mut raw = [0u8; 64];
        xof.fill(&mut raw);

        let dna_hash = u64::from_le_bytes([
            raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
        ]);
        let u_u16 = |idx: usize| -> u16 { u16::from_le_bytes([raw[idx], raw[idx + 1]]) };

        // 1. Somatotype (pure integer mm & bps, grounded in Northern Song anthropometry around AR7 1,720 mm)
        let base_height_mm: i32 = match gender {
            GenderPresentation::Feminine => 1_625,
            GenderPresentation::Masculine => 1_745,
            GenderPresentation::Androgynous => 1_685,
        };
        let cohort = AgeCohort::from_age_years(clamped_age);
        let age_height_delta: i32 = match cohort {
            AgeCohort::Youth => -130 + i32::from(clamped_age.saturating_sub(8)) * 12,
            AgeCohort::YoungAdult => 8,
            AgeCohort::PrimeAdult => 0,
            AgeCohort::Mature => -18,
            AgeCohort::Elder => -46 - i32::from(clamped_age.saturating_sub(65)) / 2,
        };
        let class_height_delta: i32 = match social_class {
            SongSocialClass::Constable => 34,
            SongSocialClass::Noble => 18,
            SongSocialClass::Scholar => 10,
            SongSocialClass::Peasant => -10,
            _ => 0,
        };
        // Northern frontier/mountain circuits trend slightly taller; Jiangnan/Lingnan subtly finer
        let regional_height_delta: i32 = ((i32::from(region) % 7) - 3) * 8;
        // Centered triangular distribution in [-95, +95] mm via sum of two uniform bytes
        let jitter_height = ((i32::from(raw[8]) + i32::from(raw[9])) * 190) / 510 - 95;
        let height_mm = (base_height_mm
            + age_height_delta
            + class_height_delta
            + regional_height_delta
            + jitter_height)
            .clamp(1_460, 1_960) as u16;

        let shoulder_base: i32 = match gender {
            GenderPresentation::Feminine => 9_450,
            GenderPresentation::Masculine => 10_350,
            GenderPresentation::Androgynous => 9_900,
        } + match social_class {
            SongSocialClass::Constable => 520,
            SongSocialClass::Artisan | SongSocialClass::Peasant => 260,
            SongSocialClass::Scholar => -180,
            _ => 0,
        };
        let shoulder_jitter = (i32::from(u_u16(10) % 2_001)) - 1_000;
        let shoulder_bps = (shoulder_base + shoulder_jitter).clamp(8_200, 12_200) as u16;

        let waist_base: i32 = match cohort {
            AgeCohort::Youth => 9_000,
            AgeCohort::YoungAdult => 9_600,
            AgeCohort::PrimeAdult => 10_150,
            AgeCohort::Mature => 10_550,
            AgeCohort::Elder => 10_250,
        } + match social_class {
            SongSocialClass::Merchant | SongSocialClass::Noble => 420,
            SongSocialClass::Monk => -320,
            _ => 0,
        };
        let waist_jitter = (i32::from(u_u16(12) % 2_401)) - 1_200;
        let waist_bps = (waist_base + waist_jitter).clamp(8_000, 12_500) as u16;

        let limb_ratio_bps = (9_400 + i32::from(u_u16(14) % 1_601)).clamp(9_000, 11_200) as u16;

        // 2. 8-axis quantized craniofacial PCA weights (`-127..=127`) with gentle regional heritage drift
        let mut face_pca = [0i8; 8];
        for (axis, slot) in face_pca.iter_mut().enumerate() {
            let regional_bias =
                (((i32::from(region).wrapping_mul(17 + axis as i32 * 7)) % 25) - 12) * 2;
            let raw_signed = i32::from(raw[16 + axis] as i8);
            let combined = (raw_signed * 3) / 4 + regional_bias;
            *slot = combined.clamp(-127, 127) as i8;
        }

        // 3. Monotonic Age Cohort + Posture Stoop + Wrinkle + Hair Greying Cues
        let age_excess_over_25 = i32::from(clamped_age.saturating_sub(25));
        let weather_exposure: i32 = match social_class {
            SongSocialClass::Peasant | SongSocialClass::Constable => 18,
            SongSocialClass::Artisan | SongSocialClass::Merchant => 10,
            _ => 0,
        };
        let wrinkle_depth_u8 = if clamped_age < 24 {
            raw[24] % 12
        } else {
            ((age_excess_over_25 * 340) / 100 + weather_exposure + i32::from(raw[24] % 16))
                .clamp(0, 255) as u8
        };
        let hair_grey_u8 = if clamped_age < 35 {
            raw[25] % 6
        } else {
            ((i32::from(clamped_age - 35) * 410) / 100 + i32::from(raw[25] % 18)).clamp(0, 255)
                as u8
        };
        let poise_bias: i32 = match social_class {
            SongSocialClass::Constable | SongSocialClass::Noble => -220,
            SongSocialClass::Scholar => -80,
            SongSocialClass::Peasant => 140,
            _ => 0,
        };
        let age_stoop: i32 = match cohort {
            AgeCohort::Youth => -120,
            AgeCohort::YoungAdult => -40,
            AgeCohort::PrimeAdult => 80,
            AgeCohort::Mature => 420 + i32::from(clamped_age - 50) * 20,
            AgeCohort::Elder => 900 + i32::from(clamped_age - 65) * 28,
        };
        let stoop_jitter = (i32::from(raw[26] as i8) * 160) / 128;
        let posture_stoop_bps = (age_stoop + poise_bias + stoop_jitter).clamp(-600, 1_800) as i16;

        let skin_tone_idx = ((u16::from(raw[27]) + u16::from(region) * 3) % 32) as u8;
        let eye_iris_idx = raw[28] % 16;
        let hair_style_id = if social_class == SongSocialClass::Monk {
            // Monastic tonsure / Daoist topknot pool (40..48)
            40 + (raw[29] % 8)
        } else {
            raw[29] % 40
        };
        let facial_hair_id = match gender {
            GenderPresentation::Feminine => raw[30] % 4, // Brow & hairline ornament styles only
            _ => {
                if clamped_age < 22 {
                    raw[30] % 3
                } else {
                    raw[30] % 16
                }
            }
        };

        // 4. Modular Song Wardrobe Slots (culturally coherent yet high-entropy across all 132+ citizens!)
        let outer_robe = match social_class {
            SongSocialClass::Monk => {
                let pool = [9u8, 4, 3, 1];
                pool[(raw[31] as usize) % pool.len()]
            }
            SongSocialClass::Constable => {
                let pool = [7u8, 8, 1, 15, 4, 12];
                pool[(raw[31] as usize) % pool.len()]
            }
            _ => raw[31] % 16,
        };
        let inner_collar = raw[32] % 8;
        let sash_style = raw[33] % 8;
        let headgear = match social_class {
            SongSocialClass::Monk => {
                let pool = [9u8, 8, 3, 0];
                pool[(raw[34] as usize) % pool.len()]
            }
            _ => raw[34] % 16,
        };
        let footwear_class: u8 = match social_class {
            SongSocialClass::Scholar | SongSocialClass::Noble => {
                if raw[35].is_multiple_of(3) {
                    SongFootwearArch::EmbroideredCourtShoe as u8
                } else {
                    SongFootwearArch::SilkCloudSlipper as u8
                }
            }
            SongSocialClass::Constable => {
                if raw[35].is_multiple_of(3) {
                    SongFootwearArch::HeavyIronWarBoot as u8
                } else {
                    SongFootwearArch::OfficialLeatherBoot as u8
                }
            }
            SongSocialClass::Peasant | SongSocialClass::Monk => {
                if raw[35].is_multiple_of(4) {
                    SongFootwearArch::SilkCloudSlipper as u8
                } else {
                    SongFootwearArch::WovenStrawSandal as u8
                }
            }
            _ => raw[35] % (SongFootwearArch::COUNT as u8),
        };
        let footwear_trim = (raw[36] & 0x07) << 3;
        let footwear = (footwear_class & 0x07) | footwear_trim;

        let primary_pigment = raw[37] % 32;
        // Guarantee contrasting trim pigment (`!= primary_pigment`)
        let trim_offset = 1 + (raw[38] % 31);
        let trim_pigment = (primary_pigment + trim_offset) % 32;
        let fabric_weave = match social_class {
            SongSocialClass::Noble | SongSocialClass::Performer => {
                [0u8, 1, 2, 0][(raw[39] as usize) % 4]
            }
            SongSocialClass::Constable => [5u8, 6, 4, 2][(raw[39] as usize) % 4],
            SongSocialClass::Monk => [7u8, 3, 2, 7][(raw[39] as usize) % 4],
            _ => raw[39] % (SongFabricWeave::COUNT as u8),
        };

        // 5. Compact 24-ch FACS neutral bias + dual eye/jaw/brow + 10-finger curl seeds
        let mut facs_neutral_bias = [0i8; 6];
        for (i, slot) in facs_neutral_bias.iter_mut().enumerate() {
            *slot = raw[40 + i] as i8;
        }
        let mut gaze_jaw_brow_bias = [0i8; 4];
        for (i, slot) in gaze_jaw_brow_bias.iter_mut().enumerate() {
            *slot = raw[46 + i] as i8;
        }
        let finger_curl_bias = [raw[50], raw[51]];

        let mut rig_profile_flags =
            RIG_FLAG_72_JOINT_ENABLED | RIG_FLAG_FACS_24_ENABLED | RIG_FLAG_MODULAR_WARDROBE;
        if raw[52] < 28 {
            rig_profile_flags |= RIG_FLAG_LEFT_HANDED;
        }
        if raw[53] < 110 {
            rig_profile_flags |= RIG_FLAG_WEATHER_CLOAK_READY;
        }
        if social_class == SongSocialClass::Scholar && clamped_age >= 42 && raw[54] < 96 {
            rig_profile_flags |= RIG_FLAG_SCHOLAR_SPECTACLES;
        }
        if matches!(
            social_class,
            SongSocialClass::Constable | SongSocialClass::Monk
        ) || raw[55] < 48
        {
            rig_profile_flags |= RIG_FLAG_MARTIAL_BEARING;
        }

        // Natural gait cadence in bps (slows gently for elders, brisker for young adults)
        let cadence_base: i32 = match cohort {
            AgeCohort::Youth => 10_450,
            AgeCohort::YoungAdult => 10_350,
            AgeCohort::PrimeAdult => 10_000,
            AgeCohort::Mature => 9_650,
            AgeCohort::Elder => 8_950,
        };
        let cadence_jitter = (i32::from(u_u16(56) % 1_401)) - 700;
        let gait_cadence_bps = (cadence_base + cadence_jitter).clamp(8_200, 11_800) as u16;

        Self {
            dna_hash,
            citizen_id,
            region_id: region,
            social_class: social_class as u8,
            gender: gender as u8,
            age_years: clamped_age,
            height_mm,
            shoulder_bps,
            waist_bps,
            limb_ratio_bps,
            face_pca,
            posture_stoop_bps,
            wrinkle_depth_u8,
            hair_grey_u8,
            skin_tone_idx,
            eye_iris_idx,
            hair_style_id,
            facial_hair_id,
            outer_robe,
            inner_collar,
            sash_style,
            headgear,
            footwear,
            primary_pigment,
            trim_pigment,
            fabric_weave,
            facs_neutral_bias,
            gaze_jaw_brow_bias,
            finger_curl_bias,
            rig_profile_flags,
            gait_cadence_bps,
        }
    }

    /// Convenience constructor accepting raw integer discriminants.
    #[inline]
    pub fn derive_raw(
        seed: u64,
        citizen_id: u32,
        region_id: u8,
        social_class_raw: u8,
        gender_raw: u8,
        age_years: u8,
    ) -> Self {
        Self::derive(
            seed,
            citizen_id,
            region_id,
            SongSocialClass::from_u8(social_class_raw),
            GenderPresentation::from_u8(gender_raw),
            age_years,
        )
    }

    #[inline]
    pub const fn social_class_enum(&self) -> SongSocialClass {
        SongSocialClass::from_u8(self.social_class)
    }

    #[inline]
    pub const fn gender_enum(&self) -> GenderPresentation {
        GenderPresentation::from_u8(self.gender)
    }

    #[inline]
    pub const fn age_cohort(&self) -> AgeCohort {
        AgeCohort::from_age_years(self.age_years)
    }

    #[inline]
    pub const fn footwear_arch(&self) -> SongFootwearArch {
        SongFootwearArch::from_u8(self.footwear & 0x07)
    }

    /// Serializes all 64 fields in canonical little-endian order (zero padding ambiguity).
    pub fn to_le_bytes(&self) -> [u8; RESIDENT_DNA_BYTES] {
        let mut out = [0u8; RESIDENT_DNA_BYTES];
        out[0..8].copy_from_slice(&self.dna_hash.to_le_bytes());
        out[8..12].copy_from_slice(&self.citizen_id.to_le_bytes());
        out[12] = self.region_id;
        out[13] = self.social_class;
        out[14] = self.gender;
        out[15] = self.age_years;
        out[16..18].copy_from_slice(&self.height_mm.to_le_bytes());
        out[18..20].copy_from_slice(&self.shoulder_bps.to_le_bytes());
        out[20..22].copy_from_slice(&self.waist_bps.to_le_bytes());
        out[22..24].copy_from_slice(&self.limb_ratio_bps.to_le_bytes());
        for (dst, &v) in out[24..32].iter_mut().zip(self.face_pca.iter()) {
            *dst = v as u8;
        }
        out[32..34].copy_from_slice(&self.posture_stoop_bps.to_le_bytes());
        out[34] = self.wrinkle_depth_u8;
        out[35] = self.hair_grey_u8;
        out[36] = self.skin_tone_idx;
        out[37] = self.eye_iris_idx;
        out[38] = self.hair_style_id;
        out[39] = self.facial_hair_id;
        out[40] = self.outer_robe;
        out[41] = self.inner_collar;
        out[42] = self.sash_style;
        out[43] = self.headgear;
        out[44] = self.footwear;
        out[45] = self.primary_pigment;
        out[46] = self.trim_pigment;
        out[47] = self.fabric_weave;
        for (dst, &v) in out[48..54].iter_mut().zip(self.facs_neutral_bias.iter()) {
            *dst = v as u8;
        }
        for (dst, &v) in out[54..58].iter_mut().zip(self.gaze_jaw_brow_bias.iter()) {
            *dst = v as u8;
        }
        out[58] = self.finger_curl_bias[0];
        out[59] = self.finger_curl_bias[1];
        out[60..62].copy_from_slice(&self.rig_profile_flags.to_le_bytes());
        out[62..64].copy_from_slice(&self.gait_cadence_bps.to_le_bytes());
        out
    }

    /// Writes canonical 64-byte DNA state into a `StateHasher`.
    #[inline]
    pub fn write_hash(&self, hasher: &mut StateHasher) {
        hasher.bytes(&self.to_le_bytes());
    }

    /// Expands the modular Northern Song wardrobe descriptor deterministically from this DNA.
    pub fn wardrobe_descriptor(&self) -> SongWardrobeDescriptor {
        let footwear_arch = self.footwear_arch();
        let footwear_trim_variant = (self.footwear >> 3) & 0x07;
        let primary_pigment = SONG_PIGMENT_PALETTE_32[(self.primary_pigment as usize) % 32];
        let trim_pigment = SONG_PIGMENT_PALETTE_32[(self.trim_pigment as usize) % 32];
        let fabric_weave = SongFabricWeave::from_u8(self.fabric_weave);
        let ktx2_atlas_layer = (self.fabric_weave % 8) * 4 + (self.outer_robe % 4);

        let wardrobe_signature = u64::from(self.outer_robe)
            | (u64::from(self.inner_collar) << 8)
            | (u64::from(self.sash_style) << 16)
            | (u64::from(self.headgear) << 24)
            | (u64::from(self.footwear) << 32)
            | (u64::from(self.primary_pigment) << 40)
            | (u64::from(self.trim_pigment) << 48)
            | (u64::from(self.fabric_weave) << 56);

        SongWardrobeDescriptor {
            outer_robe_id: self.outer_robe % 16,
            inner_collar_id: self.inner_collar % 8,
            sash_style_id: self.sash_style % 8,
            headgear_id: self.headgear % 16,
            footwear_arch,
            footwear_trim_variant,
            primary_pigment,
            trim_pigment,
            fabric_weave,
            ktx2_atlas_layer,
            wardrobe_signature,
        }
    }

    /// Deterministically derives this citizen's warm winter cloak palette (`寒氅`, `VAR-4`).
    #[inline]
    pub const fn winter_cloak_palette(&self) -> SeasonalAttirePalette {
        winter_cloak_palette(self)
    }

    /// Deterministically derives this citizen's airy summer silk-gauze palette (`蝉翼暑纱`, `VAR-4`).
    #[inline]
    pub const fn summer_gauze_palette(&self) -> SeasonalAttirePalette {
        summer_gauze_palette(self)
    }

    /// Deterministically derives this citizen's utilitarian Song work-tunic palette (`青布短打工衣`, `VAR-4`).
    #[inline]
    pub const fn work_tunic_palette(&self) -> SeasonalAttirePalette {
        work_tunic_palette(self)
    }

    /// Resolves this citizen's regional Song accent dye (`SONG_PIGMENT_PALETTE_32`).
    #[inline]
    pub const fn regional_accent_pigment(&self) -> SongPigmentSpec {
        regional_accent_pigment(self.region_id)
    }

    /// Expands the complete 72-joint Northern Song skeletal rig descriptor (including 10-finger
    /// curl targets, dual eye gaze offsets, jaw/brow cues, and anthropometric limb lengths in mm).
    pub fn rig_72_descriptor(&self) -> SongRig72Descriptor {
        let h = u64::from(self.height_mm);
        let limb = u64::from(self.limb_ratio_bps);
        let shoulder = u64::from(self.shoulder_bps);

        // Classic anatomical proportions scaled by height_mm & limb_ratio_bps (integer mm)
        let pelvis_height_mm = ((h * 523 * limb) / 10_000_000) as u16;
        let thigh_len_mm = ((h * 250 * limb) / 10_000_000) as u16;
        let shin_len_mm = ((h * 244 * limb) / 10_000_000) as u16;
        let upper_arm_len_mm = ((h * 174 * limb) / 10_000_000) as u16;
        let forearm_len_mm = ((h * 157 * limb) / 10_000_000) as u16;
        let shoulder_half_span_mm = ((h * 105 * shoulder) / 10_000_000) as u16;

        // 10-finger anatomical rest curl cascade (thumb lightest -> pinky deepest natural cascade)
        let mut finger_curl_bps = [0u16; 10];
        let base_cascade: [u16; 5] = [1_200, 2_100, 2_700, 3_300, 3_900];
        for hand in 0..2usize {
            let hand_seed = u64::from(self.finger_curl_bias[hand])
                ^ (self.dna_hash.wrapping_shr((hand * 16) as u32));
            for (f, &base_c) in base_cascade.iter().enumerate() {
                let jitter = (mix_u64(hand_seed.wrapping_add(f as u64 * 97)) % 1_200) as u16;
                let elder_stiff = u16::from(self.age_years.saturating_sub(50)) * 22;
                finger_curl_bps[hand * 5 + f] = (base_c + jitter + elder_stiff).min(8_500);
            }
        }

        // Dual eye VOR gaze & convergence bias (EyeL / EyeR)
        let gaze_yaw_base = i32::from(self.gaze_jaw_brow_bias[0]) * 6;
        let convergence = (i32::from(self.gaze_jaw_brow_bias[1]).abs() * 2).min(240);
        let eye_gaze_yaw_bps = [
            (gaze_yaw_base + convergence).clamp(-1_200, 1_200) as i16,
            (gaze_yaw_base - convergence).clamp(-1_200, 1_200) as i16,
        ];
        let gaze_pitch = (i32::from(self.gaze_jaw_brow_bias[1]) * 5).clamp(-900, 900) as i16;
        let eye_gaze_pitch_bps = [gaze_pitch, gaze_pitch];

        let jaw_rest_open_bps = ((i32::from(self.gaze_jaw_brow_bias[2]) + 128) * 3).min(900) as u16;
        let brow_base = i32::from(self.gaze_jaw_brow_bias[3]) * 8;
        let brow_asym = i32::from(self.facs_neutral_bias[5]) * 3;
        let brow_rest_pitch_bps = [
            (brow_base + brow_asym).clamp(-1_500, 1_500) as i16,
            (brow_base - brow_asym).clamp(-1_500, 1_500) as i16,
            ((brow_base * 8) / 10 + brow_asym).clamp(-1_500, 1_500) as i16,
            ((brow_base * 8) / 10 - brow_asym).clamp(-1_500, 1_500) as i16,
        ];

        let mut hb = StateHash::builder();
        hb.u8(SONG_RIG_72_JOINT_COUNT as u8)
            .u32(u32::from(self.height_mm))
            .u32(u32::from(pelvis_height_mm))
            .u32(u32::from(thigh_len_mm))
            .u32(u32::from(shin_len_mm))
            .u32(u32::from(upper_arm_len_mm))
            .u32(u32::from(forearm_len_mm))
            .u32(u32::from(shoulder_half_span_mm))
            .i16(self.posture_stoop_bps);
        for c in finger_curl_bps {
            hb.u32(u32::from(c));
        }
        for y in eye_gaze_yaw_bps {
            hb.i16(y);
        }
        for p in eye_gaze_pitch_bps {
            hb.i16(p);
        }
        hb.u32(u32::from(jaw_rest_open_bps));
        for b in brow_rest_pitch_bps {
            hb.i16(b);
        }

        SongRig72Descriptor {
            joint_count: SONG_RIG_72_JOINT_COUNT as u8,
            height_mm: self.height_mm,
            pelvis_height_mm,
            thigh_len_mm,
            shin_len_mm,
            upper_arm_len_mm,
            forearm_len_mm,
            shoulder_half_span_mm,
            finger_curl_bps,
            eye_gaze_yaw_bps,
            eye_gaze_pitch_bps,
            jaw_rest_open_bps,
            brow_rest_pitch_bps,
            spine_kyphosis_bps: self.posture_stoop_bps,
            rig_hash: hb.finish(),
        }
    }

    /// Evaluates all 24 FACS facial channels in pure integer basis points (`0..=10_000`)
    /// combining per-citizen neutral temperament bias with live mood, blink, and speech cues.
    pub fn evaluate_facs_24(
        &self,
        mood: FacsMood,
        blink_bps: u16,
        speech_bps: u16,
    ) -> Facs24Targets {
        let clamp_bps = |v: i32| -> u16 { v.clamp(0, 10_000) as u16 };
        let blink = i32::from(blink_bps.min(10_000));
        let speech = i32::from(speech_bps.min(10_000));

        // Individual baseline offsets derived from 6 compact DNA FACS axes (`-127..=127`)
        let warm_bias = i32::from(self.facs_neutral_bias[0]) * 12;
        let brow_tension = i32::from(self.facs_neutral_bias[1]) * 10;
        let eye_open = i32::from(self.facs_neutral_bias[2]) * 8;
        let cheek_bias = i32::from(self.facs_neutral_bias[3]) * 10;
        let lip_press = i32::from(self.facs_neutral_bias[4]) * 9;
        let asym = i32::from(self.facs_neutral_bias[5]) * 7;

        let mut w = [0i32; FACS_24_CHANNEL_COUNT];
        // Dual blinks with subtle anatomical micro-asymmetry
        w[0] = blink;
        w[1] = blink + asym / 16;
        // Neutral resting gaze offsets (5_000 = centered)
        w[6] = 5_000 + i32::from(self.gaze_jaw_brow_bias[0]) * 18;
        w[7] = 5_000 + i32::from(self.gaze_jaw_brow_bias[1]) * 16;

        match mood {
            FacsMood::Serene => {
                w[17] = 2_400 + warm_bias + asym / 3;
                w[18] = 2_400 + warm_bias - asym / 3;
                w[13] = 1_100 + cheek_bias;
                w[14] = 1_100 + cheek_bias;
                w[8] = 600 + brow_tension / 2;
                w[23] = 900 + asym.abs();
            }
            FacsMood::Joyful => {
                w[17] = 7_600 + warm_bias + asym / 2;
                w[18] = 7_600 + warm_bias - asym / 2;
                w[13] = 5_800 + cheek_bias;
                w[14] = 5_800 + cheek_bias;
                w[4] = 2_600 + cheek_bias / 2;
                w[5] = 2_600 + cheek_bias / 2;
                w[8] = 1_800;
                w[9] = 2_200;
                w[10] = 2_200;
                w[23] = 1_600 + asym.abs();
            }
            FacsMood::Focused => {
                w[11] = 4_800 + brow_tension;
                w[12] = 4_800 + brow_tension;
                w[4] = 2_200 - eye_open / 2;
                w[5] = 2_200 - eye_open / 2;
                w[21] = 1_200 + lip_press;
                w[23] = 1_400 + asym.abs();
            }
            FacsMood::Fierce => {
                w[11] = 8_200 + brow_tension;
                w[12] = 8_200 + brow_tension;
                w[15] = 6_800 + brow_tension / 2;
                w[2] = 2_400 + eye_open;
                w[3] = 2_400 + eye_open;
                w[22] = 4_200 + lip_press;
                w[16] = 1_400 + speech / 2;
            }
            FacsMood::Melancholy => {
                w[8] = 4_400 + brow_tension / 2;
                w[19] = 6_200 - warm_bias / 2;
                w[20] = 6_200 - warm_bias / 2;
                w[4] = 1_800;
                w[5] = 1_800;
                w[21] = 1_600;
            }
            FacsMood::Awe => {
                w[2] = 7_400 + eye_open;
                w[3] = 7_400 + eye_open;
                w[8] = 6_600;
                w[9] = 6_200;
                w[10] = 6_200;
                w[16] = 3_600 + speech / 2;
            }
        }

        // Blend speech jaw & lip articulation cleanly
        w[16] = w[16].max(speech);
        if speech > 500 {
            w[21] += speech / 5;
            w[22] += speech / 4;
        }

        let mut weights_bps = [0u16; FACS_24_CHANNEL_COUNT];
        for (dst, &val) in weights_bps.iter_mut().zip(w.iter()) {
            *dst = clamp_bps(val);
        }
        Facs24Targets { weights_bps }
    }

    /// Quantized visual bucket key `(outer_robe & 0x07, primary_pigment & 0x07, height_quartile 0..4)`
    /// = `256` coarse silhouette+dye+stature buckets used by `CharGenCohortAudit` to measure genuine
    /// visual diversity (independent of `citizen_id` so ID-salted clones cannot game entropy!).
    #[inline]
    pub const fn visual_wardrobe_soma_bucket(&self) -> u16 {
        let robe_bucket = (self.outer_robe & 0x07) as u16;
        let pigment_bucket = (self.primary_pigment & 0x07) as u16;
        let height_quartile: u16 = if self.height_mm < 1_630 {
            0
        } else if self.height_mm < 1_710 {
            1
        } else if self.height_mm < 1_790 {
            2
        } else {
            3
        };
        (robe_bucket << 5) | (pigment_bucket << 2) | height_quartile
    }

    /// Fine visual phenotype key across wardrobe slots + quantized stature (`20 mm` bins) + headgear
    /// + dyes, used to detect visual clone clusters even when `citizen_id` differs.
    #[inline]
    pub const fn visual_phenotype_key(&self) -> u64 {
        let h_bin = (self.height_mm / 20) as u64;
        let sh_bin = (self.shoulder_bps / 400) as u64;
        ((self.outer_robe as u64) & 0x0F)
            | (((self.inner_collar as u64) & 0x07) << 4)
            | (((self.headgear as u64) & 0x0F) << 7)
            | (((self.primary_pigment as u64) & 0x1F) << 11)
            | (((self.trim_pigment as u64) & 0x1F) << 16)
            | (((self.fabric_weave as u64) & 0x07) << 21)
            | ((h_bin & 0x3F) << 24)
            | ((sh_bin & 0x3F) << 30)
            | (((self.hair_style_id as u64) & 0x3F) << 36)
    }

    /// Generates the canonical 132-citizen regional Song Empire roster spanning all 31 regions
    /// (`0..31`), balanced social classes, gender presentations, and multi-generational ages.
    pub fn generate_regional_cohort_132(seed: u64) -> Vec<Self> {
        Self::generate_soa_cohort(seed, REGIONAL_COHORT_SIZE)
    }

    /// Generates an `N`-citizen deterministic Structure-of-Arrays/contiguous `ResidentDNA` cohort
    /// (`N * 64` bytes exact) covering all 31 Song regions and all 8 social classes.
    pub fn generate_soa_cohort(seed: u64, count: usize) -> Vec<Self> {
        let mut out = Vec::with_capacity(count);
        for idx in 0..count {
            let cid = idx as u32;
            let region_id = (idx % usize::from(SONG_REGION_COUNT)) as u8;
            let h = mix_u64(seed ^ (u64::from(cid).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
            let social_class = SongSocialClass::from_u8((idx + (h as usize)) as u8);
            let gender = match (h >> 8) % 100 {
                0..=46 => GenderPresentation::Feminine,
                47..=93 => GenderPresentation::Masculine,
                _ => GenderPresentation::Androgynous,
            };
            // Multi-generational Northern Song age curve (16..=78 years)
            let age_years = (16 + ((h >> 16) % 63)) as u8;
            out.push(Self::derive(
                seed,
                cid,
                region_id,
                social_class,
                gender,
                age_years,
            ));
        }
        out
    }
}

/// Exact precomputed integer table of `round(1000 * log2(1 + i/64))` for `i = 0..=64`.
const LOG2_FRAC_MILLI_LUT: [u16; 65] = [
    0, 22, 44, 66, 87, 109, 129, 150, 170, 190, 209, 229, 248, 267, 285, 304, 322, 340, 358, 375,
    392, 409, 426, 443, 459, 476, 492, 508, 524, 539, 555, 570, 585, 600, 615, 629, 644, 658, 672,
    687, 700, 714, 728, 741, 755, 768, 781, 794, 807, 820, 833, 845, 858, 870, 883, 895, 907, 919,
    931, 943, 954, 966, 977, 989, 1000,
];

/// Pure-integer fixed-point `log2(n)` scaled by `1_000` (milli-bits, ZERO floats, ZERO libm!).
/// Accurate within `±1` milli-bit across the entire `u64` domain.
#[inline]
pub const fn log2_milli_u64(n: u64) -> u64 {
    if n <= 1 {
        return 0;
    }
    let k = 63 - n.leading_zeros();
    let rem = n - (1u64 << k);
    let frac_q16 = ((rem as u128) << 16) >> k;
    let idx = (frac_q16 >> 10) as usize;
    let sub = (frac_q16 & 0x3FF) as u64;
    let lo = LOG2_FRAC_MILLI_LUT[idx] as u64;
    let hi = LOG2_FRAC_MILLI_LUT[idx + 1] as u64;
    let frac_milli = lo + ((hi - lo) * sub + 512) / 1024;
    (k as u64) * 1_000 + frac_milli
}

/// Pure-integer Shannon entropy `H = -sum(p_i * log2(p_i))` returned in milli-bits
/// (`4_500` == `4.500` bits). Uses `u128` accumulation so 10M+ populations never overflow.
pub fn shannon_entropy_milli_bits(counts: &[u32]) -> u32 {
    let mut total: u128 = 0;
    for &c in counts {
        total += u128::from(c);
    }
    if total <= 1 {
        return 0;
    }
    let total_log = u128::from(log2_milli_u64(total as u64));
    let total_term = total * total_log;
    let mut sum_c_log: u128 = 0;
    for &c in counts {
        if c > 1 {
            sum_c_log += u128::from(c) * u128::from(log2_milli_u64(u64::from(c)));
        }
    }
    let diff = total_term.saturating_sub(sum_c_log);
    ((diff + total / 2) / total) as u32
}

/// Deterministic cohort diversity & integrity audit output for `CharGen-ECS v2.0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharGenCohortAudit {
    pub total_citizens: u32,
    pub unique_dna_count: u32,
    pub unique_wardrobe_variants: u32,
    pub unique_visual_buckets: u32,
    pub unique_regions_covered: u8,
    pub max_dna_clone_cluster: u32,
    pub max_visual_clone_cluster: u32,
    /// Pure-integer Shannon entropy across coarse `(robe × dye × stature)` buckets in milli-bits.
    /// Gate requires strictly `> 4_500` (`> 4.500` bits).
    pub wardrobe_soma_entropy_milli_bits: u32,
    /// Pure-integer Shannon entropy across full visual phenotype keys in milli-bits.
    pub full_phenotype_entropy_milli_bits: u32,
    pub active_72j_rigs: u32,
    pub active_facs_channels: u32,
    pub min_height_mm: u16,
    pub max_height_mm: u16,
    pub passes_diversity_gate: bool,
    pub state_hash: StateHash,
}

impl CharGenCohortAudit {
    /// Audits the canonical 132 regional citizens across all 31 Song regions deterministically.
    pub fn audit_regional_132(seed: u64) -> Self {
        let roster = ResidentDNA::generate_regional_cohort_132(seed);
        Self::audit_roster(&roster)
    }

    /// Audits an arbitrary `ResidentDNA` roster using pure integer arithmetic & BLAKE3 hashing.
    pub fn audit_roster(roster: &[ResidentDNA]) -> Self {
        let total = roster.len() as u32;
        if roster.is_empty() {
            return Self {
                total_citizens: 0,
                unique_dna_count: 0,
                unique_wardrobe_variants: 0,
                unique_visual_buckets: 0,
                unique_regions_covered: 0,
                max_dna_clone_cluster: 0,
                max_visual_clone_cluster: 0,
                wardrobe_soma_entropy_milli_bits: 0,
                full_phenotype_entropy_milli_bits: 0,
                active_72j_rigs: 0,
                active_facs_channels: 0,
                min_height_mm: 0,
                max_height_mm: 0,
                passes_diversity_gate: false,
                state_hash: StateHash::builder().finish(),
            };
        }

        let mut dna_counts: FxHashMap<u64, u32> = FxHashMap::default();
        let mut wardrobe_sigs: FxHashSet<u64> = FxHashSet::default();
        let mut visual_bucket_counts: FxHashMap<u16, u32> = FxHashMap::default();
        let mut visual_pheno_counts: FxHashMap<u64, u32> = FxHashMap::default();
        let mut region_mask: u32 = 0;

        let mut active_72j_rigs = 0u32;
        let mut active_facs_channels = 0u32;
        let mut min_height_mm = u16::MAX;
        let mut max_height_mm = 0u16;

        let mut hb = StateHash::builder();
        hb.u32(total);

        for dna in roster {
            dna.write_hash(&mut hb);
            *dna_counts.entry(dna.dna_hash).or_insert(0) += 1;
            let wb = dna.wardrobe_descriptor();
            wardrobe_sigs.insert(wb.wardrobe_signature);
            *visual_bucket_counts
                .entry(dna.visual_wardrobe_soma_bucket())
                .or_insert(0) += 1;
            *visual_pheno_counts
                .entry(dna.visual_phenotype_key())
                .or_insert(0) += 1;
            if dna.region_id < 32 {
                region_mask |= 1u32 << dna.region_id;
            }
            if (dna.rig_profile_flags & RIG_FLAG_72_JOINT_ENABLED) != 0 {
                active_72j_rigs += 1;
            }
            if (dna.rig_profile_flags & RIG_FLAG_FACS_24_ENABLED) != 0 {
                active_facs_channels += FACS_24_CHANNEL_COUNT as u32;
            }
            min_height_mm = min_height_mm.min(dna.height_mm);
            max_height_mm = max_height_mm.max(dna.height_mm);
        }

        let unique_dna_count = dna_counts.len() as u32;
        let max_dna_clone_cluster = dna_counts.values().copied().max().unwrap_or(0);
        let max_visual_clone_cluster = visual_pheno_counts.values().copied().max().unwrap_or(0);
        let unique_wardrobe_variants = wardrobe_sigs.len() as u32;
        let unique_visual_buckets = visual_bucket_counts.len() as u32;
        let unique_regions_covered = region_mask.count_ones() as u8;

        let bucket_vec: Vec<u32> = visual_bucket_counts.values().copied().collect();
        let pheno_vec: Vec<u32> = visual_pheno_counts.values().copied().collect();
        let wardrobe_soma_entropy_milli_bits = shannon_entropy_milli_bits(&bucket_vec);
        let full_phenotype_entropy_milli_bits = shannon_entropy_milli_bits(&pheno_vec);

        // Allow tiny natural pigeonhole coincidence at 10k scale (<= 3% of cohort, <= 4 at 132 scale)
        // while strictly forbidding 4-clone collapse (which produces cluster >= total / 4 = 33).
        let max_allowed_visual_cluster = (total / 32).max(3);
        let passes_diversity_gate = unique_dna_count == total
            && max_dna_clone_cluster == 1
            && wardrobe_soma_entropy_milli_bits > MIN_ENTROPY_MILLI_BITS
            && max_visual_clone_cluster <= max_allowed_visual_cluster
            && active_72j_rigs == total;

        hb.u32(unique_dna_count)
            .u32(unique_wardrobe_variants)
            .u32(wardrobe_soma_entropy_milli_bits)
            .u32(full_phenotype_entropy_milli_bits)
            .u32(max_dna_clone_cluster)
            .u32(max_visual_clone_cluster)
            .u8(u8::from(passes_diversity_gate));

        Self {
            total_citizens: total,
            unique_dna_count,
            unique_wardrobe_variants,
            unique_visual_buckets,
            unique_regions_covered,
            max_dna_clone_cluster,
            max_visual_clone_cluster,
            wardrobe_soma_entropy_milli_bits,
            full_phenotype_entropy_milli_bits,
            active_72j_rigs,
            active_facs_channels,
            min_height_mm,
            max_height_mm,
            passes_diversity_gate,
            state_hash: hb.finish(),
        }
    }

    /// Formats milli-bits as `X.XXX bits` without floating-point math.
    pub fn fmt_milli_bits(milli: u32) -> String {
        format!("{}.{:03} bits", milli / 1_000, milli % 1_000)
    }

    /// English-first, Chinese-auxiliary audit summary line.
    pub fn summary_en_zh(&self) -> String {
        format!(
            "CharGen-ECS v2.0 Audit (角色基因审计): {}/{} unique DNA | {} wardrobe variants | \
             H_visual={} | max_clone_cluster={}/{} | 72J rigs={} | FACS24={} ch | \
             height={}..{} mm | regions={} | gate={} | hash={}",
            self.unique_dna_count,
            self.total_citizens,
            self.unique_wardrobe_variants,
            Self::fmt_milli_bits(self.wardrobe_soma_entropy_milli_bits),
            self.max_dna_clone_cluster,
            self.max_visual_clone_cluster,
            self.active_72j_rigs,
            self.active_facs_channels,
            self.min_height_mm,
            self.max_height_mm,
            self.unique_regions_covered,
            if self.passes_diversity_gate {
                "PASS"
            } else {
                "FAIL"
            },
            self.state_hash.short_hex(),
        )
    }
}

// =============================================================================
// M106 — CharGen-ECS v2.1 Additive Upgrade (Report-75 Parity, 100% Pure Integer)
//   1. Native `SynthesisOptions` + `ResidentDNA::from_seed_with_options(...)`
//   2. `0 / 10,000` Historical Song Garment / Headgear / Footwear Coherence Guard
//   3. Pure-Integer `45°` A-Pose Corrective Calibration (`APoseCalibration45`)
// =============================================================================

/// Native synthesis policy evaluated *during* `ResidentDNA::from_seed_with_options(...)`
/// (Report-75 `CharGen-ECS v2.1` parity — zero post-hoc field overrides, zero floats).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SynthesisOptions {
    /// Enforce strict Northern Song historical gender, social-class, garment, headgear, and
    /// footwear coherence natively during synthesis (`0 / 10,000` mismatches).
    pub enforce_historical_gender_garment_coherence: bool,
    /// Permit Silk-Road / frontier caravan garments (`Xixia Caravan Overcoat`, `Fur-Lined Frontier
    /// Collar`, `Felt Caravan Hat`).
    pub allow_frontier_nomad_attire: bool,
    /// Stamp `RIG_FLAG_APOSE_45_CALIBRATED` and align skeletal rig calibration to the `45.0°` A-pose.
    pub enforce_45deg_apose_calibration: bool,
    /// Minimum synthesized chronological age in years (clamped inside `8..=95`).
    pub min_age_years: u8,
    /// Maximum synthesized chronological age in years (clamped inside `min_age_years..=95`).
    pub max_age_years: u8,
}

impl SynthesisOptions {
    /// Strict Northern Song interior-circuit citizen policy (`0 / 10,000` mismatches, `45°` A-pose).
    #[inline]
    pub const fn historical_song_strict() -> Self {
        Self {
            enforce_historical_gender_garment_coherence: true,
            allow_frontier_nomad_attire: false,
            enforce_45deg_apose_calibration: true,
            min_age_years: 16,
            max_age_years: 78,
        }
    }

    /// Strict Northern Song frontier/caravan policy allowing Xixia/Hexi nomad coats & felt hats
    /// while preserving `0 / 10,000` gender/class/footwear coherence.
    #[inline]
    pub const fn frontier_caravan() -> Self {
        Self {
            enforce_historical_gender_garment_coherence: true,
            allow_frontier_nomad_attire: true,
            enforce_45deg_apose_calibration: true,
            min_age_years: 16,
            max_age_years: 78,
        }
    }

    /// Unconstrained v2.0 legacy sampling (coherence guard disabled — used as an anti-tautology
    /// negative control verifying `check_garment_footwear_coherence` catches real mismatches).
    #[inline]
    pub const fn unconstrained_legacy() -> Self {
        Self {
            enforce_historical_gender_garment_coherence: false,
            allow_frontier_nomad_attire: true,
            enforce_45deg_apose_calibration: false,
            min_age_years: 8,
            max_age_years: 95,
        }
    }

    /// Returns normalized inclusive `(min_age, max_age)` clamped within `[8, 95]`.
    #[inline]
    pub const fn clamped_age_bounds(&self) -> (u8, u8) {
        let lo = if self.min_age_years < 8 {
            8
        } else if self.min_age_years > 95 {
            95
        } else {
            self.min_age_years
        };
        let hi_raw = if self.max_age_years > 95 {
            95
        } else {
            self.max_age_years
        };
        let hi = if hi_raw < lo { lo } else { hi_raw };
        (lo, hi)
    }
}

impl Default for SynthesisOptions {
    #[inline]
    fn default() -> Self {
        Self::historical_song_strict()
    }
}

/// Specific Northern Song garment, headgear, footwear, or social-class coherence defect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum GarmentCoherenceIssue {
    CatalogIndexOutOfRange = 0,
    PigmentCollision = 1,
    InvalidHairOrFacialHair = 2,
    MaleFeminineRobe = 3,
    FemaleMasculineRobe = 4,
    SocialClassRobeMismatch = 5,
    MaleFeminineHeadgear = 6,
    FemaleMasculineHeadgear = 7,
    SocialClassHeadgearMismatch = 8,
    MaleCourtFootwear = 9,
    FemaleWarBoot = 10,
    DressWithOfficialBoot = 11,
    SocialClassFootwearMismatch = 12,
    SocialClassFabricMismatch = 13,
}

impl GarmentCoherenceIssue {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::CatalogIndexOutOfRange => "Wardrobe catalog index out of range",
            Self::PigmentCollision => "Primary and trim Song pigments collide",
            Self::InvalidHairOrFacialHair => "Hairstyle or facial hair contradicts gender/class",
            Self::MaleFeminineRobe => "Masculine citizen assigned feminine Ruqun/Daxiu gown",
            Self::FemaleMasculineRobe => {
                "Feminine citizen assigned masculine Lanshan/Lamellar coat"
            }
            Self::SocialClassRobeMismatch => "Outer robe violates Northern Song social-class norms",
            Self::MaleFeminineHeadgear => "Masculine citizen assigned feminine chignon/floral comb",
            Self::FemaleMasculineHeadgear => {
                "Feminine citizen assigned masculine official/scholar cap"
            }
            Self::SocialClassHeadgearMismatch => {
                "Headgear violates Northern Song social-class norms"
            }
            Self::MaleCourtFootwear => "Masculine citizen assigned feminine embroidered court shoe",
            Self::FemaleWarBoot => "Feminine citizen assigned heavy iron garrison war boot",
            Self::DressWithOfficialBoot => "Feminine Ruqun/Daxiu paired with stiff official boot",
            Self::SocialClassFootwearMismatch => {
                "Footwear violates Northern Song social-class norms"
            }
            Self::SocialClassFabricMismatch => {
                "Fabric weave violates Northern Song social-class norms"
            }
        }
    }
}

/// Pure-integer `45°` A-pose corrective rig calibration matching sibling Report-75 `CharGen-ECS v2.1`.
///
/// Rigging arms downward at `45.0°` (`785 mrad`) reduces relaxed-standing deltoid rotation from
/// `76.0°` down to `+31.0°`, eliminating T-pose linear-blend-skinning shoulder horns while keeping
/// every angle and sole-plane offset strictly integer (`mrad` / `mm`, ZERO floats!).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct APoseCalibration45 {
    /// Arm abduction angle downward from horizontal T-pose in milliradians (`785` = `45.0°`).
    pub shoulder_abduction_mrad: i16,
    /// Upward clavicle neutralization in milliradians preventing acromion collapse.
    pub clavicle_lift_mrad: i16,
    /// Subtle natural forearm flexion in milliradians preventing straight-arm IK pole flips.
    pub elbow_bend_mrad: i16,
    /// Stance hip abduction in milliradians clearing inner-thigh Song robe pleats.
    pub hip_abduction_mrad: i16,
    /// Grounded vertical sole-plane clearance offset in millimeters (`heel_mm + sole_guard_mm`).
    pub sole_plane_offset_mm: i16,
}

impl APoseCalibration45 {
    /// Canonical neutral `45.0°` A-pose calibration anchored on `SilkCloudSlipper` (`18 + 1 mm`).
    #[inline]
    pub const fn canonical() -> Self {
        Self {
            shoulder_abduction_mrad: APOSE_45_SHOULDER_ABDUCTION_MRAD,
            clavicle_lift_mrad: APOSE_45_DEFAULT_CLAVICLE_LIFT_MRAD,
            elbow_bend_mrad: APOSE_45_DEFAULT_ELBOW_BEND_MRAD,
            hip_abduction_mrad: APOSE_45_DEFAULT_HIP_ABDUCTION_MRAD,
            sole_plane_offset_mm: 18 + APOSE_45_SOLE_GUARD_MM,
        }
    }

    /// Derives per-citizen pure-integer `45.0°` A-pose calibration from `ResidentDNA` somatotype,
    /// thoracic posture stoop, and footwear heel elevation (`ZERO` floats).
    #[inline]
    pub const fn for_dna(dna: &ResidentDNA) -> Self {
        let shoulder_delta = dna.shoulder_bps as i32 - 10_000;
        let waist_delta = dna.waist_bps as i32 - 10_000;
        let stoop_delta = dna.posture_stoop_bps as i32;

        // Broad shoulders & elder stoop slightly adjust clavicle neutralization within [52, 132] mrad.
        let clavicle_raw =
            APOSE_45_DEFAULT_CLAVICLE_LIFT_MRAD as i32 + shoulder_delta / 120 - stoop_delta / 140;
        let clavicle_lift_mrad = if clavicle_raw < 52 {
            52
        } else if clavicle_raw > 132 {
            132
        } else {
            clavicle_raw as i16
        };

        // Natural elbow flexion increases gently for martial bearing or elder posture ([105, 210] mrad).
        let martial_bonus = if (dna.rig_profile_flags & RIG_FLAG_MARTIAL_BEARING) != 0 {
            18
        } else {
            0
        };
        let elbow_raw = APOSE_45_DEFAULT_ELBOW_BEND_MRAD as i32 + martial_bonus + stoop_delta / 90;
        let elbow_bend_mrad = if elbow_raw < 105 {
            105
        } else if elbow_raw > 210 {
            210
        } else {
            elbow_raw as i16
        };

        // Wider torso/waist increases hip abduction slightly to preserve Song robe drape clearance ([80, 155] mrad).
        let hip_raw = APOSE_45_DEFAULT_HIP_ABDUCTION_MRAD as i32 + waist_delta / 100;
        let hip_abduction_mrad = if hip_raw < 80 {
            80
        } else if hip_raw > 155 {
            155
        } else {
            hip_raw as i16
        };

        let sole_plane_offset_mm =
            dna.footwear_arch().heel_height_mm() as i16 + APOSE_45_SOLE_GUARD_MM;

        Self {
            shoulder_abduction_mrad: APOSE_45_SHOULDER_ABDUCTION_MRAD,
            clavicle_lift_mrad,
            elbow_bend_mrad,
            hip_abduction_mrad,
            sole_plane_offset_mm,
        }
    }

    /// Pure-integer C1 Hermite smoothstep shoulder corrective matching Report-75's
    /// `compute_shoulder_correctives_v21(arm_drop_from_t_deg)`.
    ///
    /// Takes `arm_drop_from_t_deg_x10` in decidegrees (`0` = horizontal T-pose, `450` = `45.0°` A-pose
    /// rest, `760` = `76.0°` relaxed standing, `900` = `90.0°` full adduction).
    /// Returns `(delta_from_apose_deg_x10, deltoid_corrective_bps)` where `deltoid_corrective_bps`
    /// lies in `0..=10_000` bps (`0` at/above `45.0°`, strictly monotonic over `(45.0°, 90.0°]`).
    /// At relaxed standing (`760` = `76.0°`): returns `(+310, 7_699)` = `(+31.0°, 0.7699)`!
    #[inline]
    pub const fn compute_shoulder_corrective_bps(arm_drop_from_t_deg_x10: i16) -> (i16, u16) {
        let clamped = if arm_drop_from_t_deg_x10 < -900 {
            -900
        } else if arm_drop_from_t_deg_x10 > 900 {
            900
        } else {
            arm_drop_from_t_deg_x10
        };
        let delta = clamped - APOSE_45_REST_ANGLE_DEG_X10;
        if delta <= 0 {
            return (delta, 0);
        }
        if delta >= APOSE_45_REST_ANGLE_DEG_X10 {
            return (delta, 10_000);
        }
        let d = delta as u64;
        let span = APOSE_45_REST_ANGLE_DEG_X10 as u64;
        let num = d * d * (3 * span - 2 * d) * 10_000;
        let den = span * span * span;
        let corrective_bps = ((num + den / 2) / den) as u16;
        (delta, corrective_bps)
    }

    /// Pure-integer milliradian counterpart of [`Self::compute_shoulder_corrective_bps`],
    /// anchored at `shoulder_abduction_mrad = 785` (`45.0°`) and clamped to `[-1_570, +1_570]` mrad.
    #[inline]
    pub const fn compute_shoulder_corrective_mrad(&self, arm_drop_from_t_mrad: i16) -> (i16, u16) {
        let max_mrad = self.shoulder_abduction_mrad * 2;
        let clamped = if arm_drop_from_t_mrad < -max_mrad {
            -max_mrad
        } else if arm_drop_from_t_mrad > max_mrad {
            max_mrad
        } else {
            arm_drop_from_t_mrad
        };
        let delta = clamped - self.shoulder_abduction_mrad;
        if delta <= 0 || self.shoulder_abduction_mrad <= 0 {
            return (delta, 0);
        }
        if delta >= self.shoulder_abduction_mrad {
            return (delta, 10_000);
        }
        let d = delta as u64;
        let span = self.shoulder_abduction_mrad as u64;
        let num = d * d * (3 * span - 2 * d) * 10_000;
        let den = span * span * span;
        let corrective_bps = ((num + den / 2) / den) as u16;
        (delta, corrective_bps)
    }

    /// Verifies this calibration honors the exact `45.0°` (`785 mrad`) A-pose geometric envelope.
    #[inline]
    pub const fn is_valid_45deg_calibration(&self) -> bool {
        self.shoulder_abduction_mrad == APOSE_45_SHOULDER_ABDUCTION_MRAD
            && self.clavicle_lift_mrad >= 40
            && self.clavicle_lift_mrad <= 160
            && self.elbow_bend_mrad >= 80
            && self.elbow_bend_mrad <= 260
            && self.hip_abduction_mrad >= 60
            && self.hip_abduction_mrad <= 200
            && self.sole_plane_offset_mm >= 12
            && self.sole_plane_offset_mm <= 60
    }

    #[inline]
    pub fn write_hash(&self, hasher: &mut StateHasher) {
        hasher
            .i16(self.shoulder_abduction_mrad)
            .i16(self.clavicle_lift_mrad)
            .i16(self.elbow_bend_mrad)
            .i16(self.hip_abduction_mrad)
            .i16(self.sole_plane_offset_mm);
    }
}

/// Deterministic `10,000`-citizen `CharGen-ECS v2.1` historical wardrobe & footwear coherence audit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SynthesisCoherenceAudit10k {
    pub seed: u64,
    pub options: SynthesisOptions,
    pub total_synthesized: u32,
    pub coherent_count: u32,
    pub mismatch_count: u32,
    pub garment_mismatches: u32,
    pub headgear_mismatches: u32,
    pub footwear_mismatches: u32,
    pub fabric_class_mismatches: u32,
    pub frontier_policy_violations: u32,
    pub age_bound_violations: u32,
    pub apose_flag_violations: u32,
    pub unique_dna_count: u32,
    pub wardrobe_soma_entropy_milli_bits: u32,
    pub passes_zero_mismatch_gate: bool,
    pub state_hash: StateHash,
}

impl SynthesisCoherenceAudit10k {
    /// English-first, Chinese-auxiliary one-line summary for CLI & verification logs.
    pub fn summary_en_zh(&self) -> String {
        format!(
            "ResidentDNA v2.1 Coherence Audit (宋制服饰鞋履一致性审计): {}/{} mismatches \
             (garment={}, headgear={}, footwear={}, fabric={}, frontier={}, age={}, apose={}) | \
             unique_dna={}/{} | H_visual={} | gate={} | hash={}",
            self.mismatch_count,
            self.total_synthesized,
            self.garment_mismatches,
            self.headgear_mismatches,
            self.footwear_mismatches,
            self.fabric_class_mismatches,
            self.frontier_policy_violations,
            self.age_bound_violations,
            self.apose_flag_violations,
            self.unique_dna_count,
            self.total_synthesized,
            CharGenCohortAudit::fmt_milli_bits(self.wardrobe_soma_entropy_milli_bits),
            if self.passes_zero_mismatch_gate {
                "PASS"
            } else {
                "FAIL"
            },
            self.state_hash.short_hex(),
        )
    }
}

/// Deterministic helper selecting an entry from a static pool with optional frontier extra element.
#[inline]
const fn pick_from_pool(
    byte: u8,
    base: &[u8],
    frontier_extra: Option<u8>,
    allow_frontier: bool,
) -> u8 {
    let extra_len = if allow_frontier && frontier_extra.is_some() {
        1
    } else {
        0
    };
    let total = base.len() + extra_len;
    let idx = (byte as usize) % total;
    if idx < base.len() {
        base[idx]
    } else if let Some(val) = frontier_extra {
        val
    } else {
        base[0]
    }
}

impl ResidentDNA {
    /// Deterministically synthesizes an exact 64-byte `ResidentDNA` using native `v2.1`
    /// [`SynthesisOptions`] constraints (`ZERO` post-hoc hacks, `ZERO` floats, `ZERO` global RNG).
    ///
    /// When `options.enforce_historical_gender_garment_coherence` is `true`, outer robes, inner
    /// collars, sashes, headgear, footwear, fabric weaves, hairstyles, and facial-hair rules are
    /// natively sampled from Northern Song historical gender- and social-class-coherent pools,
    /// guaranteeing **`0 / 10,000`** mismatches while keeping `size_of::<ResidentDNA>() == 64`.
    #[allow(clippy::too_many_arguments)]
    pub fn from_seed_with_options(
        seed: u64,
        citizen_id: u32,
        region_id: u8,
        social_class: SongSocialClass,
        gender: GenderPresentation,
        age_years: u8,
        options: SynthesisOptions,
    ) -> Self {
        let (age_lo, age_hi) = options.clamped_age_bounds();
        let clamped_age = age_years.clamp(age_lo, age_hi);

        if !options.enforce_historical_gender_garment_coherence {
            let mut legacy = Self::derive(
                seed,
                citizen_id,
                region_id,
                social_class,
                gender,
                clamped_age,
            );
            if options.enforce_45deg_apose_calibration {
                legacy.rig_profile_flags |= RIG_FLAG_APOSE_45_CALIBRATED;
            }
            return legacy;
        }

        let region = region_id % SONG_REGION_COUNT;
        let allow_frontier = options.allow_frontier_nomad_attire;

        // Domain-separated BLAKE3 stream keyed by `RngStreamId::AgentVariation` (v2.1 tag).
        let mut hasher = Hasher::new();
        hasher.update(b"jianghu.chargen_v2_1.resident_dna:");
        hasher.update(RngStreamId::AgentVariation.tag().as_bytes());
        hasher.update(&seed.to_le_bytes());
        hasher.update(&citizen_id.to_le_bytes());
        hasher.update(&[
            region,
            social_class as u8,
            gender as u8,
            clamped_age,
            u8::from(allow_frontier),
            u8::from(options.enforce_45deg_apose_calibration),
        ]);
        let mut xof = hasher.finalize_xof();
        let mut raw = [0u8; 64];
        xof.fill(&mut raw);

        // Reuse canonical anthropometric / craniofacial / FACS derivation from `v2.0`,
        // then replace master hash and wardrobe slots natively from the v2.1 coherent stream.
        let mut dna = Self::derive(seed, citizen_id, region, social_class, gender, clamped_age);
        dna.dna_hash = u64::from_le_bytes([
            raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
        ]);

        // Native gender + social-class + frontier-policy outer robe selection (0..16).
        let outer_robe = match (social_class, gender) {
            (SongSocialClass::Monk, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[9, 4, 3, 0], None, false)
            }
            (SongSocialClass::Monk, _) => pick_from_pool(raw[31], &[9, 4, 3, 1], None, false),
            (SongSocialClass::Constable, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[7, 1, 6, 0, 12], Some(14), allow_frontier)
            }
            (SongSocialClass::Constable, _) => {
                pick_from_pool(raw[31], &[7, 8, 1, 15, 12], Some(14), allow_frontier)
            }
            (SongSocialClass::Scholar, GenderPresentation::Masculine) => {
                pick_from_pool(raw[31], &[2, 1, 3, 4, 0, 12], None, false)
            }
            (SongSocialClass::Scholar, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[0, 10, 11, 6, 1], None, false)
            }
            (SongSocialClass::Scholar, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[31], &[0, 1, 2, 3, 4, 6], None, false)
            }
            (SongSocialClass::Noble, GenderPresentation::Masculine) => {
                pick_from_pool(raw[31], &[1, 15, 2, 3, 0, 12], Some(14), allow_frontier)
            }
            (SongSocialClass::Noble, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[11, 10, 0, 6, 15], None, false)
            }
            (SongSocialClass::Noble, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[31], &[0, 1, 15, 2, 3, 6], None, false)
            }
            (SongSocialClass::Artisan, GenderPresentation::Masculine) => {
                pick_from_pool(raw[31], &[5, 4, 6, 12, 13, 0], Some(14), allow_frontier)
            }
            (SongSocialClass::Artisan, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[0, 10, 6, 5, 13], Some(14), allow_frontier)
            }
            (SongSocialClass::Artisan, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[31], &[0, 4, 5, 6, 12, 13], Some(14), allow_frontier)
            }
            (SongSocialClass::Merchant, GenderPresentation::Masculine) => {
                pick_from_pool(raw[31], &[12, 1, 0, 4, 5, 15, 13], Some(14), allow_frontier)
            }
            (SongSocialClass::Merchant, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[0, 10, 6, 12, 11, 15], Some(14), allow_frontier)
            }
            (SongSocialClass::Merchant, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[31], &[0, 1, 4, 6, 12, 15], Some(14), allow_frontier)
            }
            (SongSocialClass::Peasant, GenderPresentation::Masculine) => {
                pick_from_pool(raw[31], &[5, 13, 6, 4], Some(14), allow_frontier)
            }
            (SongSocialClass::Peasant, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[10, 5, 6, 0, 13], Some(14), allow_frontier)
            }
            (SongSocialClass::Peasant, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[31], &[5, 6, 13, 0, 4], Some(14), allow_frontier)
            }
            (SongSocialClass::Performer, GenderPresentation::Masculine) => {
                pick_from_pool(raw[31], &[0, 1, 6, 15, 12, 3, 5], None, false)
            }
            (SongSocialClass::Performer, GenderPresentation::Feminine) => {
                pick_from_pool(raw[31], &[10, 11, 0, 6, 15], None, false)
            }
            (SongSocialClass::Performer, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[31], &[0, 6, 10, 11, 15, 1], None, false)
            }
        };

        // Native inner collar selection (excludes Fur-Lined Frontier Collar `6` unless allowed).
        let inner_collar = if allow_frontier {
            raw[32] % 8
        } else {
            const INTERIOR_COLLARS: [u8; 7] = [0, 1, 2, 3, 4, 5, 7];
            INTERIOR_COLLARS[(raw[32] as usize) % INTERIOR_COLLARS.len()]
        };

        // Native social-class-coherent waist sash selection.
        let sash_style = match social_class {
            SongSocialClass::Constable => [2u8, 5, 3, 1][(raw[33] as usize) % 4],
            SongSocialClass::Monk => [3u8, 0, 4][(raw[33] as usize) % 3],
            SongSocialClass::Peasant => [3u8, 6, 7][(raw[33] as usize) % 3],
            _ => [0u8, 1, 4, 6, 7][(raw[33] as usize) % 5],
        };

        // Native gender + social-class + frontier-policy headgear selection (0..16).
        let headgear = match (social_class, gender) {
            (SongSocialClass::Monk, _) => pick_from_pool(raw[34], &[9, 8, 3, 0], None, false),
            (SongSocialClass::Constable, GenderPresentation::Feminine) => {
                pick_from_pool(raw[34], &[13, 6, 3, 0, 4], Some(7), allow_frontier)
            }
            (SongSocialClass::Constable, _) => {
                pick_from_pool(raw[34], &[13, 2, 12, 6, 3, 0], Some(7), allow_frontier)
            }
            (SongSocialClass::Noble, GenderPresentation::Masculine) => {
                pick_from_pool(raw[34], &[2, 1, 4, 11, 12, 0], Some(7), allow_frontier)
            }
            (SongSocialClass::Noble, GenderPresentation::Feminine) => {
                pick_from_pool(raw[34], &[14, 5, 10, 4, 0], None, false)
            }
            (SongSocialClass::Noble, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[34], &[4, 0, 1, 11, 12], None, false)
            }
            (SongSocialClass::Scholar, GenderPresentation::Masculine) => {
                pick_from_pool(raw[34], &[1, 11, 12, 4, 2, 0, 8], None, false)
            }
            (SongSocialClass::Scholar, GenderPresentation::Feminine) => {
                pick_from_pool(raw[34], &[4, 10, 5, 0, 8], None, false)
            }
            (SongSocialClass::Scholar, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[34], &[4, 0, 1, 11, 8], None, false)
            }
            (SongSocialClass::Artisan, GenderPresentation::Masculine) => {
                pick_from_pool(raw[34], &[6, 3, 0, 11, 15], Some(7), allow_frontier)
            }
            (SongSocialClass::Artisan, GenderPresentation::Feminine) => {
                pick_from_pool(raw[34], &[6, 3, 0, 10, 5, 15], Some(7), allow_frontier)
            }
            (SongSocialClass::Artisan, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[34], &[6, 3, 0, 15], Some(7), allow_frontier)
            }
            (SongSocialClass::Merchant, GenderPresentation::Masculine) => {
                pick_from_pool(raw[34], &[11, 1, 6, 3, 0, 12], Some(7), allow_frontier)
            }
            (SongSocialClass::Merchant, GenderPresentation::Feminine) => {
                pick_from_pool(raw[34], &[5, 10, 14, 6, 3, 0], Some(7), allow_frontier)
            }
            (SongSocialClass::Merchant, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[34], &[0, 4, 6, 3, 11], Some(7), allow_frontier)
            }
            (SongSocialClass::Peasant, GenderPresentation::Feminine) => {
                pick_from_pool(raw[34], &[3, 15, 6, 0, 10], Some(7), allow_frontier)
            }
            (SongSocialClass::Peasant, _) => {
                pick_from_pool(raw[34], &[3, 15, 6, 0], Some(7), allow_frontier)
            }
            (SongSocialClass::Performer, GenderPresentation::Masculine) => {
                pick_from_pool(raw[34], &[0, 4, 1, 12, 6], None, false)
            }
            (SongSocialClass::Performer, GenderPresentation::Feminine) => {
                pick_from_pool(raw[34], &[5, 10, 14, 4, 0], None, false)
            }
            (SongSocialClass::Performer, GenderPresentation::Androgynous) => {
                pick_from_pool(raw[34], &[4, 0, 10, 5], None, false)
            }
        };

        // Native gender + social-class + robe-coupled footwear selection (`0..=4`).
        let footwear_arch = match (social_class, gender) {
            (SongSocialClass::Monk, _) | (SongSocialClass::Peasant, _) => {
                if raw[35].is_multiple_of(4) {
                    SongFootwearArch::SilkCloudSlipper
                } else {
                    SongFootwearArch::WovenStrawSandal
                }
            }
            (SongSocialClass::Constable, GenderPresentation::Feminine) => {
                if raw[35].is_multiple_of(3) {
                    SongFootwearArch::SilkCloudSlipper
                } else {
                    SongFootwearArch::OfficialLeatherBoot
                }
            }
            (SongSocialClass::Constable, _) => {
                if raw[35].is_multiple_of(3) {
                    SongFootwearArch::HeavyIronWarBoot
                } else {
                    SongFootwearArch::OfficialLeatherBoot
                }
            }
            (SongSocialClass::Noble, GenderPresentation::Feminine)
            | (SongSocialClass::Scholar, GenderPresentation::Feminine)
            | (SongSocialClass::Merchant, GenderPresentation::Feminine)
            | (SongSocialClass::Performer, GenderPresentation::Feminine) => {
                if raw[35].is_multiple_of(2) {
                    SongFootwearArch::EmbroideredCourtShoe
                } else {
                    SongFootwearArch::SilkCloudSlipper
                }
            }
            (SongSocialClass::Noble, _)
            | (SongSocialClass::Scholar, _)
            | (SongSocialClass::Performer, GenderPresentation::Masculine) => {
                if raw[35].is_multiple_of(3) {
                    SongFootwearArch::OfficialLeatherBoot
                } else {
                    SongFootwearArch::SilkCloudSlipper
                }
            }
            (SongSocialClass::Performer, GenderPresentation::Androgynous) => {
                if raw[35].is_multiple_of(2) {
                    SongFootwearArch::SilkCloudSlipper
                } else {
                    SongFootwearArch::EmbroideredCourtShoe
                }
            }
            (SongSocialClass::Merchant, _) => [
                SongFootwearArch::OfficialLeatherBoot,
                SongFootwearArch::SilkCloudSlipper,
                SongFootwearArch::WovenStrawSandal,
            ][(raw[35] as usize) % 3],
            (SongSocialClass::Artisan, GenderPresentation::Masculine) => [
                SongFootwearArch::WovenStrawSandal,
                SongFootwearArch::SilkCloudSlipper,
                SongFootwearArch::OfficialLeatherBoot,
            ][(raw[35] as usize) % 3],
            (SongSocialClass::Artisan, _) => {
                if raw[35].is_multiple_of(2) {
                    SongFootwearArch::WovenStrawSandal
                } else {
                    SongFootwearArch::SilkCloudSlipper
                }
            }
        };
        let footwear_trim = (raw[36] & 0x07) << 3;
        let footwear = ((footwear_arch as u8) & 0x07) | footwear_trim;

        // Native social-class-coherent micro-PBR Song fabric weave selection.
        let fabric_weave = match (social_class, gender) {
            (SongSocialClass::Monk, _) => [
                SongFabricWeave::MonasticWool as u8,
                SongFabricWeave::HempHomespun as u8,
                SongFabricWeave::RamieLinen as u8,
            ][(raw[39] as usize) % 3],
            (SongSocialClass::Constable, GenderPresentation::Feminine) => [
                SongFabricWeave::LacquerLeather as u8,
                SongFabricWeave::OiledCotton as u8,
                SongFabricWeave::RamieLinen as u8,
                SongFabricWeave::RawSilkLing as u8,
            ][(raw[39] as usize) % 4],
            (SongSocialClass::Constable, _) => [
                SongFabricWeave::LacquerLeather as u8,
                SongFabricWeave::LamellarIron as u8,
                SongFabricWeave::OiledCotton as u8,
                SongFabricWeave::RamieLinen as u8,
            ][(raw[39] as usize) % 4],
            (SongSocialClass::Noble, _) | (SongSocialClass::Performer, _) => [
                SongFabricWeave::SongJinBrocade as u8,
                SongFabricWeave::RawSilkLing as u8,
                SongFabricWeave::RamieLinen as u8,
            ][(raw[39] as usize) % 3],
            (SongSocialClass::Scholar, _) | (SongSocialClass::Merchant, _) => [
                SongFabricWeave::RawSilkLing as u8,
                SongFabricWeave::RamieLinen as u8,
                SongFabricWeave::SongJinBrocade as u8,
                SongFabricWeave::OiledCotton as u8,
            ][(raw[39] as usize) % 4],
            (SongSocialClass::Artisan, _) => [
                SongFabricWeave::RamieLinen as u8,
                SongFabricWeave::HempHomespun as u8,
                SongFabricWeave::OiledCotton as u8,
                SongFabricWeave::LacquerLeather as u8,
            ][(raw[39] as usize) % 4],
            (SongSocialClass::Peasant, _) => [
                SongFabricWeave::HempHomespun as u8,
                SongFabricWeave::RamieLinen as u8,
                SongFabricWeave::OiledCotton as u8,
            ][(raw[39] as usize) % 3],
        };

        dna.outer_robe = outer_robe;
        dna.inner_collar = inner_collar;
        dna.sash_style = sash_style;
        dna.headgear = headgear;
        dna.footwear = footwear;
        dna.fabric_weave = fabric_weave;
        if options.enforce_45deg_apose_calibration {
            dna.rig_profile_flags |= RIG_FLAG_APOSE_45_CALIBRATED;
        }
        dna
    }

    /// Returns `true` when this citizen wears any Silk-Road / frontier nomad attire item
    /// (`Xixia Caravan Overcoat`, `Fur-Lined Frontier Collar`, or `Felt Caravan Hat`).
    #[inline]
    pub const fn has_frontier_nomad_attire(&self) -> bool {
        self.outer_robe == 14 || self.inner_collar == 6 || self.headgear == 7
    }

    /// Evaluates the first Northern Song historical garment, headgear, footwear, and social-class
    /// coherence violation on this `ResidentDNA`, or `None` if 100% historically coherent.
    pub const fn first_coherence_issue(&self) -> Option<GarmentCoherenceIssue> {
        if self.outer_robe >= 16
            || self.inner_collar >= 8
            || self.sash_style >= 8
            || self.headgear >= 16
            || self.primary_pigment >= 32
            || self.trim_pigment >= 32
            || self.fabric_weave >= 8
            || (self.footwear & 0x07) >= (SongFootwearArch::COUNT as u8)
        {
            return Some(GarmentCoherenceIssue::CatalogIndexOutOfRange);
        }
        if self.primary_pigment == self.trim_pigment {
            return Some(GarmentCoherenceIssue::PigmentCollision);
        }

        let gender = self.gender_enum();
        let class = self.social_class_enum();
        let footwear = self.footwear_arch();
        let weave = SongFabricWeave::from_u8(self.fabric_weave);

        // Hair & facial hair sanity
        if matches!(gender, GenderPresentation::Feminine) && self.facial_hair_id >= 4 {
            return Some(GarmentCoherenceIssue::InvalidHairOrFacialHair);
        }
        if matches!(class, SongSocialClass::Monk) {
            if self.hair_style_id < 40 || self.hair_style_id >= 48 {
                return Some(GarmentCoherenceIssue::InvalidHairOrFacialHair);
            }
        } else if self.hair_style_id >= 40 {
            return Some(GarmentCoherenceIssue::InvalidHairOrFacialHair);
        }

        // 1. Gender × Outer Robe
        if matches!(gender, GenderPresentation::Masculine)
            && (self.outer_robe == 10 || self.outer_robe == 11)
        {
            return Some(GarmentCoherenceIssue::MaleFeminineRobe);
        }
        if matches!(gender, GenderPresentation::Feminine)
            && (self.outer_robe == 2 || self.outer_robe == 8)
        {
            return Some(GarmentCoherenceIssue::FemaleMasculineRobe);
        }

        // 2. Social Class × Outer Robe
        if self.outer_robe == 9 && !matches!(class, SongSocialClass::Monk) {
            return Some(GarmentCoherenceIssue::SocialClassRobeMismatch);
        }
        if (self.outer_robe == 7 || self.outer_robe == 8)
            && !matches!(class, SongSocialClass::Constable)
        {
            return Some(GarmentCoherenceIssue::SocialClassRobeMismatch);
        }
        if self.outer_robe == 15
            && matches!(class, SongSocialClass::Peasant | SongSocialClass::Monk)
        {
            return Some(GarmentCoherenceIssue::SocialClassRobeMismatch);
        }
        if self.outer_robe == 13 && matches!(class, SongSocialClass::Noble | SongSocialClass::Monk)
        {
            return Some(GarmentCoherenceIssue::SocialClassRobeMismatch);
        }
        if matches!(class, SongSocialClass::Monk) && !matches!(self.outer_robe, 9 | 4 | 3 | 1 | 0) {
            return Some(GarmentCoherenceIssue::SocialClassRobeMismatch);
        }
        if matches!(class, SongSocialClass::Peasant)
            && matches!(self.outer_robe, 2 | 7 | 8 | 9 | 11 | 15)
        {
            return Some(GarmentCoherenceIssue::SocialClassRobeMismatch);
        }

        // 3. Gender × Headgear
        if matches!(gender, GenderPresentation::Masculine) && matches!(self.headgear, 5 | 10 | 14) {
            return Some(GarmentCoherenceIssue::MaleFeminineHeadgear);
        }
        if matches!(gender, GenderPresentation::Feminine)
            && matches!(self.headgear, 1 | 2 | 11 | 12)
        {
            return Some(GarmentCoherenceIssue::FemaleMasculineHeadgear);
        }

        // 4. Social Class × Headgear
        if self.headgear == 9 && !matches!(class, SongSocialClass::Monk) {
            return Some(GarmentCoherenceIssue::SocialClassHeadgearMismatch);
        }
        if self.headgear == 13 && !matches!(class, SongSocialClass::Constable) {
            return Some(GarmentCoherenceIssue::SocialClassHeadgearMismatch);
        }
        if self.headgear == 2
            && !matches!(
                class,
                SongSocialClass::Noble | SongSocialClass::Scholar | SongSocialClass::Constable
            )
        {
            return Some(GarmentCoherenceIssue::SocialClassHeadgearMismatch);
        }
        if self.headgear == 14
            && !matches!(
                class,
                SongSocialClass::Noble
                    | SongSocialClass::Performer
                    | SongSocialClass::Merchant
                    | SongSocialClass::Scholar
            )
        {
            return Some(GarmentCoherenceIssue::SocialClassHeadgearMismatch);
        }
        if self.headgear == 15 && matches!(class, SongSocialClass::Noble | SongSocialClass::Monk) {
            return Some(GarmentCoherenceIssue::SocialClassHeadgearMismatch);
        }
        if matches!(class, SongSocialClass::Monk) && !matches!(self.headgear, 9 | 8 | 3 | 0) {
            return Some(GarmentCoherenceIssue::SocialClassHeadgearMismatch);
        }

        // 5. Gender × Footwear
        if matches!(gender, GenderPresentation::Masculine)
            && matches!(footwear, SongFootwearArch::EmbroideredCourtShoe)
        {
            return Some(GarmentCoherenceIssue::MaleCourtFootwear);
        }
        if matches!(gender, GenderPresentation::Feminine)
            && matches!(footwear, SongFootwearArch::HeavyIronWarBoot)
        {
            return Some(GarmentCoherenceIssue::FemaleWarBoot);
        }
        if matches!(gender, GenderPresentation::Feminine)
            && matches!(self.outer_robe, 10 | 11)
            && matches!(footwear, SongFootwearArch::OfficialLeatherBoot)
        {
            return Some(GarmentCoherenceIssue::DressWithOfficialBoot);
        }

        // 6. Social Class × Footwear
        if matches!(footwear, SongFootwearArch::HeavyIronWarBoot)
            && !matches!(class, SongSocialClass::Constable)
        {
            return Some(GarmentCoherenceIssue::SocialClassFootwearMismatch);
        }
        if matches!(footwear, SongFootwearArch::OfficialLeatherBoot)
            && matches!(class, SongSocialClass::Peasant | SongSocialClass::Monk)
        {
            return Some(GarmentCoherenceIssue::SocialClassFootwearMismatch);
        }
        if matches!(footwear, SongFootwearArch::WovenStrawSandal)
            && matches!(class, SongSocialClass::Noble)
        {
            return Some(GarmentCoherenceIssue::SocialClassFootwearMismatch);
        }
        if matches!(footwear, SongFootwearArch::EmbroideredCourtShoe)
            && matches!(
                class,
                SongSocialClass::Peasant | SongSocialClass::Monk | SongSocialClass::Constable
            )
        {
            return Some(GarmentCoherenceIssue::SocialClassFootwearMismatch);
        }

        // 7. Social Class × Fabric Weave
        if matches!(weave, SongFabricWeave::LamellarIron)
            && !matches!(class, SongSocialClass::Constable)
        {
            return Some(GarmentCoherenceIssue::SocialClassFabricMismatch);
        }
        if matches!(weave, SongFabricWeave::MonasticWool) && !matches!(class, SongSocialClass::Monk)
        {
            return Some(GarmentCoherenceIssue::SocialClassFabricMismatch);
        }
        if matches!(weave, SongFabricWeave::SongJinBrocade)
            && matches!(class, SongSocialClass::Peasant | SongSocialClass::Monk)
        {
            return Some(GarmentCoherenceIssue::SocialClassFabricMismatch);
        }
        if matches!(weave, SongFabricWeave::HempHomespun) && matches!(class, SongSocialClass::Noble)
        {
            return Some(GarmentCoherenceIssue::SocialClassFabricMismatch);
        }

        None
    }

    /// Returns `true` iff this citizen passes every Northern Song gender, garment, headgear,
    /// footwear, fabric, and social-class coherence rule.
    #[inline]
    pub const fn check_garment_footwear_coherence(&self) -> bool {
        self.first_coherence_issue().is_none()
    }

    /// Evaluates full `v2.1` coherence including `SynthesisOptions` frontier attire policy,
    /// chronological age bounds, and `45°` A-pose calibration flag.
    #[inline]
    pub const fn check_coherence_with_options(&self, opts: SynthesisOptions) -> bool {
        let (lo, hi) = opts.clamped_age_bounds();
        let age_ok = self.age_years >= lo && self.age_years <= hi;
        let frontier_ok = opts.allow_frontier_nomad_attire || !self.has_frontier_nomad_attire();
        let apose_ok = !opts.enforce_45deg_apose_calibration
            || (self.rig_profile_flags & RIG_FLAG_APOSE_45_CALIBRATED) != 0;
        self.check_garment_footwear_coherence() && age_ok && frontier_ok && apose_ok
    }

    /// Computes this citizen's pure-integer `45.0°` A-pose corrective rig calibration.
    #[inline]
    pub const fn a_pose_calibration_45(&self) -> APoseCalibration45 {
        APoseCalibration45::for_dna(self)
    }

    /// Synthesizes `10,000` citizens spanning all 31 Song regions, 8 social classes, and 3 gender
    /// presentations under `opts` and audits historical garment/footwear/social-class coherence.
    pub fn audit_synthesis_coherence_10k(
        seed: u64,
        opts: SynthesisOptions,
    ) -> SynthesisCoherenceAudit10k {
        audit_synthesis_coherence_10k(seed, opts)
    }
}

/// Deterministic `10,000`-citizen `CharGen-ECS v2.1` coherence audit across all 31 Song regions,
/// all 8 social classes, and all 3 gender presentations.
///
/// Proves **`0 / 10,000`** garment/headgear/footwear/social-class mismatches under
/// [`SynthesisOptions::historical_song_strict`] while catching real mismatches when the coherence
/// guard is disabled (`SynthesisOptions::unconstrained_legacy`).
pub fn audit_synthesis_coherence_10k(
    seed: u64,
    opts: SynthesisOptions,
) -> SynthesisCoherenceAudit10k {
    let total = COHERENCE_AUDIT_COHORT_SIZE as u32;
    let (age_lo, age_hi) = opts.clamped_age_bounds();
    let age_span = u64::from(age_hi - age_lo) + 1;

    let mut coherent_count = 0u32;
    let mut mismatch_count = 0u32;
    let mut garment_mismatches = 0u32;
    let mut headgear_mismatches = 0u32;
    let mut footwear_mismatches = 0u32;
    let mut fabric_class_mismatches = 0u32;
    let mut frontier_policy_violations = 0u32;
    let mut age_bound_violations = 0u32;
    let mut apose_flag_violations = 0u32;

    let mut unique_dnas: FxHashSet<u64> = FxHashSet::default();
    let mut visual_bucket_counts: FxHashMap<u16, u32> = FxHashMap::default();
    let mut hb = StateHash::builder();
    hb.bytes(b"RESIDENT_DNA_V21_COHERENCE_10K")
        .u64(seed)
        .u8(u8::from(opts.enforce_historical_gender_garment_coherence))
        .u8(u8::from(opts.allow_frontier_nomad_attire))
        .u8(u8::from(opts.enforce_45deg_apose_calibration))
        .u8(age_lo)
        .u8(age_hi);

    for idx in 0..COHERENCE_AUDIT_COHORT_SIZE {
        let cid = idx as u32;
        let region_id = (idx % usize::from(SONG_REGION_COUNT)) as u8;
        let h = mix_u64(seed ^ (u64::from(cid).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let social_class = SongSocialClass::from_u8((idx + (h as usize)) as u8);
        let gender = match (h >> 8) % 100 {
            0..=46 => GenderPresentation::Feminine,
            47..=93 => GenderPresentation::Masculine,
            _ => GenderPresentation::Androgynous,
        };
        let age_years = age_lo + ((h >> 16) % age_span) as u8;

        let dna = ResidentDNA::from_seed_with_options(
            seed,
            cid,
            region_id,
            social_class,
            gender,
            age_years,
            opts,
        );
        dna.write_hash(&mut hb);
        unique_dnas.insert(dna.dna_hash);
        *visual_bucket_counts
            .entry(dna.visual_wardrobe_soma_bucket())
            .or_insert(0) += 1;

        let mut had_violation = false;
        if let Some(issue) = dna.first_coherence_issue() {
            had_violation = true;
            match issue {
                GarmentCoherenceIssue::MaleFeminineRobe
                | GarmentCoherenceIssue::FemaleMasculineRobe
                | GarmentCoherenceIssue::SocialClassRobeMismatch => garment_mismatches += 1,
                GarmentCoherenceIssue::MaleFeminineHeadgear
                | GarmentCoherenceIssue::FemaleMasculineHeadgear
                | GarmentCoherenceIssue::SocialClassHeadgearMismatch => headgear_mismatches += 1,
                GarmentCoherenceIssue::MaleCourtFootwear
                | GarmentCoherenceIssue::FemaleWarBoot
                | GarmentCoherenceIssue::DressWithOfficialBoot
                | GarmentCoherenceIssue::SocialClassFootwearMismatch => footwear_mismatches += 1,
                GarmentCoherenceIssue::SocialClassFabricMismatch
                | GarmentCoherenceIssue::InvalidHairOrFacialHair
                | GarmentCoherenceIssue::CatalogIndexOutOfRange
                | GarmentCoherenceIssue::PigmentCollision => fabric_class_mismatches += 1,
            }
        }
        if !opts.allow_frontier_nomad_attire && dna.has_frontier_nomad_attire() {
            had_violation = true;
            frontier_policy_violations += 1;
        }
        if dna.age_years < age_lo || dna.age_years > age_hi {
            had_violation = true;
            age_bound_violations += 1;
        }
        if opts.enforce_45deg_apose_calibration
            && (dna.rig_profile_flags & RIG_FLAG_APOSE_45_CALIBRATED) == 0
        {
            had_violation = true;
            apose_flag_violations += 1;
        }

        if had_violation {
            mismatch_count += 1;
        } else {
            coherent_count += 1;
        }
    }

    let unique_dna_count = unique_dnas.len() as u32;
    let bucket_vec: Vec<u32> = visual_bucket_counts.values().copied().collect();
    let wardrobe_soma_entropy_milli_bits = shannon_entropy_milli_bits(&bucket_vec);
    let passes_zero_mismatch_gate = mismatch_count == 0
        && coherent_count == total
        && unique_dna_count == total
        && wardrobe_soma_entropy_milli_bits > MIN_ENTROPY_MILLI_BITS;

    hb.u32(coherent_count)
        .u32(mismatch_count)
        .u32(unique_dna_count)
        .u32(wardrobe_soma_entropy_milli_bits)
        .u8(u8::from(passes_zero_mismatch_gate));

    SynthesisCoherenceAudit10k {
        seed,
        options: opts,
        total_synthesized: total,
        coherent_count,
        mismatch_count,
        garment_mismatches,
        headgear_mismatches,
        footwear_mismatches,
        fabric_class_mismatches,
        frontier_policy_violations,
        age_bound_violations,
        apose_flag_violations,
        unique_dna_count,
        wardrobe_soma_entropy_milli_bits,
        passes_zero_mismatch_gate,
        state_hash: hb.finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m98_resident_dna_is_exact_64_bytes_and_deterministic() {
        assert_eq!(core::mem::size_of::<ResidentDNA>(), 64);
        assert_eq!(core::mem::align_of::<ResidentDNA>(), 8);

        let a = ResidentDNA::derive(
            0x0098_1082,
            42,
            13,
            SongSocialClass::Scholar,
            GenderPresentation::Masculine,
            34,
        );
        let b = ResidentDNA::derive(
            0x0098_1082,
            42,
            13,
            SongSocialClass::Scholar,
            GenderPresentation::Masculine,
            34,
        );
        assert_eq!(a, b, "ResidentDNA must be bit-exact deterministic");
        assert_eq!(a.to_le_bytes(), b.to_le_bytes());

        let c = ResidentDNA::derive(
            0x0098_1082,
            43,
            13,
            SongSocialClass::Scholar,
            GenderPresentation::Masculine,
            34,
        );
        assert_ne!(a.dna_hash, c.dna_hash, "Distinct citizens must diverge");
        assert!(a.height_mm >= 1_460 && a.height_mm <= 1_960);
        assert!(a.shoulder_bps >= 8_200 && a.shoulder_bps <= 12_200);
        assert!(a.waist_bps >= 8_000 && a.waist_bps <= 12_500);
        assert!(a.limb_ratio_bps >= 9_000 && a.limb_ratio_bps <= 11_200);
    }

    #[test]
    fn m98_rig_72_and_facs_24_and_age_morphology_invariants() {
        // Verify 72-joint schema is a valid rooted tree with unique joint names
        assert_eq!(SONG_RIG_72_SCHEMA.len(), 72);
        let mut names = FxHashSet::default();
        let mut finger_joints = 0usize;
        let mut cranio_joints = 0usize;
        for (i, j) in SONG_RIG_72_SCHEMA.iter().enumerate() {
            assert_eq!(usize::from(j.index), i);
            assert!(names.insert(j.name), "Duplicate joint name: {}", j.name);
            if i == 0 {
                assert_eq!(j.parent, -1);
            } else {
                assert!(
                    j.parent >= 0 && (j.parent as usize) < i,
                    "Joint {} has invalid parent {}",
                    j.name,
                    j.parent
                );
            }
            match j.group {
                SongJointGroup::FingersLeft | SongJointGroup::FingersRight => finger_joints += 1,
                SongJointGroup::CraniofacialEyeJawBrow => cranio_joints += 1,
                _ => {}
            }
        }
        assert_eq!(finger_joints, 30, "10 fingers × 3 phalanges = 30 joints");
        assert_eq!(
            cranio_joints, 9,
            "Jaw + 2 eyes + 2 eyelids + 4 brows = 9 joints"
        );

        // Verify age cohort monotonic wrinkle, hair greying, and posture stoop progression
        let youth = ResidentDNA::derive(
            42,
            7,
            5,
            SongSocialClass::Artisan,
            GenderPresentation::Masculine,
            16,
        );
        let elder = ResidentDNA::derive(
            42,
            7,
            5,
            SongSocialClass::Artisan,
            GenderPresentation::Masculine,
            76,
        );
        assert_eq!(youth.age_cohort(), AgeCohort::Youth);
        assert_eq!(elder.age_cohort(), AgeCohort::Elder);
        assert!(
            elder.wrinkle_depth_u8 > youth.wrinkle_depth_u8 + 100,
            "Elder wrinkles ({}) must exceed youth ({})",
            elder.wrinkle_depth_u8,
            youth.wrinkle_depth_u8
        );
        assert!(
            elder.hair_grey_u8 > youth.hair_grey_u8 + 100,
            "Elder hair greying ({}) must exceed youth ({})",
            elder.hair_grey_u8,
            youth.hair_grey_u8
        );
        assert!(
            elder.posture_stoop_bps > youth.posture_stoop_bps + 600,
            "Elder posture stoop ({}) must exceed youth ({})",
            elder.posture_stoop_bps,
            youth.posture_stoop_bps
        );

        // Verify 72-joint rig expansion & 24-ch FACS clamping across all moods
        let rig = elder.rig_72_descriptor();
        assert_eq!(rig.joint_count, 72);
        assert!(rig.thigh_len_mm > 300 && rig.shin_len_mm > 300);
        for c in rig.finger_curl_bps {
            assert!(c <= 10_000);
        }
        let wb = elder.wardrobe_descriptor();
        assert_ne!(
            wb.primary_pigment.index, wb.trim_pigment.index,
            "Primary and trim Song dyes must remain distinct"
        );

        for mood_idx in 0..6u8 {
            let facs = elder.evaluate_facs_24(FacsMood::from_u8(mood_idx), 6_500, 4_200);
            assert_eq!(facs.weights_bps.len(), 24);
            for w in facs.weights_bps {
                assert!(w <= 10_000, "FACS channel exceeded 10_000 bps: {w}");
            }
            let hm10 = facs.to_hm08_10_bps();
            assert_eq!(hm10.len(), 10);
            assert!(hm10[0] >= 6_000, "Blink must map into HM08 channel 0");
            assert!(hm10[2] >= 4_000, "Speech jaw must map into HM08 channel 2");
        }
    }

    #[test]
    fn m98_integer_shannon_entropy_matches_exact_analytical_values() {
        assert_eq!(shannon_entropy_milli_bits(&[100]), 0);
        assert!((shannon_entropy_milli_bits(&[50, 50]) as i32 - 1_000).abs() <= 2);
        assert!((shannon_entropy_milli_bits(&[33, 33, 33, 33]) as i32 - 2_000).abs() <= 2);
        assert!((shannon_entropy_milli_bits(&[10; 16]) as i32 - 4_000).abs() <= 2);
        assert!((shannon_entropy_milli_bits(&[10; 32]) as i32 - 5_000).abs() <= 2);
        assert!((shannon_entropy_milli_bits(&[10; 64]) as i32 - 6_000).abs() <= 2);
    }

    #[test]
    fn m98_regional_132_cohort_breaks_4_clone_bottleneck_with_high_entropy() {
        let audit1 = CharGenCohortAudit::audit_regional_132(42);
        let audit2 = CharGenCohortAudit::audit_regional_132(42);
        assert_eq!(
            audit1, audit2,
            "132-citizen cohort audit must be bit-exact deterministic"
        );
        assert_eq!(audit1.total_citizens, 132);
        assert_eq!(
            audit1.unique_dna_count, 132,
            "All 132 regional citizens must have unique 64B ResidentDNA hashes"
        );
        assert_eq!(audit1.max_dna_clone_cluster, 1);
        assert_eq!(audit1.unique_regions_covered, SONG_REGION_COUNT);
        assert_eq!(audit1.active_72j_rigs, 132);
        assert_eq!(audit1.active_facs_channels, 132 * 24);
        assert!(
            audit1.wardrobe_soma_entropy_milli_bits > MIN_ENTROPY_MILLI_BITS,
            "Visual wardrobe+somatotype entropy ({} milli-bits) must exceed 4.500 bits",
            audit1.wardrobe_soma_entropy_milli_bits
        );
        assert!(
            audit1.passes_diversity_gate,
            "132 regional cohort failed diversity gate: {}",
            audit1.summary_en_zh()
        );
        let summary = audit1.summary_en_zh();
        println!("[m98_regional_132] {summary}");
        assert!(summary.starts_with("CharGen-ECS v2.0 Audit"));
        assert!(summary.contains("132/132 unique DNA"));
        assert!(summary.contains("PASS"));
    }

    #[test]
    fn m98_soa_10k_citizen_stress_audit_deterministic_and_unique() {
        let cohort_a = ResidentDNA::generate_soa_cohort(1082, 10_000);
        let cohort_b = ResidentDNA::generate_soa_cohort(1082, 10_000);
        assert_eq!(cohort_a.len(), 10_000);
        assert_eq!(
            cohort_a.len() * core::mem::size_of::<ResidentDNA>(),
            640_000,
            "10,000 citizens must occupy exactly 640 KB"
        );
        let audit_a = CharGenCohortAudit::audit_roster(&cohort_a);
        let audit_b = CharGenCohortAudit::audit_roster(&cohort_b);
        assert_eq!(audit_a.state_hash, audit_b.state_hash);
        assert_eq!(audit_a.unique_dna_count, 10_000);
        assert_eq!(audit_a.max_dna_clone_cluster, 1);
        assert!(
            audit_a.wardrobe_soma_entropy_milli_bits > 7_000,
            "10k SoA cohort should approach saturated visual bucket entropy (>7.0 bits), got {}",
            audit_a.wardrobe_soma_entropy_milli_bits
        );
        assert!(audit_a.passes_diversity_gate);
        println!("[m98_soa_10k] {}", audit_a.summary_en_zh());
    }

    #[test]
    fn m98_anti_tautology_negative_control_rejects_naive_4_clone_roster() {
        // Control A: Literal 4-clone HM08 baseline (4 archetypes repeated 33x each = 132 citizens)
        let templates = [
            ResidentDNA::derive(
                42,
                0,
                5,
                SongSocialClass::Performer,
                GenderPresentation::Feminine,
                22,
            ),
            ResidentDNA::derive(
                42,
                1,
                5,
                SongSocialClass::Scholar,
                GenderPresentation::Masculine,
                28,
            ),
            ResidentDNA::derive(
                42,
                2,
                5,
                SongSocialClass::Merchant,
                GenderPresentation::Masculine,
                40,
            ),
            ResidentDNA::derive(
                42,
                3,
                5,
                SongSocialClass::Constable,
                GenderPresentation::Masculine,
                35,
            ),
        ];
        let literal_4_clones: Vec<ResidentDNA> = (0..REGIONAL_COHORT_SIZE)
            .map(|i| templates[i % 4])
            .collect();
        let audit_literal = CharGenCohortAudit::audit_roster(&literal_4_clones);
        assert!(
            !audit_literal.passes_diversity_gate,
            "Anti-tautology gate MUST reject a literal 4-clone HM08 roster!"
        );
        assert_eq!(audit_literal.unique_dna_count, 4);
        assert_eq!(audit_literal.max_dna_clone_cluster, 33);
        assert!(
            audit_literal.wardrobe_soma_entropy_milli_bits <= 2_005,
            "4-clone roster entropy must stay <= 2.0 bits, got {}",
            audit_literal.wardrobe_soma_entropy_milli_bits
        );

        // Control B: Deceptive ID-salted 4-clone roster (unique citizen_id + unique dna_hash,
        // yet identical 4 visual wardrobe/somatotype silhouettes — defeats proxy-critic gaming!)
        let mut salted_4_clones = literal_4_clones;
        for (i, dna) in salted_4_clones.iter_mut().enumerate() {
            dna.citizen_id = i as u32;
            dna.dna_hash = mix_u64(0xDEAD_BEEF ^ (i as u64));
        }
        let audit_salted = CharGenCohortAudit::audit_roster(&salted_4_clones);
        assert_eq!(audit_salted.unique_dna_count, 132);
        assert!(
            !audit_salted.passes_diversity_gate,
            "Anti-tautology gate MUST ALSO reject ID-salted 4-clone rosters via visual entropy & clone cluster!"
        );
        assert!(audit_salted.wardrobe_soma_entropy_milli_bits <= 2_005);
        assert_eq!(audit_salted.max_visual_clone_cluster, 33);
    }

    #[test]
    fn m106_v21_synthesis_options_strict_achieves_zero_of_10k_mismatches() {
        assert_eq!(core::mem::size_of::<ResidentDNA>(), 64);
        assert_eq!(core::mem::align_of::<ResidentDNA>(), 8);

        let strict = SynthesisOptions::historical_song_strict();
        let audit_a = audit_synthesis_coherence_10k(1082, strict);
        let audit_b = ResidentDNA::audit_synthesis_coherence_10k(1082, strict);
        assert_eq!(
            audit_a, audit_b,
            "10k coherence audit must be deterministic"
        );
        assert_eq!(audit_a.total_synthesized, 10_000);
        assert_eq!(audit_a.coherent_count, 10_000);
        assert_eq!(
            audit_a.mismatch_count,
            0,
            "Strict Song v2.1 synthesis MUST achieve exact 0/10,000 mismatches: {}",
            audit_a.summary_en_zh()
        );
        assert_eq!(audit_a.frontier_policy_violations, 0);
        assert_eq!(audit_a.age_bound_violations, 0);
        assert_eq!(audit_a.apose_flag_violations, 0);
        assert_eq!(audit_a.unique_dna_count, 10_000);
        assert!(
            audit_a.wardrobe_soma_entropy_milli_bits > 6_000,
            "Strict v2.1 10k cohort must retain high visual entropy (>6.0 bits), got {}",
            audit_a.wardrobe_soma_entropy_milli_bits
        );
        assert!(audit_a.passes_zero_mismatch_gate);
        println!("[m106_v21_strict_10k] {}", audit_a.summary_en_zh());

        // Frontier caravan policy also achieves 0/10,000 mismatches while allowing nomad attire.
        let frontier = SynthesisOptions::frontier_caravan();
        let audit_frontier = audit_synthesis_coherence_10k(1082, frontier);
        assert_eq!(audit_frontier.mismatch_count, 0);
        assert!(audit_frontier.passes_zero_mismatch_gate);
        assert_ne!(audit_frontier.state_hash, audit_a.state_hash);
    }

    #[test]
    fn m106_v21_anti_tautology_negative_control_coherence_guard_and_injected_dna() {
        // Negative Control 1: Disabling coherence guard MUST expose genuine v2.0 mismatches.
        let unconstrained = SynthesisOptions::unconstrained_legacy();
        let legacy_audit = audit_synthesis_coherence_10k(1082, unconstrained);
        assert!(
            !legacy_audit.passes_zero_mismatch_gate,
            "Anti-tautology failure: unconstrained legacy synthesis MUST fail 0/10k gate"
        );
        assert!(
            legacy_audit.mismatch_count > 1_000,
            "Unconstrained 10k synthesis should expose >1,000 real Song coherence mismatches, got {}",
            legacy_audit.mismatch_count
        );
        assert!(legacy_audit.footwear_mismatches > 0);
        assert!(legacy_audit.garment_mismatches > 0);
        assert!(legacy_audit.headgear_mismatches > 0);
        println!("[m106_v21_neg_legacy] {}", legacy_audit.summary_en_zh());

        // Negative Control 2: Injecting invalid male-chignon, male court footwear, male Ruqun,
        // non-monk Kasaya, and non-constable iron war boots MUST each fail coherence check.
        let base_male_scholar = ResidentDNA::from_seed_with_options(
            42,
            7,
            24,
            SongSocialClass::Scholar,
            GenderPresentation::Masculine,
            34,
            SynthesisOptions::historical_song_strict(),
        );
        assert!(base_male_scholar.check_garment_footwear_coherence());
        assert!(
            base_male_scholar
                .check_coherence_with_options(SynthesisOptions::historical_song_strict())
        );

        let mut bad_chignon = base_male_scholar;
        bad_chignon.headgear = 10; // Silk Ribbon Chignon (feminine)
        assert!(
            !bad_chignon.check_garment_footwear_coherence(),
            "Masculine citizen with feminine chignon MUST fail coherence check"
        );
        assert_eq!(
            bad_chignon.first_coherence_issue(),
            Some(GarmentCoherenceIssue::MaleFeminineHeadgear)
        );

        let mut bad_court_bun = base_male_scholar;
        bad_court_bun.headgear = 14; // Pearl-Pinned Court Bun (feminine)
        assert!(!bad_court_bun.check_garment_footwear_coherence());
        assert_eq!(
            bad_court_bun.first_coherence_issue(),
            Some(GarmentCoherenceIssue::MaleFeminineHeadgear)
        );

        let mut bad_court_shoe = base_male_scholar;
        bad_court_shoe.footwear = SongFootwearArch::EmbroideredCourtShoe as u8;
        assert!(
            !bad_court_shoe.check_garment_footwear_coherence(),
            "Masculine citizen with feminine embroidered court shoe MUST fail coherence check"
        );
        assert_eq!(
            bad_court_shoe.first_coherence_issue(),
            Some(GarmentCoherenceIssue::MaleCourtFootwear)
        );

        let mut bad_skirt = base_male_scholar;
        bad_skirt.outer_robe = 10; // Ruqun Pleated Jacket-Skirt
        assert!(!bad_skirt.check_garment_footwear_coherence());
        assert_eq!(
            bad_skirt.first_coherence_issue(),
            Some(GarmentCoherenceIssue::MaleFeminineRobe)
        );

        let mut bad_kasaya = base_male_scholar;
        bad_kasaya.outer_robe = 9; // Kasaya Monastic Mantle on non-Monk
        assert!(!bad_kasaya.check_garment_footwear_coherence());
        assert_eq!(
            bad_kasaya.first_coherence_issue(),
            Some(GarmentCoherenceIssue::SocialClassRobeMismatch)
        );

        let mut bad_war_boot = base_male_scholar;
        bad_war_boot.footwear = SongFootwearArch::HeavyIronWarBoot as u8;
        assert!(!bad_war_boot.check_garment_footwear_coherence());
        assert_eq!(
            bad_war_boot.first_coherence_issue(),
            Some(GarmentCoherenceIssue::SocialClassFootwearMismatch)
        );
    }

    #[test]
    fn m106_v21_apose_45_corrective_math_matches_report75_pure_integer() {
        let canon = APoseCalibration45::canonical();
        assert_eq!(canon.shoulder_abduction_mrad, 785);
        assert!(canon.is_valid_45deg_calibration());

        // Exact Report-75 parity: relaxed standing (76.0° = 760 decidegrees) -> (+31.0°, 0.7699 = 7_699 bps).
        let (delta_76, corr_76) = APoseCalibration45::compute_shoulder_corrective_bps(
            APOSE_45_RELAXED_STANDING_DROP_DEG_X10,
        );
        assert_eq!(delta_76, 310);
        assert_eq!(corr_76, 7_699);

        // Zero corrective at/above 45° A-pose rest; full 10_000 bps at 90° full adduction; clamped beyond ±90°.
        assert_eq!(
            APoseCalibration45::compute_shoulder_corrective_bps(0),
            (-450, 0)
        );
        assert_eq!(
            APoseCalibration45::compute_shoulder_corrective_bps(450),
            (0, 0)
        );
        assert_eq!(
            APoseCalibration45::compute_shoulder_corrective_bps(900),
            (450, 10_000)
        );
        assert_eq!(
            APoseCalibration45::compute_shoulder_corrective_bps(1_800),
            (450, 10_000)
        );
        assert_eq!(
            APoseCalibration45::compute_shoulder_corrective_bps(-1_800),
            (-1_350, 0)
        );

        // Strict monotonicity across (45.0°, 90.0°] in 1° increments.
        let mut prev = 0u16;
        for deg_x10 in (460..=900).step_by(10) {
            let (_, corr) = APoseCalibration45::compute_shoulder_corrective_bps(deg_x10);
            assert!(
                corr > prev,
                "Deltoid corrective must strictly increase at {} deg_x10 ({} <= {})",
                deg_x10,
                corr,
                prev
            );
            prev = corr;
        }
        assert_eq!(prev, 10_000);

        // Milliradian counterpart anchored at 785 mrad matches at relaxed standing (~1326 mrad = 76°).
        let (delta_mrad, corr_mrad) = canon.compute_shoulder_corrective_mrad(1_326);
        assert_eq!(delta_mrad, 541);
        assert!(
            (i32::from(corr_mrad) - 7_699).abs() <= 5,
            "mrad corrective ({corr_mrad}) must match Report-75 7_699 bps within 0.05%"
        );

        // Per-citizen DNA calibration respects footwear heel elevation + unclamped sole guard.
        let constable = ResidentDNA::from_seed_with_options(
            1082,
            19,
            22,
            SongSocialClass::Constable,
            GenderPresentation::Masculine,
            32,
            SynthesisOptions::historical_song_strict(),
        );
        let cal = constable.a_pose_calibration_45();
        assert_eq!(cal.shoulder_abduction_mrad, 785);
        assert!(cal.is_valid_45deg_calibration());
        assert_eq!(
            cal.sole_plane_offset_mm,
            constable.footwear_arch().heel_height_mm() as i16 + APOSE_45_SOLE_GUARD_MM
        );
    }

    #[test]
    fn w9_seasonal_attire_palettes_are_deterministic_distinct_and_historically_valid() {
        let roster = ResidentDNA::generate_regional_cohort_132(1082);
        let mut winter_primaries = FxHashSet::default();
        let mut summer_primaries = FxHashSet::default();
        let mut work_primaries = FxHashSet::default();
        let mut regional_accents = FxHashSet::default();

        for dna in &roster {
            let w = dna.winter_cloak_palette();
            let s = dna.summer_gauze_palette();
            let k = dna.work_tunic_palette();

            // Bit-exact determinism between free functions and inherent methods
            assert_eq!(w, winter_cloak_palette(dna));
            assert_eq!(s, summer_gauze_palette(dna));
            assert_eq!(k, work_tunic_palette(dna));
            assert_eq!(w.regional_accent, dna.regional_accent_pigment());
            assert_eq!(s.regional_accent, dna.regional_accent_pigment());
            assert_eq!(k.regional_accent, dna.regional_accent_pigment());

            // Valid palette indices, distinct primary vs trim, bounded bps parameters
            for pal in [w, s, k] {
                assert!(pal.primary_pigment.index < 32);
                assert!(pal.trim_pigment.index < 32);
                assert!(pal.regional_accent.index < 32);
                assert_ne!(
                    pal.primary_pigment.index, pal.trim_pigment.index,
                    "Seasonal attire primary and trim dyes must remain distinct"
                );
                assert!(pal.mantle_tint_bps > 0 && pal.mantle_tint_bps <= 10_000);
                assert!(pal.sheen_bps <= 10_000);
                assert!(pal.roughness_bps <= 10_000);
            }

            // Summer gauze must read noticeably brighter & airier than deep winter cloaks
            assert!(
                s.primary_luma_u8() > w.primary_luma_u8(),
                "Summer gauze luma ({}) must exceed winter cloak luma ({}) for citizen {}",
                s.primary_luma_u8(),
                w.primary_luma_u8(),
                dna.citizen_id
            );

            winter_primaries.insert(w.primary_pigment.index);
            summer_primaries.insert(s.primary_pigment.index);
            work_primaries.insert(k.primary_pigment.index);
            regional_accents.insert(w.regional_accent.index);
        }

        // Across 132 citizens spanning all 31 regions, seasonal palettes must maintain strong diversity
        assert!(
            winter_primaries.len() >= 8,
            "Expected >= 8 distinct winter cloak dyes, got {}",
            winter_primaries.len()
        );
        assert!(
            summer_primaries.len() >= 6,
            "Expected >= 6 distinct summer gauze dyes, got {}",
            summer_primaries.len()
        );
        assert!(
            work_primaries.len() >= 5,
            "Expected >= 5 distinct work tunic dyes, got {}",
            work_primaries.len()
        );
        assert!(
            regional_accents.len() >= 18,
            "Expected >= 18 distinct regional accent dyes across 31 regions, got {}",
            regional_accents.len()
        );
        // Verify 64-byte single-cache-line ResidentDNA layout remains strictly untouched
        assert_eq!(core::mem::size_of::<ResidentDNA>(), 64);
    }
}
