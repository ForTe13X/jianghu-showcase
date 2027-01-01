//! Wave-16 (`M124`) Track `W16-2` — Houdini 22.0.508 Indie Battle VFX Catalog & Weapon Spectral Profiles.
//!
//! Typed manifest loader, SHA-256 & RGBA8 dimension verifier, and 7-weapon spectral color/flow
//! profile registry shared across `jianghu_client`'s `wuxia_blade_ribbon.wesl`,
//! `wuxia_shockwave_refract.wesl`, `vfx/trail.rs`, and `sota_vfx` plumes.

use super::{bounded, require, rgba8_png};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::{
    io,
    path::{Path, PathBuf},
};

/// Repo-relative tracked directory containing Houdini 22.0.508 Indie battle VFX bakes.
pub const BATTLE_VFX_DIR_REL: &str = "rust/assets/vfx/battle";
/// Bevy `AssetServer` prefix for battle VFX textures.
pub const BATTLE_VFX_ASSET_PREFIX: &str = "vfx/battle";
/// Manifest filename inside [`BATTLE_VFX_DIR_REL`].
pub const BATTLE_VFX_MANIFEST_FILE: &str = "battle_vfx_manifest.json";
/// Hard decoded RGBA8 GPU VRAM budget (MiB) across all 7 battle VFX sets (12 core + 3 FORMA).
pub const MAX_BATTLE_VFX_VRAM_MIB: f64 = 16.0;

pub const BLADE_SLASH_INK_FLOW_PNG: &str = "blade_slash_ink_flow.png";
pub const BLADE_SLASH_FLOW_UV_PNG: &str = "blade_slash_flow_uv.png";
pub const EVADE_WIND_SHEAR_ATLAS_PNG: &str = "evade_wind_shear_atlas.png";
pub const EVADE_WIND_SHEAR_FLOW_PNG: &str = "evade_wind_shear_flow.png";
pub const PARRY_CLASH_SPARKS_ATLAS_PNG: &str = "parry_clash_sparks_atlas.png";
pub const QI_SHOCKWAVE_REFRACT_PNG: &str = "qi_shockwave_refract.png";
pub const BATTLE_EMBER_WAKE_6WAY_PNG: &str = "battle_ember_wake_6way.png";
pub const BATTLE_EMBER_WAKE_6WAY_NEG_PNG: &str = "battle_ember_wake_6way_neg.png";
pub const BATTLE_EMBER_WAKE_FLOW_PNG: &str = "battle_ember_wake_flow.png";
pub const BATTLE_DUST_KICK_6WAY_PNG: &str = "battle_dust_kick_6way.png";
pub const BATTLE_DUST_KICK_6WAY_NEG_PNG: &str = "battle_dust_kick_6way_neg.png";
pub const BATTLE_DUST_KICK_FLOW_PNG: &str = "battle_dust_kick_flow.png";
pub const FORMA_EDGE_STREAK_EROSION_PNG: &str = "forma_edge_streak_erosion.png";
pub const FORMA_QI_TENDRILS_ALPHA_PNG: &str = "forma_qi_tendrils_alpha.png";
pub const FORMA_ANAMORPHIC_CLASH_PNG: &str = "forma_anamorphic_clash.png";

/// Canonical set of all 15 Houdini 22.0.508 Indie battle VFX textures (12 core + 3 FORMA).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BattleVfxAssetId {
    BladeSlashInkFlow,
    BladeSlashFlowUv,
    EvadeWindShearAtlas,
    EvadeWindShearFlow,
    ParryClashSparksAtlas,
    QiShockwaveRefract,
    BattleEmberWake6Way,
    BattleEmberWake6WayNeg,
    BattleEmberWakeFlow,
    BattleDustKick6Way,
    BattleDustKick6WayNeg,
    BattleDustKickFlow,
    FormaEdgeStreakErosion,
    FormaQiTendrilsAlpha,
    FormaAnamorphicClash,
}

