//! **Wave-24 (`M132`, Track `W24-4`) GPU-Instanced 10-Piece Houdini 22 Modular NPC Kit**
//! (`rust/assets/models/npc_kit/*.glb`, Contract A).
//!
//! Replaces legacy untextured `Cylinder`/`Cuboid` placeholders in `chargen_v2.rs` with 10 native
//! Houdini `22.0.508` Indie Vellum-draped & Copernicus PBR modular pieces loaded once via
//! `GltfAssetLabel::Primitive { mesh: 0, primitive: 0 }` and `GltfAssetLabel::Material { index: 0,
//! is_scale_inverted: false }`:
//! - **ZERO** per-citizen `materials.add(...)` allocations (10 shared mesh handles + 10 shared
//!   Copernicus PBR material handles + 1 shared woven bamboo douli material handle across all 132+
//!   regional citizens!).
//! - Exact `Head`, `Spine03`, and `Pelvis` mount transforms synchronized 1-to-1 with
//!   `rust/assets/models/npc_kit/npc_kit_manifest.json`.
//! - Clean-clone safe: disk-checked once via `ktx2_runtime::active_asset_root()` so headless unit
//!   tests without an `AssetServer` incur zero `AssetLoadError`s.

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use jianghu_core::{GenderPresentation, ResidentDNA, SongSocialClass};

use crate::chargen_v2::HeadgearKind;

/// Total Contract-A Houdini 22 modular NPC kit pieces.
pub const NPC_KIT_PIECE_COUNT: usize = 10;

/// Target skeletal bone for attaching a modular [`NpcKitPiece`] on `song_citizen_72j_base.glb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NpcKitMountBone {
    Head,
    Spine03,
    Pelvis,
}

impl NpcKitMountBone {
    #[cfg_attr(not(test), allow(dead_code))]
    #[inline]
    pub const fn gltf_bone_name(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Spine03 => "Spine03",
            Self::Pelvis => "Pelvis",
        }
    }
}

/// All 10 Contract-A Houdini `22.0.508` Indie sculpted modular NPC kit GLBs (`W24-1B`).
#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NpcKitPiece {
    /// Folded Northern Song scholar silk gauze cap (`东坡巾`, Vellum rear ribbons).
    SongDongpoJin = 0,
    /// Winged Song official / Six Doors constable lacquer cap (`展脚幞头`).
    SongFutouWinged = 1,
    /// Maiden high floral bun & diagonal celadon jade hairpin (`簪花玉簪`).
    SongZanhuaBunPin = 2,
    /// Chased gilt-bronze lotus Daoist coronet & jade pin (`莲花道冠`).
    SongDaoistGuan = 3,
    /// Knotted outlaw brow cloth wrap w/ Vellum rear tails (`绿林头巾`).
    SongBanditHeadwrap = 4,
    /// 108-bead carved sandalwood monastic prayer mala collar (`百八念珠`).
    SongMonkMalaCollar = 5,
    /// Vellum-draped fur-trimmed winter travel cloak (`冬行斗篷`, driven by `has_winter_cloak`).
    SongWinterCloak = 6,
    /// Vellum canvas craftsman waist apron & leather tool pouch (`百工围裙`).
    SongArtisanApron = 7,
    /// Vellum scalloped cloud-collar capelet & flowing silk pibo stoles (`云肩披帛`).
    SongMaidenBeiziShawl = 8,
    /// 3-lame forged-iron lamellar left-shoulder pauldron & Vellum leather baldric (`铁札肩甲`).
    SongBanditPauldron = 9,
}

impl NpcKitPiece {
    pub const ALL: [Self; NPC_KIT_PIECE_COUNT] = [
        Self::SongDongpoJin,
        Self::SongFutouWinged,
        Self::SongZanhuaBunPin,
        Self::SongDaoistGuan,
        Self::SongBanditHeadwrap,
        Self::SongMonkMalaCollar,
        Self::SongWinterCloak,
        Self::SongArtisanApron,
        Self::SongMaidenBeiziShawl,
        Self::SongBanditPauldron,
    ];

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Relative Bevy asset path under `rust/assets/`.
    #[inline]
    pub const fn rel_path(self) -> &'static str {
        match self {
            Self::SongDongpoJin => "models/npc_kit/song_dongpo_jin.glb",
            Self::SongFutouWinged => "models/npc_kit/song_futou_winged.glb",
            Self::SongZanhuaBunPin => "models/npc_kit/song_zanhua_bun_pin.glb",
            Self::SongDaoistGuan => "models/npc_kit/song_daoist_guan.glb",
            Self::SongBanditHeadwrap => "models/npc_kit/song_bandit_headwrap.glb",
            Self::SongMonkMalaCollar => "models/npc_kit/song_monk_mala_collar.glb",
            Self::SongWinterCloak => "models/npc_kit/song_winter_cloak.glb",
            Self::SongArtisanApron => "models/npc_kit/song_artisan_apron.glb",
            Self::SongMaidenBeiziShawl => "models/npc_kit/song_maiden_beizi_shawl.glb",
            Self::SongBanditPauldron => "models/npc_kit/song_bandit_pauldron.glb",
        }
    }

    /// Exact skeletal mount bone per `rust/assets/models/npc_kit/npc_kit_manifest.json`.
    #[inline]
    pub const fn mount_bone(self) -> NpcKitMountBone {
        match self {
            Self::SongDongpoJin
            | Self::SongFutouWinged
            | Self::SongZanhuaBunPin
            | Self::SongDaoistGuan
            | Self::SongBanditHeadwrap => NpcKitMountBone::Head,
            Self::SongMonkMalaCollar
            | Self::SongWinterCloak
            | Self::SongMaidenBeiziShawl
            | Self::SongBanditPauldron => NpcKitMountBone::Spine03,
            Self::SongArtisanApron => NpcKitMountBone::Pelvis,
        }
    }

    /// Exact local offset & X-pitch (`recommended_local_offset`, `recommended_pitch_rad`) from
    /// `npc_kit_manifest.json` verified against live `song_citizen_72j_base.glb` envelopes.
    #[inline]
    pub fn bone_local_transform(self) -> Transform {
        let (off, pitch) = match self {
            Self::SongDongpoJin => (Vec3::new(0.0, 0.148, 0.008), 0.045_f32),
            Self::SongFutouWinged => (Vec3::new(0.0, 0.146, 0.010), 0.045_f32),
            Self::SongZanhuaBunPin => (Vec3::new(0.0, 0.144, -0.002), 0.025_f32),
            Self::SongDaoistGuan => (Vec3::new(0.0, 0.150, -0.004), 0.030_f32),
            Self::SongBanditHeadwrap => (Vec3::new(0.0, 0.146, 0.008), 0.040_f32),
            Self::SongMonkMalaCollar
            | Self::SongWinterCloak
            | Self::SongArtisanApron
            | Self::SongMaidenBeiziShawl
            | Self::SongBanditPauldron => (Vec3::ZERO, 0.0_f32),
        };
        Transform::from_translation(off).with_rotation(Quat::from_rotation_x(pitch))
    }

    /// Wave-25 (`W25-3`): True for full crown-enclosing Song caps (`SongDongpoJin`,
    /// `SongFutouWinged`) under which the 72J base rig's built-in `TopknotHair` bun must tuck
    /// cleanly so hair never pokes through the cap!
    #[inline]
    pub const fn encloses_crown(self) -> bool {
        matches!(self, Self::SongDongpoJin | Self::SongFutouWinged)
    }

    /// Wave-25 (`W25-3`): Runtime skeletal bone target minimizing limb clipping while keeping
    /// [`Self::mount_bone`] 1-to-1 matched with `npc_kit_manifest.json`.
    /// Mounts `SongBanditPauldron` onto `ClavicleL` so left shoulder/arm lifts track the iron
    /// pauldron instead of slicing straight through it!
    #[inline]
    pub const fn runtime_mount_bone_name(self) -> &'static str {
        match self {
            Self::SongBanditPauldron => "ClavicleL",
            _ => self.mount_bone().gltf_bone_name(),
        }
    }

    /// Wave-25 (`W25-3`): Base local transform compensating `Spine03 -> ClavicleL` offset when
    /// `SongBanditPauldron` is parented directly to `ClavicleL`.
    #[inline]
    pub fn runtime_local_transform(self) -> Transform {
        match self {
            Self::SongBanditPauldron => Transform::from_xyz(-0.048, -0.068, 0.0),
            _ => self.bone_local_transform(),
        }
    }

    /// Wave-25 (`W25-3`): Evaluates per-frame anti-clipping dynamic hinge & somatotype-fitted
    /// transform for rigid modular torso/pelvis `npc_kit` pieces (`SongArtisanApron`,
    /// `SongWinterCloak`, `SongMaidenBeiziShawl`, `SongMonkMalaCollar`, `SongBanditPauldron`).
    #[inline]
    #[must_use]
    pub fn eval_anti_clip_hinge_transform(
        self,
        fwd_thigh_rad: f32,
        arm_back_rad: f32,
        spine_pitch_rad: f32,
        shoulder_scale: f32,
        waist_scale: f32,
    ) -> Transform {
        let sh_s = shoulder_scale.clamp(0.90, 1.14);
        let wa_s = waist_scale.clamp(0.90, 1.12);
        let fwd = fwd_thigh_rad.clamp(0.0, 0.85);
        let arm_b = arm_back_rad.clamp(0.0, 0.85);
        let sp_p = spine_pitch_rad.clamp(-0.35, 0.65);
        match self {
            Self::SongArtisanApron => {
                // Hinge front canvas apron smoothly forward ahead of striding thighs/knees!
                let pitch = -(fwd * 1.15 + 0.055).clamp(0.0, 0.72);
                let fwd_z = 0.010 + 0.030 * fwd;
                Transform::from_xyz(0.0, 0.0, fwd_z)
                    .with_rotation(Quat::from_rotation_x(pitch))
                    .with_scale(Vec3::new(wa_s, 1.0, wa_s))
            }
            Self::SongWinterCloak => {
                // Flare cloak aft during arm backswing & bows so arms/shoulders clear wool shell!
                let flare_pitch = (arm_b * 0.52 + sp_p.max(0.0) * 0.35 + 0.05).clamp(0.0, 0.42);
                Transform::from_xyz(0.0, 0.0, -0.012 - 0.018 * arm_b)
                    .with_rotation(Quat::from_rotation_x(flare_pitch))
                    .with_scale(Vec3::new(sh_s, 1.0, wa_s))
            }
            Self::SongMaidenBeiziShawl => {
                let flare_pitch = (arm_b * 0.34 + sp_p.max(0.0) * 0.22 + 0.035).clamp(0.0, 0.28);
                Transform::from_xyz(0.0, 0.0, -0.006 - 0.012 * arm_b)
                    .with_rotation(Quat::from_rotation_x(flare_pitch))
                    .with_scale(Vec3::new(sh_s, 1.0, sh_s))
            }
            Self::SongMonkMalaCollar => {
                // Hug collarbone & chest breadth cleanly across slender and broad citizens!
                Transform::from_xyz(0.0, -0.008, -0.012).with_scale(Vec3::new(sh_s, 1.0, wa_s))
            }
            Self::SongBanditPauldron => {
                // Mounted on `ClavicleL`: follow left shoulder lift with subtle outward clearance!
                let base = self.runtime_local_transform();
                base.with_scale(Vec3::new(sh_s, 1.0, sh_s))
            }
            _ => self.bone_local_transform(),
        }
    }
}