impl BattleVfxAssetId {
    pub const ALL: [Self; 15] = [
        Self::BladeSlashInkFlow,
        Self::BladeSlashFlowUv,
        Self::EvadeWindShearAtlas,
        Self::EvadeWindShearFlow,
        Self::ParryClashSparksAtlas,
        Self::QiShockwaveRefract,
        Self::BattleEmberWake6Way,
        Self::BattleEmberWake6WayNeg,
        Self::BattleEmberWakeFlow,
        Self::BattleDustKick6Way,
        Self::BattleDustKick6WayNeg,
        Self::BattleDustKickFlow,
        Self::FormaEdgeStreakErosion,
        Self::FormaQiTendrilsAlpha,
        Self::FormaAnamorphicClash,
    ];

    #[must_use]
    pub const fn id_str(self) -> &'static str {
        match self {
            Self::BladeSlashInkFlow => "blade_slash_ink_flow",
            Self::BladeSlashFlowUv => "blade_slash_flow_uv",
            Self::EvadeWindShearAtlas => "evade_wind_shear_atlas",
            Self::EvadeWindShearFlow => "evade_wind_shear_flow",
            Self::ParryClashSparksAtlas => "parry_clash_sparks_atlas",
            Self::QiShockwaveRefract => "qi_shockwave_refract",
            Self::BattleEmberWake6Way => "battle_ember_wake_6way",
            Self::BattleEmberWake6WayNeg => "battle_ember_wake_6way_neg",
            Self::BattleEmberWakeFlow => "battle_ember_wake_flow",
            Self::BattleDustKick6Way => "battle_dust_kick_6way",
            Self::BattleDustKick6WayNeg => "battle_dust_kick_6way_neg",
            Self::BattleDustKickFlow => "battle_dust_kick_flow",
            Self::FormaEdgeStreakErosion => "forma_edge_streak_erosion",
            Self::FormaQiTendrilsAlpha => "forma_qi_tendrils_alpha",
            Self::FormaAnamorphicClash => "forma_anamorphic_clash",
        }
    }

    #[must_use]
    pub const fn filename(self) -> &'static str {
        match self {
            Self::BladeSlashInkFlow => BLADE_SLASH_INK_FLOW_PNG,
            Self::BladeSlashFlowUv => BLADE_SLASH_FLOW_UV_PNG,
            Self::EvadeWindShearAtlas => EVADE_WIND_SHEAR_ATLAS_PNG,
            Self::EvadeWindShearFlow => EVADE_WIND_SHEAR_FLOW_PNG,
            Self::ParryClashSparksAtlas => PARRY_CLASH_SPARKS_ATLAS_PNG,
            Self::QiShockwaveRefract => QI_SHOCKWAVE_REFRACT_PNG,
            Self::BattleEmberWake6Way => BATTLE_EMBER_WAKE_6WAY_PNG,
            Self::BattleEmberWake6WayNeg => BATTLE_EMBER_WAKE_6WAY_NEG_PNG,
            Self::BattleEmberWakeFlow => BATTLE_EMBER_WAKE_FLOW_PNG,
            Self::BattleDustKick6Way => BATTLE_DUST_KICK_6WAY_PNG,
            Self::BattleDustKick6WayNeg => BATTLE_DUST_KICK_6WAY_NEG_PNG,
            Self::BattleDustKickFlow => BATTLE_DUST_KICK_FLOW_PNG,
            Self::FormaEdgeStreakErosion => FORMA_EDGE_STREAK_EROSION_PNG,
            Self::FormaQiTendrilsAlpha => FORMA_QI_TENDRILS_ALPHA_PNG,
            Self::FormaAnamorphicClash => FORMA_ANAMORPHIC_CLASH_PNG,
        }
    }

    #[must_use]
    pub fn asset_path(self) -> String {
        format!("{BATTLE_VFX_ASSET_PREFIX}/{}", self.filename())
    }
}

/// All 7 historical Northern Song wuxia weapon families matching `jianghu_sim::combat_style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum WeaponFamily {
    /// Straight Sword (`剑`) — silver-azure ink crescent.
    Jian = 0,
    /// Broadsword (`大刀`) — forged-iron ember cleave.
    Dadao = 1,
    /// Spear (`枪`) — cold-steel gale thrust & sweep.
    Qiang = 2,
    /// Iron Fan (`铁扇`) — jade-ink whirlwind arc.
    Tieshan = 3,
    /// Iron Staff (`铁棍`) — bronze-earth shockwave.
    Tiegon = 4,
    /// Twin Blades (`双匕`/`双刀`) — crimson-silver twin arc.
    Shuangbi = 5,
    /// Unarmed (`空手`/`掌法`) — warm-gold qi palm burst.
    Unarmed = 6,
}

impl WeaponFamily {
    pub const ALL: [Self; 7] = [
        Self::Jian,
        Self::Dadao,
        Self::Qiang,
        Self::Tieshan,
        Self::Tiegon,
        Self::Shuangbi,
        Self::Unarmed,
    ];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Jian => "jian",
            Self::Dadao => "dadao",
            Self::Qiang => "qiang",
            Self::Tieshan => "tieshan",
            Self::Tiegon => "tiegon",
            Self::Shuangbi => "shuangbi",
            Self::Unarmed => "unarmed",
        }
    }

    #[must_use]
    pub const fn spectral_profile(self) -> WeaponSpectralProfile {
        match self {
            Self::Jian => WeaponSpectralProfile {
                family: Self::Jian,
                label: "Silver-Azure Ink (青霜剑气)",
                core_rgb: [0.92, 0.97, 1.00],
                ink_rgb: [0.16, 0.42, 0.68],
                edge_rgb: [0.05, 0.09, 0.16],
                emissive_gain: 1.55,
                flow_speed: 1.35,
                erosion_sharpness: 1.85,
                refract_strength: 0.42,
                ribbon_width_scale: 1.00,
            },
            Self::Dadao => WeaponSpectralProfile {
                family: Self::Dadao,
                label: "Forged-Iron Ember (赤铁刀罡)",
                core_rgb: [1.00, 0.84, 0.56],
                ink_rgb: [0.88, 0.32, 0.08],
                edge_rgb: [0.14, 0.07, 0.05],
                emissive_gain: 1.75,
                flow_speed: 1.15,
                erosion_sharpness: 1.60,
                refract_strength: 0.62,
                ribbon_width_scale: 1.28,
            },
            Self::Qiang => WeaponSpectralProfile {
                family: Self::Qiang,
                label: "Cold-Steel Gale (寒锋枪风)",
                core_rgb: [0.94, 0.98, 1.00],
                ink_rgb: [0.46, 0.72, 0.86],
                edge_rgb: [0.12, 0.20, 0.28],
                emissive_gain: 1.60,
                flow_speed: 1.65,
                erosion_sharpness: 2.10,
                refract_strength: 0.50,
                ribbon_width_scale: 0.92,
            },
            Self::Tieshan => WeaponSpectralProfile {
                family: Self::Tieshan,
                label: "Jade-Ink Whirlwind (翠墨扇岚)",
                core_rgb: [0.86, 0.98, 0.90],
                ink_rgb: [0.14, 0.56, 0.44],
                edge_rgb: [0.06, 0.14, 0.12],
                emissive_gain: 1.45,
                flow_speed: 1.50,
                erosion_sharpness: 1.45,
                refract_strength: 0.58,
                ribbon_width_scale: 1.15,
            },
            Self::Tiegon => WeaponSpectralProfile {
                family: Self::Tiegon,
                label: "Bronze-Earth Shock (玄铜棍震)",
                core_rgb: [0.98, 0.86, 0.62],
                ink_rgb: [0.64, 0.44, 0.22],
                edge_rgb: [0.18, 0.13, 0.08],
                emissive_gain: 1.40,
                flow_speed: 1.05,
                erosion_sharpness: 1.40,
                refract_strength: 0.74,
                ribbon_width_scale: 1.18,
            },
            Self::Shuangbi => WeaponSpectralProfile {
                family: Self::Shuangbi,
                label: "Crimson-Silver Twin Arc (绯银双锋)",
                core_rgb: [1.00, 0.92, 0.92],
                ink_rgb: [0.78, 0.16, 0.20],
                edge_rgb: [0.16, 0.04, 0.06],
                emissive_gain: 1.70,
                flow_speed: 1.75,
                erosion_sharpness: 2.25,
                refract_strength: 0.46,
                ribbon_width_scale: 0.85,
            },
            Self::Unarmed => WeaponSpectralProfile {
                family: Self::Unarmed,
                label: "Warm-Gold Qi Palm (金芒掌劲)",
                core_rgb: [1.00, 0.94, 0.72],
                ink_rgb: [0.86, 0.64, 0.20],
                edge_rgb: [0.22, 0.16, 0.06],
                emissive_gain: 1.50,
                flow_speed: 1.30,
                erosion_sharpness: 1.35,
                refract_strength: 0.68,
                ribbon_width_scale: 0.95,
            },
        }
    }
}