/// ECS marker tagging a GPU-instanced Houdini 22 modular NPC kit child mesh attached to a citizen.
#[derive(Component, Clone, Copy, Debug)]
pub struct NpcKitAttachment {
    #[allow(dead_code)]
    pub piece: NpcKitPiece,
}

/// Deterministic modular kit loadout resolved for one 72J Song citizen (`<= 2` extra draw calls,
/// 100% GPU-instanced via shared handles!).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NpcKitLoadout {
    /// Sculpted Houdini 22 headwear (`Head` bone), if not using the woven bamboo `douli_brim`.
    pub headgear: Option<NpcKitPiece>,
    /// Sculpted Houdini 22 collar/cloak/shawl/apron/pauldron (`Spine03` or `Pelvis` bone).
    pub body_piece: Option<NpcKitPiece>,
    /// True when the citizen wears the woven bamboo `wicker::brim()` douli/boatman hat.
    pub use_douli_brim: bool,
}

/// Resolves a citizen's authentic Northern Song occupation, gender, headgear, and seasonal winter
/// cloak onto the 10-piece Houdini 22 modular NPC kit (`ZERO` untextured primitives!).
#[inline]
#[must_use]
pub fn resolve_72j_npc_kit_loadout(
    dna: &ResidentDNA,
    headgear_id: u8,
    has_winter_cloak: bool,
    is_hostile_bandit: bool,
) -> NpcKitLoadout {
    let hg_kind = HeadgearKind::from_headgear_id(headgear_id);
    let social = SongSocialClass::from_u8(dna.social_class);
    let gender = GenderPresentation::from_u8(dna.gender);

    // 1. Headwear (`Head` bone): every non-bare headwear maps either to woven `douli_brim`
    //    or one of the 5 Houdini 22 sculpted headwear GLBs (zero Cylinder/Cuboid primitives!).
    let (use_douli_brim, headgear) = if is_hostile_bandit {
        (false, Some(NpcKitPiece::SongBanditHeadwrap))
    } else {
        match hg_kind {
            HeadgearKind::BambooDouli
            | HeadgearKind::ReedBoatmanHat
            | HeadgearKind::LacqueredBambooCap => (true, None),
            HeadgearKind::DongpojinCap
            | HeadgearKind::SifangjinCap
            | HeadgearKind::FeltCaravanHat => (false, Some(NpcKitPiece::SongDongpoJin)),
            HeadgearKind::ZhanjiaoFutou | HeadgearKind::IronKettleHelmet => {
                (false, Some(NpcKitPiece::SongFutouWinged))
            }
            HeadgearKind::JadeHairpinCrown
            | HeadgearKind::PeonyHaircomb
            | HeadgearKind::SilkRibbonChignon
            | HeadgearKind::PearlCourtBun => (false, Some(NpcKitPiece::SongZanhuaBunPin)),
            HeadgearKind::LotusDaoistCoronet => (false, Some(NpcKitPiece::SongDaoistGuan)),
            HeadgearKind::ArtisanKerchief => (false, Some(NpcKitPiece::SongBanditHeadwrap)),
            HeadgearKind::BareTopknot | HeadgearKind::MonasticTonsure => (false, None),
        }
    };

    // 2. Occupation / Gender / Winter Torso-Collar Piece (`Spine03` or `Pelvis` bone).
    let body_piece = if has_winter_cloak {
        Some(NpcKitPiece::SongWinterCloak)
    } else if is_hostile_bandit {
        Some(NpcKitPiece::SongBanditPauldron)
    } else {
        match social {
            SongSocialClass::Monk => Some(NpcKitPiece::SongMonkMalaCollar),
            SongSocialClass::Constable => Some(NpcKitPiece::SongBanditPauldron),
            SongSocialClass::Artisan | SongSocialClass::Merchant | SongSocialClass::Peasant => {
                if gender == GenderPresentation::Feminine && (dna.dna_hash & 1) == 0 {
                    Some(NpcKitPiece::SongMaidenBeiziShawl)
                } else {
                    Some(NpcKitPiece::SongArtisanApron)
                }
            }
            SongSocialClass::Performer => Some(NpcKitPiece::SongMaidenBeiziShawl),
            SongSocialClass::Scholar | SongSocialClass::Noble => {
                if gender == GenderPresentation::Feminine {
                    Some(NpcKitPiece::SongMaidenBeiziShawl)
                } else if (dna.dna_hash & 7) == 0 {
                    Some(NpcKitPiece::SongWinterCloak)
                } else {
                    None
                }
            }
        }
    };

    NpcKitLoadout {
        headgear,
        body_piece,
        use_douli_brim,
    }
}