/// AgX-safe (`lake_return`) spectral tint, flow, erosion, and refraction profile for a weapon family.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponSpectralProfile {
    pub family: WeaponFamily,
    pub label: &'static str,
    /// Forged-steel / incandescent leading-core linear RGB.
    pub core_rgb: [f32; 3],
    /// Billowing wuxia ink-wash / qi-filament linear RGB.
    pub ink_rgb: [f32; 3],
    /// Dark sumi-ink rim / erosion edge linear RGB.
    pub edge_rgb: [f32; 3],
    /// HDR emissive multiplier (strictly bounded below AgX whiteout ceiling).
    pub emissive_gain: f32,
    /// Optical-flow UV advection rate multiplier.
    pub flow_speed: f32,
    /// Velocity-driven alpha edge erosion sharpness.
    pub erosion_sharpness: f32,
    /// Shockwave air-refraction distortion intensity.
    pub refract_strength: f32,
    /// Relative swept ribbon width multiplier.
    pub ribbon_width_scale: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChannelSummary {
    /// Normalized `[0.0..1.0]` channel minimum.
    pub min: f32,
    /// Normalized `[0.0..1.0]` channel maximum.
    pub max: f32,
    /// Normalized `[0.0..1.0]` channel mean.
    pub mean: f32,
    /// Normalized `[0.0..1.0]` channel standard deviation.
    pub std: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChannelStats {
    pub r: ChannelSummary,
    pub g: ChannelSummary,
    pub b: ChannelSummary,
    pub a: ChannelSummary,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BattleVfxAssetEntry {
    pub id: String,
    pub set: String,
    pub file: String,
    pub width: u32,
    pub height: u32,
    pub cols: u32,
    pub rows: u32,
    pub flow_scale_cell: f32,
    pub vram_bytes: u64,
    pub disk_bytes: u64,
    pub sha256: String,
    pub houdini_nodes: Vec<String>,
    pub channel_stats: ChannelStats,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct BattleVfxManifest {
    pub schema_version: u32,
    pub houdini_version: String,
    pub license_category: String,
    pub total_vram_bytes: u64,
    pub total_vram_mib: f64,
    pub assets: Vec<BattleVfxAssetEntry>,
}

/// Verified catalog handle rooted at `rust/assets/vfx/battle/`.
pub struct BattleVfxCatalog {
    folder: PathBuf,
    manifest: BattleVfxManifest,
}

impl BattleVfxCatalog {
    /// Load and validate `battle_vfx_manifest.json` from `folder`.
    pub fn open(folder: &Path) -> io::Result<Self> {
        let raw = bounded(&folder.join(BATTLE_VFX_MANIFEST_FILE), 512 * 1024)?;
        let manifest: BattleVfxManifest = serde_json::from_slice(&raw)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        require(
            manifest.schema_version == 1,
            "unknown battle VFX manifest schema",
        )?;
        require(
            manifest.houdini_version.starts_with("22."),
            "unexpected Houdini provenance version",
        )?;
        require(
            manifest.license_category == "Indie" || manifest.license_category == "Commercial",
            "battle VFX assets require commercial/Indie Houdini provenance",
        )?;
        let sum_vram: u64 = manifest.assets.iter().map(|a| a.vram_bytes).sum();
        require(
            sum_vram == manifest.total_vram_bytes,
            "battle VFX manifest total_vram_bytes mismatch",
        )?;
        let mib = sum_vram as f64 / (1024.0 * 1024.0);
        require(
            mib > 0.0 && mib <= MAX_BATTLE_VFX_VRAM_MIB,
            "battle VFX VRAM exceeds 16 MiB budget",
        )?;
        Ok(Self {
            folder: folder.to_owned(),
            manifest,
        })
    }

    #[must_use]
    pub fn manifest(&self) -> &BattleVfxManifest {
        &self.manifest
    }

    #[must_use]
    pub fn entry(&self, id: BattleVfxAssetId) -> Option<&BattleVfxAssetEntry> {
        let key = id.id_str();
        self.manifest.assets.iter().find(|a| a.id == key)
    }

    #[must_use]
    pub fn spectral_profile(family: WeaponFamily) -> WeaponSpectralProfile {
        family.spectral_profile()
    }

    /// Load, SHA-256 verify, and decode a single RGBA8 PNG from the catalog.
    pub fn load_verified(&self, id: BattleVfxAssetId) -> io::Result<RgbaImage> {
        let entry = self.entry(id).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "missing battle VFX manifest entry",
            )
        })?;
        require(
            entry.file == id.filename(),
            "unexpected battle VFX filename",
        )?;
        let path = self.folder.join(&entry.file);
        let bytes = bounded(&path, 8 * 1024 * 1024)?;
        require(
            bytes.len() as u64 == entry.disk_bytes,
            "battle VFX PNG disk_bytes mismatch",
        )?;
        let digest = sha256_hex(&bytes);
        require(digest == entry.sha256, "battle VFX PNG SHA-256 mismatch")?;
        require(
            entry.vram_bytes == u64::from(entry.width) * u64::from(entry.height) * 4,
            "battle VFX VRAM byte count mismatch",
        )?;
        require(
            entry.cols >= 1 && entry.rows >= 1 && entry.width > 0 && entry.height > 0,
            "invalid battle VFX dimensions or grid",
        )?;
        require(
            !entry.houdini_nodes.is_empty(),
            "missing Houdini node provenance",
        )?;
        for ch in [
            &entry.channel_stats.r,
            &entry.channel_stats.g,
            &entry.channel_stats.b,
            &entry.channel_stats.a,
        ] {
            require(
                ch.min.is_finite()
                    && ch.max.is_finite()
                    && ch.mean.is_finite()
                    && ch.std.is_finite()
                    && (0.0..=1.0).contains(&ch.min)
                    && (0.0..=1.0).contains(&ch.max)
                    && (0.0..=1.0).contains(&ch.mean)
                    && (0.0..=1.0).contains(&ch.std),
                "battle VFX channel_stats out of normalized [0.0..1.0] range",
            )?;
        }
        let non_const = entry.channel_stats.r.std > 0.005
            || entry.channel_stats.g.std > 0.005
            || entry.channel_stats.b.std > 0.005
            || entry.channel_stats.a.std > 0.005;
        require(non_const, "constant or blank battle VFX map detected")?;
        let img = rgba8_png(bytes, entry.width, entry.height)?;
        let raw = img.as_raw();
        let mut ch_min = [255u8; 4];
        let mut ch_max = [0u8; 4];
        for px in raw.chunks_exact(4) {
            for c in 0..4 {
                ch_min[c] = ch_min[c].min(px[c]);
                ch_max[c] = ch_max[c].max(px[c]);
            }
        }
        let pixel_varies = (0..4).any(|c| ch_max[c].saturating_sub(ch_min[c]) >= 8);
        require(
            pixel_varies,
            "decoded battle VFX RGBA8 image has constant pixels",
        )?;
        Ok(img)
    }

    /// Verify all 15 canonical battle VFX textures on disk (SHA-256, RGBA8, dimensions, entropy).
    pub fn verify_all_assets(&self) -> io::Result<u64> {
        let mut total_vram = 0u64;
        for id in BattleVfxAssetId::ALL {
            let img = self.load_verified(id)?;
            total_vram += img.as_raw().len() as u64;
        }
        require(
            total_vram == self.manifest.total_vram_bytes,
            "verified RGBA8 VRAM total differs from manifest",
        )?;
        Ok(total_vram)
    }
}

/// Self-contained FIPS 180-4 SHA-256 hex digest (zero extra crate dependencies).
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity((data.len() + 9 + 63) & !63);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in msg.chunks_exact(64) {
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (dst, add) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *dst = dst.wrapping_add(add);
        }
    }
    let mut out = String::with_capacity(64);
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for word in h {
        for shift in (0..8).rev() {
            let nib = ((word >> (shift * 4)) & 0xf) as usize;
            out.push(HEX[nib] as char);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn all_seven_weapon_spectral_profiles_are_distinct_and_agx_safe() {
        let mut seen_ink = Vec::new();
        for family in WeaponFamily::ALL {
            let p = BattleVfxCatalog::spectral_profile(family);
            assert_eq!(p.family, family);
            assert!(!p.label.is_empty());
            for rgb in [p.core_rgb, p.ink_rgb, p.edge_rgb] {
                for c in rgb {
                    assert!(
                        c.is_finite() && (0.0..=1.0).contains(&c),
                        "spectral channel out of [0,1] for {family:?}"
                    );
                }
            }
            assert!(
                p.emissive_gain >= 1.0 && p.emissive_gain <= 2.2,
                "emissive_gain out of AgX-safe range for {family:?}"
            );
            assert!(p.flow_speed > 0.5 && p.erosion_sharpness > 0.5);
            assert!(p.refract_strength > 0.1 && p.refract_strength <= 1.0);
            assert!(
                !seen_ink.contains(&p.ink_rgb),
                "duplicate ink spectral tint for {family:?}"
            );
            seen_ink.push(p.ink_rgb);
        }
    }

    #[test]
    fn battle_vfx_manifest_and_all_12_houdini22_pngs_verify_sha256_and_vram_budget() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/vfx/battle");
        let catalog = BattleVfxCatalog::open(&dir)
            .expect("rust/assets/vfx/battle/battle_vfx_manifest.json must open cleanly");
        assert_eq!(catalog.manifest().schema_version, 1);
        assert!(catalog.manifest().houdini_version.starts_with("22.0."));
        assert_eq!(catalog.manifest().license_category, "Indie");
        assert_eq!(catalog.manifest().assets.len(), BattleVfxAssetId::ALL.len());

        let total_vram = catalog
            .verify_all_assets()
            .expect("all 12 Houdini 22 battle VFX PNGs must pass SHA-256, RGBA8 & entropy checks");
        let mib = total_vram as f64 / (1024.0 * 1024.0);
        assert!(
            mib > 4.0 && mib <= MAX_BATTLE_VFX_VRAM_MIB,
            "battle VFX VRAM {mib:.3} MiB outside (4.0, {MAX_BATTLE_VFX_VRAM_MIB}] MiB"
        );
    }

    #[test]
    fn negative_control_tampered_sha256_is_rejected() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/vfx/battle");
        let mut catalog = BattleVfxCatalog::open(&dir).expect("manifest opens");
        catalog.manifest.assets[0].sha256 = "0".repeat(64);
        let err = catalog
            .load_verified(BattleVfxAssetId::BladeSlashInkFlow)
            .expect_err("tampered SHA-256 must fail load_verified");
        assert!(
            err.to_string().contains("SHA-256"),
            "unexpected error message: {err}"
        );
    }
}