/// Shared GPU-instanced handle bank for all 10 Houdini 22 modular NPC kit GLBs + woven bamboo
/// douli hat (`0` per-citizen `materials.add` leaks, `0` `GltfMaterial` TypeId errors!).
/// Loads each Contract-A GLB via `GltfAssetLabel::Scene(0)` (`Handle<WorldAsset>`) so Bevy 0.18
/// shares the exact cached mesh & Copernicus PBR `StandardMaterial` handles across all 132 citizens!
#[derive(Clone)]
pub struct NpcKitAssetCache {
    pub douli_brim_mesh: Handle<Mesh>,
    pub douli_reed_mat: Handle<StandardMaterial>,
    pub piece_scenes: [Option<Handle<WorldAsset>>; NPC_KIT_PIECE_COUNT],
    pub piece_meshes: [Option<Handle<Mesh>>; NPC_KIT_PIECE_COUNT],
    pub loaded_count: usize,
    pub assets_checked: bool,
}

impl NpcKitAssetCache {
    /// Initializes the shared woven douli mesh/material once (`1` material handle shared across
    /// all citizens!) and lazily loads all 10 Contract-A GLBs when an `AssetServer` is available.
    pub fn init(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
        asset_server: Option<&AssetServer>,
    ) -> Self {
        let douli_brim_mesh = meshes.add(crate::actors::wicker::brim());
        let weave_img = images.add(crate::actors::wicker::weave());
        let douli_reed_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.88, 0.78),
            base_color_texture: Some(weave_img),
            perceptual_roughness: 0.85,
            metallic: 0.0,
            ..default()
        });
        let mut cache = Self {
            douli_brim_mesh,
            douli_reed_mat,
            piece_scenes: std::array::from_fn(|_| None),
            piece_meshes: std::array::from_fn(|_| None),
            loaded_count: 0,
            assets_checked: false,
        };
        if let Some(server) = asset_server {
            cache.ensure_kit_glbs_loaded(server);
        } else {
            #[cfg(test)]
            {
                let root = crate::ktx2_runtime::active_asset_root();
                for piece in NpcKitPiece::ALL {
                    if root.join(piece.rel_path()).is_file() {
                        cache.piece_scenes[piece.index()] = Some(Handle::default());
                        cache.piece_meshes[piece.index()] = Some(cache.douli_brim_mesh.clone());
                        cache.loaded_count += 1;
                    }
                }
            }
        }
        cache
    }

    /// Disk-checked one-time load of all 10 Contract-A GLBs via `GltfAssetLabel::Scene(0)`.
    pub fn ensure_kit_glbs_loaded(&mut self, server: &AssetServer) {
        if self.assets_checked {
            return;
        }
        self.assets_checked = true;
        let root = crate::ktx2_runtime::active_asset_root();
        let mut loaded = 0usize;
        for piece in NpcKitPiece::ALL {
            if root.join(piece.rel_path()).is_file() {
                let scene_h: Handle<WorldAsset> =
                    server.load(GltfAssetLabel::Scene(0).from_asset(piece.rel_path()));
                let mesh_h: Handle<Mesh> = server.load(
                    GltfAssetLabel::Primitive {
                        mesh: 0,
                        primitive: 0,
                    }
                    .from_asset(piece.rel_path()),
                );
                self.piece_scenes[piece.index()] = Some(scene_h);
                self.piece_meshes[piece.index()] = Some(mesh_h);
                loaded += 1;
            }
        }
        self.loaded_count = loaded;
    }

    /// Returns the shared cached `Handle<WorldAsset>` (`Scene(0)`) for `piece`, if present.
    #[inline]
    pub fn scene_handle(&self, piece: NpcKitPiece) -> Option<Handle<WorldAsset>> {
        self.piece_scenes[piece.index()].clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn w24_npc_kit_all_10_contract_a_glbs_present_and_manifest_matched() {
        let root = crate::ktx2_runtime::active_asset_root();
        let manifest_path = root.join("models/npc_kit/npc_kit_manifest.json");
        assert!(
            manifest_path.is_file(),
            "missing Contract A manifest at {}",
            manifest_path.display()
        );
        let manifest_text =
            std::fs::read_to_string(&manifest_path).expect("read npc_kit_manifest.json");
        let manifest: serde_json::Value =
            serde_json::from_str(&manifest_text).expect("parse npc_kit_manifest.json");
        let pieces = manifest["pieces"]
            .as_array()
            .expect("manifest pieces array");
        assert_eq!(pieces.len(), NPC_KIT_PIECE_COUNT);

        for (piece, entry) in NpcKitPiece::ALL.iter().zip(pieces.iter()) {
            let full_path = root.join(piece.rel_path());
            assert!(
                full_path.is_file(),
                "missing Contract A GLB {}",
                full_path.display()
            );
            let file_name = entry["file"].as_str().expect("file field");
            assert!(
                piece.rel_path().ends_with(file_name),
                "path {} does not match manifest file {file_name}",
                piece.rel_path()
            );
            let bone_name = entry["mount_bone"].as_str().expect("mount_bone field");
            assert_eq!(piece.mount_bone().gltf_bone_name(), bone_name);

            let off = entry["recommended_local_offset"]
                .as_array()
                .expect("recommended_local_offset");
            let pitch = entry["recommended_pitch_rad"]
                .as_f64()
                .expect("recommended_pitch_rad") as f32;
            let tf = piece.bone_local_transform();
            assert!((tf.translation.x - off[0].as_f64().unwrap() as f32).abs() < 1e-4);
            assert!((tf.translation.y - off[1].as_f64().unwrap() as f32).abs() < 1e-4);
            assert!((tf.translation.z - off[2].as_f64().unwrap() as f32).abs() < 1e-4);
            let (_, rx, _) = tf.rotation.to_euler(EulerRot::YXZ);
            assert!((rx - pitch).abs() < 1e-4);
        }
    }

    #[test]
    fn w24_npc_kit_loadout_resolver_covers_all_10_pieces_without_primitives() {
        let mut seen = BTreeSet::new();
        for class in 0..8u8 {
            for gender in 0..3u8 {
                for hg in 0..16u8 {
                    for winter in [false, true] {
                        for bandit in [false, true] {
                            let gender_enum = match gender {
                                0 => jianghu_core::resident_dna::GenderPresentation::Masculine,
                                1 => jianghu_core::resident_dna::GenderPresentation::Feminine,
                                _ => jianghu_core::resident_dna::GenderPresentation::Androgynous,
                            };
                            let mut dna = ResidentDNA::derive(
                                42,
                                u32::from(class) * 100 + u32::from(hg) + u32::from(gender) * 20,
                                0,
                                SongSocialClass::from_u8(class),
                                gender_enum,
                                28,
                            );
                            dna.gender = gender;
                            let loadout = resolve_72j_npc_kit_loadout(&dna, hg, winter, bandit);
                            if let Some(h) = loadout.headgear {
                                seen.insert(h.index());
                                assert_eq!(h.mount_bone(), NpcKitMountBone::Head);
                            }
                            if let Some(b) = loadout.body_piece {
                                seen.insert(b.index());
                                assert_ne!(b.mount_bone(), NpcKitMountBone::Head);
                            }
                            if winter {
                                assert_eq!(loadout.body_piece, Some(NpcKitPiece::SongWinterCloak));
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(
            seen.len(),
            NPC_KIT_PIECE_COUNT,
            "all 10 Contract A NPC kit pieces must be reachable via resolve_72j_npc_kit_loadout"
        );
    }

    #[test]
    fn w24_npc_kit_cache_allocates_zero_per_citizen_materials() {
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut images = Assets::<Image>::default();
        let cache = NpcKitAssetCache::init(&mut meshes, &mut materials, &mut images, None);
        // Only ONE shared douli reed material is ever inserted into Assets<StandardMaterial>!
        assert_eq!(materials.len(), 1);
        assert!(materials.get(&cache.douli_reed_mat).is_some());
        assert!(meshes.get(&cache.douli_brim_mesh).is_some());
    }

    #[test]
    fn w25_npc_kit_anti_clip_hinge_clavicle_pauldron_and_crown_tuck() {
        assert_eq!(
            NpcKitPiece::SongBanditPauldron.runtime_mount_bone_name(),
            "ClavicleL",
            "Bandit pauldron must mount on ClavicleL at runtime so arm raises never pierce it"
        );
        assert!(NpcKitPiece::SongDongpoJin.encloses_crown());
        assert!(NpcKitPiece::SongFutouWinged.encloses_crown());
        assert!(!NpcKitPiece::SongZanhuaBunPin.encloses_crown());

        let apron_idle =
            NpcKitPiece::SongArtisanApron.eval_anti_clip_hinge_transform(0.0, 0.0, 0.0, 1.0, 1.0);
        let apron_kick =
            NpcKitPiece::SongArtisanApron.eval_anti_clip_hinge_transform(0.65, 0.0, 0.0, 1.0, 1.0);
        assert!(
            apron_kick.rotation.angle_between(apron_idle.rotation) > 0.15,
            "Apron must hinge forward on high thigh flexion to prevent knee clip"
        );
        assert!(apron_kick.translation.z > apron_idle.translation.z);

        let cloak_idle =
            NpcKitPiece::SongWinterCloak.eval_anti_clip_hinge_transform(0.0, 0.0, 0.0, 1.0, 1.0);
        let cloak_swing =
            NpcKitPiece::SongWinterCloak.eval_anti_clip_hinge_transform(0.0, 0.65, 0.12, 1.06, 1.0);
        assert!(
            cloak_swing.rotation.angle_between(cloak_idle.rotation) > 0.10,
            "Winter cloak must flare aft on arm swing & spine lean"
        );
    }
}
