//! M34 — Overworld Secret Tomb Entrance Shrines & Dynamic Subterranean PCG Tomb-City Renderer.
//!
//! Spawns all 5 world-wide secret Underground Tomb-City gateways (`tomb_portal_arch.glb`) across
//! the open world, and reactively builds/rebuilds the subterranean PCG room graph at `y = -18.0 m`
//! whenever the player enters a tomb or triggers a repeatable farm reset (`layout_revision` bump):
//!   - Carved obsidian PBR floors, south-cutaway masonry walls & gilded bronze inlay channels
//!   - Carved tomb pillars, `tomb_sarcophagus.glb` imperial altars & warm flickering braziers
//!   - Live interactive Bagua Plates, Oil Braziers, Cracked Secret Walls, Shortcut Winches & Chests
//!   - Animated Terracotta Tomb Guards & 3 Unique Multi-Phase Boss Visuals (`XuanjiaGeneral` with
//!     `tomb_boss_crest.glb`, `FrostWraithMatriarch`, `CinderWyrmSovereign` `spirit_dragon_boss.glb`)
//!   - Color-coded beaming Tier 1..5 vertical WESL Mode-2 silk-shimmer Boss Loot Pillars!

use crate::{
    actors::{build_ring_mesh, m, sim_yaw_quat},
    foliage_arch::{tiled_box_mesh, with_tangents},
    interior_gi_m87::{
        AfterlightBounceLight, ShaftKind, SongGiZone, SongVolumetricShaftExt,
        SongVolumetricShaftMaterial, SongVolumetricShaftParams, VolumetricShaftBeam,
    },
    textures::{ProceduralTextures, SongWeatheredFacadeMaterial},
    world_render::{
        OverworldGroundSlab, RegionEntityScope,
        world_street_props::{
            StreetPropAssets, spawn_cargo_cask, spawn_oil_press_vat, spawn_water_cistern,
        },
    },
};
use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    pbr::{DistanceFog, ExtendedMaterial, FogFalloff},
    prelude::*,
};
use jianghu_world::{
    CryptDiscoveryTrigger, CryptRoomRole, DiscoveryStage, EnvironmentalTellKind,
    MIN_CRYPT_DEPTH_MM, PropKind, SECRET_REALM_SPECS, SecretCityServiceKind,
    SecretCryptEntranceSpec, SecretEntranceKind, SecretPuzzleKind, SecretRealmArchetype,
    SecretRealmId, SecretRealmLayout, SecretRealmSpec, SecretRoomRole, TOMB_FLOOR_Y_MM,
    TombBossKind, TombPuzzleKind, TombRoomRole, TombSiteId, WorldRegionId,
    secret_crypt_entrance_for_region,
};
use rustc_hash::FxHashMap;

#[derive(Component)]
pub struct TombCityRoot;

#[derive(Component)]
pub struct TombGateVis {
    pub id: u8,
    pub base_y: f32,
}

#[derive(Component)]
pub struct TombPuzzleVis {
    pub id: u8,
    pub kind: TombPuzzleKind,
}

#[derive(Component)]
pub struct TombChestVis {
    pub id: u8,
}

#[derive(Component)]
pub struct TombPropVis {
    pub idx: usize,
}

#[derive(Component)]
pub struct TombGuardVis {
    pub idx: usize,
}

#[derive(Component)]
pub struct TombBossVis {
    pub kind: TombBossKind,
}

#[derive(Component)]
pub struct TombLootDropVis;

/// M88 Rotating Song bronze mirror stand (`m88_song_bronze_mirror_stand.glb`).
#[derive(Component)]
pub struct TombMirrorVis {
    pub id: u8,
}

/// M88 Active optical light-beam segment connecting Skylight Oculus -> Mirrors 0..2 -> Jade Sun-Seal.
#[derive(Component)]
pub struct TombLightBeamVis {
    pub seg_idx: usize,
}

/// M88 Sculpted Imperial Jade Sun-Seal Pedestal (`m88_jade_sun_seal_pedestal.glb`) relic halo.
#[derive(Component)]
pub struct TombJadeSealHaloVis;

/// M106 Outer Frontier Secret Crypt root entity (scoped to `RegionEntityScope(region)`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptRoot {
    pub region: WorldRegionId,
    pub room_count: usize,
    pub corridor_count: usize,
    pub prop_count: usize,
    pub brazier_count: usize,
}

/// M106 Concealed overworld entrance monument for an outer Wave 4–5B secret crypt.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptEntranceVis {
    pub region: WorldRegionId,
    pub trigger: CryptDiscoveryTrigger,
}

/// M106 Subterranean chamber slab inside an outer secret crypt (`EntryVault`/`Puzzle`/`Boss`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptRoomVis {
    pub region: WorldRegionId,
    pub room_id: u8,
    pub role: CryptRoomRole,
}

/// M106 Curved stone vaulted arch rib overhead in a subterranean crypt room or corridor.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptArchRibVis {
    pub region: WorldRegionId,
    pub room_id: u8,
}

/// M106 Carved octagonal stone crypt pillar supporting vaulted ribs.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptPillarVis {
    pub region: WorldRegionId,
    pub room_id: u8,
}

/// M106 Warm subterranean bronze brazier / wall torch chiaroscuro pool.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptBrazierVis {
    pub region: WorldRegionId,
    pub room_id: u8,
}

/// M106 Destructible subterranean substance prop placed inside an outer crypt room.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptPropVis {
    pub region: WorldRegionId,
    pub prop_id: u16,
    pub kind: PropKind,
}

/// Wave-13 (`M121`, `tour_15.png`): Container wrapping ALL subterranean M106 outer crypt geometry,
/// recessed basalt bedrock apron, Taihu cavern rocks, and subterranean `PointLight`s so they start
/// `Visibility::Hidden` above ground (preventing underground blue light bleed onto sunlit plazas!)
/// and flip to `Visibility::Inherited` ONLY while exploring an M106 subterranean outer crypt!
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptSubterraneanVis {
    pub region: WorldRegionId,
}

/// Wave-13 (`M121`, `tour_15.png`): Recessed UV-tiled subterranean basalt/quarry bedrock apron
/// slab (`floor_y - 0.14 m`, `+28 m` perimeter margin, `NotShadowCaster`) surrounding M106 outer
/// secret crypt rooms so isometric cutaway vistas never show pitch-black `ClearColor` voids!
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptBedrockApronVis {
    pub region: WorldRegionId,
}

/// Recessed vertical offset (m) placing `OuterCryptBedrockApronVis` top at `floor_y - 0.14 m`.
pub const OUTER_CRYPT_BEDROCK_RECESS_M: f32 = 0.14;
/// Vertical slab thickness (m) of `OuterCryptBedrockApronVis`.
pub const OUTER_CRYPT_BEDROCK_THICKNESS_M: f32 = 0.50;
/// Horizontal perimeter margin (m) expanding `OuterCryptBedrockApronVis` beyond all crypt rooms.
pub const OUTER_CRYPT_BEDROCK_MARGIN_M: f32 = 28.0;
/// Wave-14 (`M122`, `tour_15/16`): Finer basalt UV tile period (m) increasing rock relief across
/// `OuterCryptBedrockApronVis` (`2.6 m -> 1.35 m`) to suppress `FLAT_SURFACE`.
pub const OUTER_CRYPT_BEDROCK_TILE_M: f32 = 1.35;
/// Wave-14 (`M122`, `tour_15/16`): Deepened basalt quarry albedo RGB for subterranean chiaroscuro
/// (`mean_luma 127 -> ~60`) while keeping `SHADOW_CRUSH < 2%`.
pub const OUTER_CRYPT_BEDROCK_BASE_RGB: [f32; 3] = [0.14, 0.16, 0.20];
/// Wave-14 (`M122`, `tour_15/16`): Restrained cool-slate linear emissive floor preventing shadow
/// crush without washing out warm bronze brazier pools.
pub const OUTER_CRYPT_BEDROCK_EMISSIVE_RGB: [f32; 3] = [0.018, 0.024, 0.032];
/// Wave-14 (`M122`, `tour_15/16`): Restrained subterranean perimeter rim light intensity (lm).
pub const OUTER_CRYPT_PERIMETER_LIGHT_INTENSITY: f32 = 14_000.0;
/// Clamped perimeter bounce light range (m) for subterranean M106 bedrock rim fills (`<= 16 m`).
pub const OUTER_CRYPT_PERIMETER_LIGHT_RANGE_M: f32 = 16.0;
/// Wave-14 (`M122`, `tour_15/16`): Restrained chamber keystone fill intensity (lm) preserving
/// dramatic warm brazier vs. cool obsidian-slate contrast.
pub const OUTER_CRYPT_KEYSTONE_LIGHT_INTENSITY: f32 = 34_000.0;
/// Wave-14 (`M122`, `tour_15/16`): Stepped quarry basalt relief ledges surrounding the bedrock apron.
pub const OUTER_CRYPT_BASALT_LEDGE_COUNT: usize = 8;

/// Wave-14 (`M122`, `tour_15/16`): Low-relief stepped quarry basalt rock terrace breaking up
/// uniform bedrock apron flats around M106 cutaway crypts (always inside `OuterCryptSubterraneanVis`
/// with `NotShadowCaster`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptBasaltLedgeVis {
    pub region: WorldRegionId,
}

/// Resolved 3D world-space room footprint inside an M106 `OuterCryptLayout`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuterCryptRoomLayout {
    pub room_id: u8,
    pub role: CryptRoomRole,
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub floor_y_mm: i32,
    pub ceiling_mm: i32,
}

impl OuterCryptRoomLayout {
    #[inline]
    pub const fn center_x_mm(&self) -> i32 {
        (self.min_x_mm + self.max_x_mm) / 2
    }

    #[inline]
    pub const fn center_z_mm(&self) -> i32 {
        (self.min_z_mm + self.max_z_mm) / 2
    }

    #[inline]
    pub const fn span_x_mm(&self) -> i32 {
        self.max_x_mm - self.min_x_mm
    }

    #[inline]
    pub const fn span_z_mm(&self) -> i32 {
        self.max_z_mm - self.min_z_mm
    }

    #[cfg(test)]
    #[inline]
    pub const fn overlaps_xz(&self, other: &Self) -> bool {
        self.min_x_mm < other.max_x_mm
            && self.max_x_mm > other.min_x_mm
            && self.min_z_mm < other.max_z_mm
            && self.max_z_mm > other.min_z_mm
    }
}

/// Resolved vaulted stone corridor connecting two rooms in an M106 `OuterCryptLayout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptCorridorLayout {
    pub from_room_id: u8,
    pub to_room_id: u8,
    pub min_x_mm: i32,
    pub max_x_mm: i32,
    pub min_z_mm: i32,
    pub max_z_mm: i32,
    pub floor_y_mm: i32,
    pub ceiling_mm: i32,
}

/// Resolved world-space placement of a destructible physics prop inside an outer crypt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptPropSpot {
    pub prop_id: u16,
    pub room_id: u8,
    pub kind: PropKind,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
}

/// Resolved world-space warm torch/brazier fixture spot inside an outer crypt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptBrazierSpot {
    pub room_id: u8,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub is_sanctum: bool,
}

/// Wave-22 (`W22-6`): Concealed overworld secret realm entrance root (tagged `OverworldGroundSlab`,
/// and `RegionEntityScope(region)` for outer-continent streamed macro regions).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmEntranceRoot {
    pub realm: SecretRealmId,
    pub region: WorldRegionId,
    pub entrance_kind: SecretEntranceKind,
    pub puzzle_kind: SecretPuzzleKind,
}

/// Wave-22 (`W22-6`): Subtle non-spoiler environmental clue prop (`ColdDraftMist`, `CarvedSteleFragment`,
/// `MossySeamCrack`, `EchoingWaterDrip`, `WornPivotScuff`, `RustedSluiceRing`) placed at exact clue coords.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmClueVis {
    pub realm: SecretRealmId,
    pub clue_idx: u8,
    pub tell: EnvironmentalTellKind,
}

/// Wave-22 (`W22-6`): Subtle ground-level trace ring revealed ONLY after a player inspects a clue.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmClueTraceVis {
    pub realm: SecretRealmId,
    pub clue_idx: u8,
}

/// Wave-22 (`W22-6`): Interactive multi-step puzzle mechanism piece beside a concealed secret entrance
/// (rotating Bagua dials, igniting WuXing braziers, glowing bronze bells, depressing stele plates).
#[derive(Component, Clone, Copy, Debug)]
pub struct SecretRealmPuzzleStepVis {
    pub realm: SecretRealmId,
    pub step_idx: u8,
    pub kind: SecretPuzzleKind,
    pub base_y: f32,
}

/// Wave-22 (`W22-6`): Concealed physical door/shrine/trapdoor/sluice-grate that animates open on `Unsealed`.
#[derive(Component, Clone, Copy, Debug)]
pub struct SecretRealmSealedDoorVis {
    pub realm: SecretRealmId,
    pub entrance_kind: SecretEntranceKind,
    pub closed_pos: Vec3,
}

/// Wave-22 (`W22-6`): Subtle linear carved rune seal decal (`secret_dungeon_runes_mist.png`, `is_srgb = false`)
/// that remains completely hidden while `Hidden` (zero neon spoilers!) and awakens progressively.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmRuneSealVis {
    pub realm: SecretRealmId,
}

/// Wave-22 (`W22-6`): Active subterranean 3D `SecretRealmLayout` root built reactively on entry/reset.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmActiveRoot {
    pub realm: SecretRealmId,
    pub archetype: SecretRealmArchetype,
    pub run_index: u32,
}

/// Wave-22 (`W22-6`): Walkable 3D subterranean chamber slab inside an active `SecretRealmLayout`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmRoomVis {
    pub realm: SecretRealmId,
    pub room_id: u8,
    pub role: SecretRoomRole,
    pub floor_level: u8,
}

/// Wave-22 (`W22-6`): Connected orthogonal polyline corridor or stepped multi-level stair passage.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmCorridorVis {
    pub realm: SecretRealmId,
    pub corridor_id: u8,
    pub is_stair: bool,
    pub shortcut_lever: Option<u8>,
}

/// Wave-22 (`W22-6`): Retractable iron shortcut portcullis gate synced to `shortcut_levers_mask`.
#[derive(Component, Clone, Copy, Debug)]
pub struct SecretRealmShortcutGateVis {
    pub realm: SecretRealmId,
    pub lever_id: u8,
    pub base_y: f32,
}

/// Wave-22 (`W22-6`): Interactive maze/dungeon shortcut lever handle synced to `shortcut_levers_mask`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmLeverVis {
    pub realm: SecretRealmId,
    pub lever_id: u8,
}

/// Wave-22 (`W22-6`): Hidden treasure alcove coffer / epic reliquary synced to `looted_alcoves_mask`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmAlcoveVis {
    pub realm: SecretRealmId,
    pub alcove_id: u8,
}

/// Wave-22 (`W22-6`): Subterranean arched canal stone bridge inside `UndergroundCity` realms.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmBridgeVis {
    pub realm: SecretRealmId,
}

/// Wave-22 (`W22-6`): Underground city merchant stall / shrine / sword-stele / armillary altar.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmServiceVis {
    pub realm: SecretRealmId,
    pub kind: SecretCityServiceKind,
}

/// Wave-22 (`W22-6`): Deterministic oscillating subterranean hazard trap visual.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmTrapVis {
    pub realm: SecretRealmId,
    pub trap_id: u8,
    pub period_ticks: u16,
    pub phase_ticks: u16,
}

/// Relative asset path for the Wave-22 Houdini linear carved runes + cold-draft mist texture.
pub const SECRET_DUNGEON_RUNES_MIST_ASSET: &str = "vfx/boss_styles/secret_dungeon_runes_mist.png";

/// Loads `secret_dungeon_runes_mist.png` strictly in linear color space (`is_srgb = false`) with
/// repeat wrapping for seamless cold-draft mist drift and crisp carved `五行`/Bagua rune seals.
pub fn load_secret_runes_mist_texture(asset_server: &AssetServer) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(|s: &mut ImageLoaderSettings| {
            s.is_srgb = false;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(SECRET_DUNGEON_RUNES_MIST_ASSET)
}

/// Unified subterranean state predicate covering M88 Tombs (`active_tomb.active_inside`),
/// M106 Outer Secret Crypts (`outer_bosses_crypts.active_crypt_idx.is_some()`), AND
/// Wave-22 Hidden Subterranean Realms (`secret_dungeons.is_inside()`).
#[inline]
pub fn is_subterranean_active(sim: &jianghu_sim::SimWorld) -> bool {
    sim.active_tomb.active_inside
        || sim.outer_bosses_crypts.active_crypt_idx.is_some()
        || sim.secret_dungeons.is_inside()
}

/// During a descent the lens can cross the crypt threshold before activation.
pub(super) fn uses_subterranean_fog(sim: &jianghu_sim::SimWorld) -> bool {
    is_subterranean_active(sim)
        || secret_crypt_entrance_for_region(sim.active_region).is_some_and(|spec| {
            sim.player.elevation_mm <= spec.surface_elev_mm - MIN_CRYPT_DEPTH_MM / 2
        })
}

/// Returns `true` when `kind` uses the sculpted multi-part `world_street_props` assembly
/// instead of a legacy flat GLB (`A3` unified prop quality across streets, cutaways & crypts).
#[inline]
pub const fn uses_sculpted_street_prop(kind: PropKind) -> bool {
    matches!(
        kind,
        PropKind::WaterCistern | PropKind::OilPressVat | PropKind::CargoBale
    )
}

/// Complete deterministic 3D room graph layout derived from an M106 `SecretCryptEntranceSpec`.
#[derive(Clone, Debug)]
pub struct OuterCryptLayout {
    pub region: WorldRegionId,
    pub trigger: CryptDiscoveryTrigger,
    pub entrance_x_mm: i32,
    pub entrance_z_mm: i32,
    pub surface_elev_mm: i32,
    pub floor_elev_mm: i32,
    pub rooms: Vec<OuterCryptRoomLayout>,
    pub corridors: Vec<OuterCryptCorridorLayout>,
    pub props: Vec<OuterCryptPropSpot>,
    pub braziers: Vec<OuterCryptBrazierSpot>,
    pub shortcut_x_mm: i32,
    pub shortcut_z_mm: i32,
}

impl OuterCryptLayout {
    /// Returns the deterministic walkable center `(x_mm, floor_y_mm, z_mm)` for `room_idx`
    /// (`room_idx = 0` aligns with the Entry Vault starting at `entrance_z_mm - 4_000`).
    #[allow(dead_code)]
    #[inline]
    pub fn room_center_mm(&self, room_idx: usize) -> Option<(i32, i32, i32)> {
        let r = self.rooms.get(room_idx)?;
        Some((r.center_x_mm(), r.floor_y_mm, r.center_z_mm()))
    }
}

/// Deterministically lays out all subterranean chambers, vaulted corridors, warm brazier pools,
/// and destructible physics props from an M106 `SecretCryptEntranceSpec` with zero room overlap.
pub fn build_outer_crypt_layout(spec: &SecretCryptEntranceSpec) -> OuterCryptLayout {
    let floor_y = spec.floor_elev_mm();
    let origin_x = spec.entrance_x_mm;
    let mut cursor_z = spec.entrance_z_mm - 4_000;
    let corridor_gap_mm = 4_000;

    let mut rooms: Vec<OuterCryptRoomLayout> = Vec::with_capacity(spec.rooms.len());
    let mut main_spine_indices: Vec<usize> = Vec::new();
    let mut shortcut_room_idx: Option<usize> = None;

    for sub in &spec.rooms {
        let sx = sub.span_x_mm.max(5_000);
        let sz = sub.span_z_mm.max(5_000);
        let ceil = sub.ceiling_mm.max(3_400);
        if sub.role == CryptRoomRole::ShortcutGallery {
            // Side eastern gallery running parallel to the main subterranean spine (zero overlap).
            let max_main_half_x = rooms
                .iter()
                .map(|r| (r.max_x_mm - origin_x).max(0))
                .max()
                .unwrap_or(5_500);
            let min_x = origin_x + max_main_half_x + 3_200;
            let max_x = min_x + sx;
            let mid_z = if let (Some(first), Some(last)) = (rooms.first(), rooms.last()) {
                (first.center_z_mm() + last.center_z_mm()) / 2
            } else {
                cursor_z - sz / 2
            };
            shortcut_room_idx = Some(rooms.len());
            rooms.push(OuterCryptRoomLayout {
                room_id: sub.room_id,
                role: sub.role,
                min_x_mm: min_x,
                max_x_mm: max_x,
                min_z_mm: mid_z - sz / 2,
                max_z_mm: mid_z + sz / 2,
                floor_y_mm: floor_y,
                ceiling_mm: ceil,
            });
        } else {
            let max_z = cursor_z;
            let min_z = max_z - sz;
            main_spine_indices.push(rooms.len());
            rooms.push(OuterCryptRoomLayout {
                room_id: sub.room_id,
                role: sub.role,
                min_x_mm: origin_x - sx / 2,
                max_x_mm: origin_x + sx / 2,
                min_z_mm: min_z,
                max_z_mm: max_z,
                floor_y_mm: floor_y,
                ceiling_mm: ceil,
            });
            cursor_z = min_z - corridor_gap_mm;
        }
    }

    let mut corridors = Vec::new();
    for pair in main_spine_indices.windows(2) {
        let a = &rooms[pair[0]];
        let b = &rooms[pair[1]];
        let half_w = 1_600;
        corridors.push(OuterCryptCorridorLayout {
            from_room_id: a.room_id,
            to_room_id: b.room_id,
            min_x_mm: origin_x - half_w,
            max_x_mm: origin_x + half_w,
            min_z_mm: b.max_z_mm,
            max_z_mm: a.min_z_mm,
            floor_y_mm: floor_y,
            ceiling_mm: a.ceiling_mm.min(b.ceiling_mm).max(3_400),
        });
    }
    if let Some(sc_idx) = shortcut_room_idx
        && let Some(&boss_idx) = main_spine_indices.last()
    {
        let sc = &rooms[sc_idx];
        let boss = &rooms[boss_idx];
        let cz = sc
            .center_z_mm()
            .clamp(boss.min_z_mm + 1_400, boss.max_z_mm - 1_400);
        corridors.push(OuterCryptCorridorLayout {
            from_room_id: boss.room_id,
            to_room_id: sc.room_id,
            min_x_mm: boss.max_x_mm,
            max_x_mm: sc.min_x_mm,
            min_z_mm: cz - 1_400,
            max_z_mm: cz + 1_400,
            floor_y_mm: floor_y,
            ceiling_mm: sc.ceiling_mm.max(3_400),
        });
    }

    let mut props = Vec::new();
    let mut braziers = Vec::new();
    for (sub, room) in spec.rooms.iter().zip(rooms.iter()) {
        let cx = room.center_x_mm();
        let cz = room.center_z_mm();
        let inset_x = (room.span_x_mm() / 2 - 900).max(1_200);
        let inset_z = (room.span_z_mm() / 2 - 900).max(1_200);
        let is_sanctum = room.role == CryptRoomRole::ReliquaryBossSanctum;

        // Flanking warm torch/brazier pools in every room (4 in Boss Sanctum, 2 in standard vaults)
        if is_sanctum {
            for &(sx, sz) in &[(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                braziers.push(OuterCryptBrazierSpot {
                    room_id: room.room_id,
                    x_mm: cx + sx * (inset_x * 3 / 4),
                    y_mm: floor_y,
                    z_mm: cz + sz * (inset_z * 3 / 4),
                    is_sanctum: true,
                });
            }
        } else {
            for sx in [-1, 1] {
                braziers.push(OuterCryptBrazierSpot {
                    room_id: room.room_id,
                    x_mm: cx + sx * (inset_x * 3 / 4),
                    y_mm: floor_y,
                    z_mm: cz - inset_z / 4,
                    is_sanctum: false,
                });
            }
        }

        for p in &sub.destructible_props {
            let px = (cx + p.local_x_mm).clamp(room.min_x_mm + 650, room.max_x_mm - 650);
            let pz = (cz + p.local_z_mm).clamp(room.min_z_mm + 650, room.max_z_mm - 650);
            props.push(OuterCryptPropSpot {
                prop_id: p.prop_id,
                room_id: room.room_id,
                kind: p.kind,
                x_mm: px,
                y_mm: floor_y,
                z_mm: pz,
            });
        }
    }

    let shortcut_room = rooms
        .iter()
        .find(|r| r.room_id == spec.exit_shortcut_room_id)
        .or_else(|| rooms.last());
    let (shortcut_x_mm, shortcut_z_mm) = shortcut_room.map_or((origin_x, cursor_z), |r| {
        (r.center_x_mm() + r.span_x_mm() / 3, r.center_z_mm())
    });

    OuterCryptLayout {
        region: spec.region,
        trigger: spec.trigger,
        entrance_x_mm: spec.entrance_x_mm,
        entrance_z_mm: spec.entrance_z_mm,
        surface_elev_mm: spec.surface_elev_mm,
        floor_elev_mm: floor_y,
        rooms,
        corridors,
        props,
        braziers,
        shortcut_x_mm,
        shortcut_z_mm,
    }
}

/// Calibrated high-contrast subterranean `DistanceFog` fixing `WASHED_OUT_RANGE` grey veil lift
/// in both M88 tombs and M106 outer crypts (near-zero ambient lift + no daytime solar inscatter).
pub fn subterranean_fog_config() -> DistanceFog {
    DistanceFog {
        color: Color::srgba(0.022, 0.028, 0.042, 1.0),
        directional_light_color: Color::NONE,
        directional_light_exponent: 8.0,
        falloff: FogFalloff::Linear {
            start: 145.0,
            end: 360.0,
        },
    }
}

/// Builds a true curved Northern Song vaulted masonry arch-rib mesh (`拱券石肋`) spanning
/// `[-span_m/2, +span_m/2]` along X, springing from `spring_y` with crown rise `rise_m`.
pub fn build_vaulted_arch_rib_mesh(
    span_m: f32,
    spring_y: f32,
    rise_m: f32,
    rib_thickness_m: f32,
    rib_depth_m: f32,
    segments: usize,
) -> Mesh {
    let segs = segments.max(6);
    let half_span = (span_m * 0.5).max(0.8);
    let rise = rise_m.max(0.45);
    let thick = rib_thickness_m.max(0.18);
    let half_d = (rib_depth_m * 0.5).max(0.14);

    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut norm: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3, u0: f32, u1: f32, v0: f32, v1: f32| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = pos.len() as u32;
        pos.extend_from_slice(&[a.into(), b.into(), c.into(), d.into()]);
        norm.extend_from_slice(&[n.into(); 4]);
        uv.extend_from_slice(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]]);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    let sample_inner = |i: usize| -> Vec3 {
        let frac = i as f32 / segs as f32;
        let theta = std::f32::consts::PI * (1.0 - frac);
        let x = theta.cos() * half_span;
        // Subtle Song barrel-vault crown curve (clamp sin >= 0 against PI float rounding -> NaN)
        let y = spring_y + theta.sin().max(0.0).powf(0.88) * rise;
        Vec3::new(x, y, 0.0)
    };

    let mut inner_pts = Vec::with_capacity(segs + 1);
    let mut outer_pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let p = sample_inner(i);
        let frac = i as f32 / segs as f32;
        let theta = std::f32::consts::PI * (1.0 - frac);
        let out_dir = Vec3::new(theta.cos() * rise, theta.sin().max(0.0) * half_span, 0.0)
            .normalize_or(Vec3::Y);
        inner_pts.push(p);
        outer_pts.push(p + out_dir * thick);
    }

    for i in 0..segs {
        let i0 = inner_pts[i];
        let i1 = inner_pts[i + 1];
        let o0 = outer_pts[i];
        let o1 = outer_pts[i + 1];
        let u0 = i as f32 / segs as f32 * 3.0;
        let u1 = (i + 1) as f32 / segs as f32 * 3.0;
        let fz = Vec3::Z * half_d;
        let bz = -fz;

        // Front (+Z) voussoir face
        push_quad(i0 + fz, i1 + fz, o1 + fz, o0 + fz, u0, u1, 0.0, 0.6);
        // Back (-Z) voussoir face
        push_quad(i1 + bz, i0 + bz, o0 + bz, o1 + bz, u0, u1, 0.0, 0.6);
        // Intrados (underside of vault visible from below)
        push_quad(i0 + bz, i1 + bz, i1 + fz, i0 + fz, u0, u1, 0.0, 0.5);
        // Extrados (top outer spine)
        push_quad(o0 + fz, o1 + fz, o1 + bz, o0 + bz, u0, u1, 0.0, 0.5);
    }
    // End caps at left & right springlines
    let fz = Vec3::Z * half_d;
    let bz = -fz;
    push_quad(
        inner_pts[0] + bz,
        inner_pts[0] + fz,
        outer_pts[0] + fz,
        outer_pts[0] + bz,
        0.0,
        0.5,
        0.0,
        0.5,
    );
    push_quad(
        inner_pts[segs] + fz,
        inner_pts[segs] + bz,
        outer_pts[segs] + bz,
        outer_pts[segs] + fz,
        0.0,
        0.5,
        0.0,
        0.5,
    );

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(idx));
    with_tangents(mesh)
}

/// Builds a carved octagonal stone crypt pillar with stepped plinth base, tapered shaft, and
/// flared Song dougong capital (replacing bare grey `Cylinder` primitives).
pub fn build_carved_crypt_pillar_mesh(height_m: f32, radius_m: f32) -> Mesh {
    let h = height_m.max(2.0);
    let r = radius_m.max(0.20);
    let sides = 8usize;
    let profile: [(f32, f32); 7] = [
        (0.0, r * 1.42),
        (0.32, r * 1.42),
        (0.46, r * 1.12),
        (0.56, r * 1.00),
        (h - 0.52, r * 0.90),
        (h - 0.34, r * 1.24),
        (h, r * 1.38),
    ];

    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut norm: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();

    for ring in profile.windows(2) {
        let (y0, r0) = ring[0];
        let (y1, r1) = ring[1];
        for s in 0..sides {
            let a0 = (s as f32 / sides as f32) * std::f32::consts::TAU;
            let a1 = ((s + 1) as f32 / sides as f32) * std::f32::consts::TAU;
            let p00 = Vec3::new(a0.cos() * r0, y0, a0.sin() * r0);
            let p10 = Vec3::new(a1.cos() * r0, y0, a1.sin() * r0);
            let p11 = Vec3::new(a1.cos() * r1, y1, a1.sin() * r1);
            let p01 = Vec3::new(a0.cos() * r1, y1, a0.sin() * r1);
            // Outward normal for CCW winding from outside (a1 -> a0 flips around +Y)
            let n = (p01 - p00).cross(p10 - p00).normalize_or(Vec3::X);
            let base = pos.len() as u32;
            pos.extend_from_slice(&[p00.into(), p01.into(), p11.into(), p10.into()]);
            norm.extend_from_slice(&[n.into(); 4]);
            let u0 = s as f32 / sides as f32 * 2.0;
            let u1 = (s + 1) as f32 / sides as f32 * 2.0;
            uv.extend_from_slice(&[
                [u0, y0 * 0.5],
                [u0, y1 * 0.5],
                [u1, y1 * 0.5],
                [u1, y0 * 0.5],
            ]);
            idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    // Top cap
    let top_y = h;
    let top_r = profile[6].1;
    let center_idx = pos.len() as u32;
    pos.push([0.0, top_y, 0.0]);
    norm.push([0.0, 1.0, 0.0]);
    uv.push([0.5, 0.5]);
    for s in 0..sides {
        let a = (s as f32 / sides as f32) * std::f32::consts::TAU;
        pos.push([a.cos() * top_r, top_y, a.sin() * top_r]);
        norm.push([0.0, 1.0, 0.0]);
        uv.push([0.5 + a.cos() * 0.5, 0.5 + a.sin() * 0.5]);
    }
    for s in 0..sides as u32 {
        let a = center_idx + 1 + s;
        let b = center_idx + 1 + ((s + 1) % sides as u32);
        idx.extend_from_slice(&[center_idx, b, a]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(idx));
    with_tangents(mesh)
}

/// Shared PBR material set for M106 outer secret crypts (live or headless tests).
pub struct OuterCryptMaterials {
    pub floor_mat: Handle<StandardMaterial>,
    pub sanctum_floor_mat: Handle<StandardMaterial>,
    pub wall_mat: Handle<StandardMaterial>,
    pub rib_stone_mat: Handle<StandardMaterial>,
    pub pillar_mat: Handle<StandardMaterial>,
    pub bedrock_apron_mat: Handle<StandardMaterial>,
    pub bronze_mat: Handle<StandardMaterial>,
    pub fire_mat: Handle<StandardMaterial>,
    pub trigger_jade_mat: Handle<StandardMaterial>,
    pub prop_mat: Handle<StandardMaterial>,
}

impl OuterCryptMaterials {
    pub fn from_textures(
        tex: &ProceduralTextures,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        // Wave-14 (`M122`, `tour_15/16`): Restrained cool-stone underground bounce floor
        // (`0.032..0.056` linear, dielectric `metallic = 0.0`) restores dramatic torchlit
        // chiaroscuro (`mean_luma 127 -> ~60`) while staying safely above `SHADOW_CRUSH < 2%`.
        let crypt_bounce = LinearRgba::new(0.032, 0.042, 0.056, 1.0);
        let with_crypt_bounce = |materials: &mut Assets<StandardMaterial>,
                                 triple: &crate::textures::PbrTriple,
                                 tint: Color,
                                 roughness: f32,
                                 metallic: f32| {
            materials.add(StandardMaterial {
                base_color: tint,
                base_color_texture: Some(triple.diffuse.clone()),
                normal_map_texture: Some(triple.normal.clone()),
                occlusion_texture: Some(triple.arm.clone()),
                metallic_roughness_texture: Some(triple.arm.clone()),
                emissive: crypt_bounce,
                perceptual_roughness: roughness,
                metallic,
                ..default()
            })
        };
        Self {
            floor_mat: with_crypt_bounce(
                materials,
                &tex.cinema_flagstone,
                Color::srgb(0.36, 0.39, 0.44),
                0.78,
                0.0,
            ),
            sanctum_floor_mat: with_crypt_bounce(
                materials,
                &tex.cinema_flagstone,
                Color::srgb(0.34, 0.38, 0.46),
                0.68,
                0.0,
            ),
            wall_mat: with_crypt_bounce(
                materials,
                &tex.cinema_ashlar_wall,
                Color::srgb(0.34, 0.37, 0.42),
                0.88,
                0.0,
            ),
            rib_stone_mat: with_crypt_bounce(
                materials,
                &tex.cinema_cliff_granite,
                Color::srgb(0.30, 0.33, 0.39),
                0.84,
                0.0,
            ),
            pillar_mat: with_crypt_bounce(
                materials,
                &tex.limestone,
                Color::srgb(0.42, 0.44, 0.48),
                0.76,
                0.0,
            ),
            bedrock_apron_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(
                    OUTER_CRYPT_BEDROCK_BASE_RGB[0],
                    OUTER_CRYPT_BEDROCK_BASE_RGB[1],
                    OUTER_CRYPT_BEDROCK_BASE_RGB[2],
                ),
                base_color_texture: Some(tex.cinema_cliff_granite.diffuse.clone()),
                normal_map_texture: Some(tex.cinema_cliff_granite.normal.clone()),
                occlusion_texture: Some(tex.cinema_cliff_granite.arm.clone()),
                metallic_roughness_texture: Some(tex.cinema_cliff_granite.arm.clone()),
                emissive: LinearRgba::new(
                    OUTER_CRYPT_BEDROCK_EMISSIVE_RGB[0],
                    OUTER_CRYPT_BEDROCK_EMISSIVE_RGB[1],
                    OUTER_CRYPT_BEDROCK_EMISSIVE_RGB[2],
                    1.0,
                ),
                perceptual_roughness: 0.92,
                metallic: 0.0,
                ..default()
            }),
            bronze_mat: tex
                .brass
                .to_material(materials, Color::srgb(0.76, 0.56, 0.24), 0.34, 0.78),
            // Wave-11 (`P4.2`): Sculpted alpha-feathered `vfx_flame_plume` brazier flame cards
            // (eliminates blown-out solid orange/white sphere bulbs in crypts!)
            fire_mat: materials.add(StandardMaterial {
                base_color: Color::srgba(1.0, 0.76, 0.36, 0.94),
                base_color_texture: Some(tex.vfx_flame_plume.clone()),
                emissive: LinearRgba::new(3.2, 1.45, 0.32, 1.0),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                ..default()
            }),
            trigger_jade_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.32, 0.86, 0.76),
                base_color_texture: Some(tex.celadon_glaze.diffuse.clone()),
                normal_map_texture: Some(tex.celadon_glaze.normal.clone()),
                metallic_roughness_texture: Some(tex.celadon_glaze.arm.clone()),
                emissive: LinearRgba::new(0.18, 1.05, 0.88, 1.0),
                perceptual_roughness: 0.30,
                ..default()
            }),
            prop_mat: tex.oak_timber.to_material(
                materials,
                Color::srgb(0.42, 0.30, 0.20),
                0.64,
                0.08,
            ),
        }
    }

    #[cfg(test)]
    pub fn headless_default(materials: &mut Assets<StandardMaterial>) -> Self {
        let fire_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.58, 0.18),
            emissive: LinearRgba::new(4.4, 1.72, 0.28, 1.0),
            unlit: true,
            ..default()
        });
        let mut solid = |r: f32, g: f32, b: f32, rough: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                ..default()
            })
        };
        Self {
            floor_mat: solid(0.44, 0.48, 0.52, 0.76),
            sanctum_floor_mat: solid(0.40, 0.45, 0.52, 0.66),
            wall_mat: solid(0.32, 0.35, 0.40, 0.86),
            rib_stone_mat: solid(0.28, 0.31, 0.36, 0.82),
            pillar_mat: solid(0.42, 0.44, 0.46, 0.74),
            bedrock_apron_mat: solid(
                OUTER_CRYPT_BEDROCK_BASE_RGB[0],
                OUTER_CRYPT_BEDROCK_BASE_RGB[1],
                OUTER_CRYPT_BEDROCK_BASE_RGB[2],
                0.92,
            ),
            bronze_mat: solid(0.76, 0.56, 0.24, 0.34),
            fire_mat,
            trigger_jade_mat: solid(0.32, 0.86, 0.76, 0.30),
            prop_mat: solid(0.42, 0.30, 0.20, 0.64),
        }
    }
}

/// Summary returned when streaming an M106 outer frontier crypt into ECS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OuterCryptSpawnSummary {
    pub region: WorldRegionId,
    pub root_entity: Entity,
    pub rooms_spawned: usize,
    pub corridors_spawned: usize,
    pub arch_ribs_spawned: usize,
    pub pillars_spawned: usize,
    pub braziers_spawned: usize,
    pub props_spawned: usize,
}

/// Streams the M106 secret underground crypt (overworld entrance shrine + subterranean vaulted
/// `OuterCryptLayout` rooms, arch ribs, stone pillars, warm torch/brazier pools, and destructible
/// props) for any Wave 4–5B region (`R22–R31`) under `RegionEntityScope(region)`.
pub fn spawn_outer_crypt_for_region(
    region: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) -> Option<OuterCryptSpawnSummary> {
    let spec = secret_crypt_entrance_for_region(region)?;
    let layout = build_outer_crypt_layout(&spec);
    let mats = OuterCryptMaterials::from_textures(tex, materials);
    let street_props = StreetPropAssets::build(meshes, materials, tex);
    Some(spawn_outer_crypt_layout_with_props(
        &layout,
        commands,
        meshes,
        &mats,
        Some(tex),
        Some(&street_props),
    ))
}

/// Core deterministic spawner for an M106 `OuterCryptLayout` (usable live or in headless ECS tests).
#[allow(dead_code)]
pub fn spawn_outer_crypt_layout(
    layout: &OuterCryptLayout,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &OuterCryptMaterials,
    tex: Option<&ProceduralTextures>,
) -> OuterCryptSpawnSummary {
    spawn_outer_crypt_layout_with_props(layout, commands, meshes, mats, tex, None)
}

fn spawn_outer_crypt_layout_with_props(
    layout: &OuterCryptLayout,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &OuterCryptMaterials,
    tex: Option<&ProceduralTextures>,
    street_props: Option<&StreetPropAssets>,
) -> OuterCryptSpawnSummary {
    let region = layout.region;
    let floor_y = m(layout.floor_elev_mm);
    let surf_y = m(layout.surface_elev_mm);
    let cube_m = meshes.add(Cuboid::from_length(1.0));
    let cyl_m = meshes.add(Cylinder::new(0.42, 1.0));
    let flame_m = if tex.is_some() {
        meshes.add(crate::world_render::build_crossed_flame_quad_mesh(
            0.46, 0.68,
        ))
    } else {
        meshes.add(Sphere::new(0.24).mesh().ico(2).unwrap())
    };

    let mut rooms_spawned = 0usize;
    let mut corridors_spawned = 0usize;
    let mut arch_ribs_spawned = 0usize;
    let mut pillars_spawned = 0usize;
    let mut braziers_spawned = 0usize;
    let mut props_spawned = 0usize;

    // NOTE (`T2`): Do NOT tag `OuterCryptRoot` with `OverworldGroundSlab`, otherwise hiding
    // overworld slabs when entering an M106 secret crypt would also hide the subterranean rooms!
    // Tag ONLY the overworld surface `OuterCryptEntranceVis` monument below.
    let root_entity = commands
        .spawn((
            RegionEntityScope(region),
            OuterCryptRoot {
                region,
                room_count: layout.rooms.len(),
                corridor_count: layout.corridors.len(),
                prop_count: layout.props.len(),
                brazier_count: layout.braziers.len(),
            },
            Transform::IDENTITY,
            Visibility::Visible,
        ))
        .with_children(|root| {
            // 1. Overworld concealed crypt entrance shrine (`隐秘暗窟石门`) — hidden when underground
            let ex = m(layout.entrance_x_mm);
            let ez = m(layout.entrance_z_mm);
            root.spawn((
                OverworldGroundSlab,
                OuterCryptEntranceVis {
                    region,
                    trigger: layout.trigger,
                },
                Transform::from_xyz(ex, surf_y, ez),
                Visibility::Inherited,
            ))
            .with_children(|ent| {
                if let Some(t) = tex {
                    ent.spawn((
                        WorldAssetRoot(t.glb_tomb_portal_arch.clone()),
                        Transform::from_scale(Vec3::splat(0.96)),
                    ));
                } else {
                    let arch =
                        meshes.add(build_vaulted_arch_rib_mesh(3.0, 0.2, 2.2, 0.36, 0.65, 10));
                    ent.spawn((
                        Mesh3d(arch),
                        MeshMaterial3d(mats.rib_stone_mat.clone()),
                        Transform::IDENTITY,
                    ));
                }
                // Discovery trigger seal pedestal
                ent.spawn((
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(mats.trigger_jade_mat.clone()),
                    Transform::from_xyz(0.0, 0.55, 1.25).with_scale(Vec3::new(0.75, 1.10, 0.75)),
                ));
                ent.spawn((
                    PointLight {
                        color: Color::srgb(0.32, 0.88, 0.78),
                        intensity: 14_000.0,
                        range: 10.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 1.85, 1.25),
                ));
            });

            // 2..6. Subterranean Crypt Container (`OuterCryptSubterraneanVis`): starts `Hidden`
            //       above ground so zero subterranean lights bleed up onto sunlit plazas (`tour_13`/`17`)
            //       and flips to `Visibility::Inherited` ONLY when underground in an M106 outer crypt!
            root.spawn((
                OuterCryptSubterraneanVis { region },
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .with_children(|sub| {
                // 0. Wave-13 (`M121`, `tour_15.png`): Recessed UV-tiled subterranean basalt/quarry
                //    bedrock apron slab (`floor_y - 0.14 m`, `+28 m` margin, `NotShadowCaster`) plus
                //    perimeter Taihu basalt rock ledges & soft cool-slate rim bounce fills (`range <= 20 m`).
                let mut min_x = f32::INFINITY;
                let mut max_x = f32::NEG_INFINITY;
                let mut min_z = f32::INFINITY;
                let mut max_z = f32::NEG_INFINITY;
                for r in &layout.rooms {
                    min_x = min_x.min(m(r.min_x_mm));
                    max_x = max_x.max(m(r.max_x_mm));
                    min_z = min_z.min(m(r.min_z_mm));
                    max_z = max_z.max(m(r.max_z_mm));
                }
                for c in &layout.corridors {
                    min_x = min_x.min(m(c.min_x_mm));
                    max_x = max_x.max(m(c.max_x_mm));
                    min_z = min_z.min(m(c.min_z_mm));
                    max_z = max_z.max(m(c.max_z_mm));
                }
                if !min_x.is_finite() {
                    let ex0 = m(layout.entrance_x_mm);
                    let ez0 = m(layout.entrance_z_mm);
                    min_x = ex0 - 12.0;
                    max_x = ex0 + 12.0;
                    min_z = ez0 - 12.0;
                    max_z = ez0 + 12.0;
                }
                let apron_cx = (min_x + max_x) * 0.5;
                let apron_cz = (min_z + max_z) * 0.5;
                let apron_w = (max_x - min_x) + OUTER_CRYPT_BEDROCK_MARGIN_M * 2.0;
                let apron_d = (max_z - min_z) + OUTER_CRYPT_BEDROCK_MARGIN_M * 2.0;
                let apron_top_y = floor_y - OUTER_CRYPT_BEDROCK_RECESS_M;
                let apron_mesh = meshes.add(tiled_box_mesh(
                    apron_w,
                    OUTER_CRYPT_BEDROCK_THICKNESS_M,
                    apron_d,
                    OUTER_CRYPT_BEDROCK_TILE_M,
                ));
                sub.spawn((
                    OuterCryptBedrockApronVis { region },
                    Mesh3d(apron_mesh),
                    MeshMaterial3d(mats.bedrock_apron_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(
                        apron_cx,
                        apron_top_y - OUTER_CRYPT_BEDROCK_THICKNESS_M * 0.5,
                        apron_cz,
                    ),
                ));
                let span_x = (max_x - min_x) * 0.5;
                let span_z = (max_z - min_z) * 0.5;
                let overlaps_chamber = |px: f32, pz: f32, pad: f32| {
                    layout.rooms.iter().any(|r| {
                        px >= m(r.min_x_mm) - pad
                            && px <= m(r.max_x_mm) + pad
                            && pz >= m(r.min_z_mm) - pad
                            && pz <= m(r.max_z_mm) + pad
                    }) || layout.corridors.iter().any(|c| {
                        px >= m(c.min_x_mm) - pad
                            && px <= m(c.max_x_mm) + pad
                            && pz >= m(c.min_z_mm) - pad
                            && pz <= m(c.max_z_mm) + pad
                    })
                };
                // Wave-14 (`M122`, `tour_15/16`): Stepped quarry basalt rock terraces breaking up
                // flat perimeter apron expanses with varied dark basalt silhouettes (`NotShadowCaster`).
                for k in 0..OUTER_CRYPT_BASALT_LEDGE_COUNT {
                    let ang = (k as f32 / OUTER_CRYPT_BASALT_LEDGE_COUNT as f32)
                        * std::f32::consts::TAU
                        + 0.34;
                    let lw = 4.4 + (k % 3) as f32 * 1.15;
                    let ld = 2.6 + ((k + 1) % 3) as f32 * 0.65;
                    let lh = 0.42 + (k % 4) as f32 * 0.18;
                    let mut dist_extra = 4.8 + (k % 2) as f32 * 3.2;
                    let mut lx = apron_cx + ang.cos() * (span_x + dist_extra);
                    let mut lz = apron_cz + ang.sin() * (span_z + dist_extra);
                    while overlaps_chamber(lx, lz, lw.max(ld) * 0.55 + 1.6) && dist_extra < 22.0 {
                        dist_extra += 3.5;
                        lx = apron_cx + ang.cos() * (span_x + dist_extra);
                        lz = apron_cz + ang.sin() * (span_z + dist_extra);
                    }
                    let ledge_mesh = meshes.add(tiled_box_mesh(lw, lh, ld, 1.15));
                    sub.spawn((
                        OuterCryptBasaltLedgeVis { region },
                        Mesh3d(ledge_mesh),
                        MeshMaterial3d(mats.rib_stone_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(lx, apron_top_y + lh * 0.42, lz)
                            .with_rotation(Quat::from_rotation_y(ang + 0.45)),
                    ));
                }
                if let Some(t) = tex {
                    for k in 0..24i32 {
                        let ang = (k as f32 / 24.0) * std::f32::consts::TAU + 0.15;
                        let ring_pad = if k % 2 == 0 {
                            4.5 + (k % 3) as f32 * 2.2
                        } else {
                            9.6 + ((k + 1) % 3) as f32 * 2.8
                        };
                        let rx = apron_cx + ang.cos() * (span_x + ring_pad);
                        let rz = apron_cz + ang.sin() * (span_z + ring_pad);
                        if overlaps_chamber(rx, rz, 2.3) {
                            continue;
                        }
                        sub.spawn((
                            WorldAssetRoot(t.glb_taihu_rock.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(rx, apron_top_y - 0.10, rz)
                                .with_rotation(Quat::from_rotation_y(ang * 1.37))
                                .with_scale(Vec3::splat(1.05 + (k % 4) as f32 * 0.30)),
                        ));
                    }
                }
                // Restrained cool-slate subterranean perimeter bounce fills (`range <= 16 m`, hidden above ground!)
                for &(sx, sz) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let lx = apron_cx + sx * ((max_x - min_x) * 0.5 + 8.5);
                    let lz = apron_cz + sz * ((max_z - min_z) * 0.5 + 8.5);
                    sub.spawn((
                        PointLight {
                            color: Color::srgb(0.42, 0.56, 0.72),
                            intensity: OUTER_CRYPT_PERIMETER_LIGHT_INTENSITY,
                            range: OUTER_CRYPT_PERIMETER_LIGHT_RANGE_M,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(lx, floor_y + 4.4, lz),
                    ));
                }

                // 2. Subterranean chambers with vaulted stone arch ribs & fluted octagonal stone pillars
                for room in &layout.rooms {
                    rooms_spawned += 1;
                    let cx = m(room.center_x_mm());
                    let cz = m(room.center_z_mm());
                    let rw = m(room.span_x_mm());
                    let rd = m(room.span_z_mm());
                    let ceil_h = m(room.ceiling_mm).max(3.4);
                    let spring_y = ceil_h - 1.35;
                    let rise_m = (rw * 0.22).clamp(0.95, 1.95);

                    let fmat = if room.role == CryptRoomRole::ReliquaryBossSanctum {
                        mats.sanctum_floor_mat.clone()
                    } else {
                        mats.floor_mat.clone()
                    };
                    let floor_mesh = meshes.add(tiled_box_mesh(rw + 0.6, 0.70, rd + 0.6, 1.8));
                    sub.spawn((
                        OuterCryptRoomVis {
                            region,
                            room_id: room.room_id,
                            role: room.role,
                        },
                        Mesh3d(floor_mesh),
                        MeshMaterial3d(fmat),
                        Transform::from_xyz(cx, floor_y - 0.35, cz),
                    ));

                    // North & Side cutaway ashlar walls (South kept low cutaway for isometric sightline)
                    let wall_t = 0.64f32;
                    let north_wall =
                        meshes.add(tiled_box_mesh(rw + wall_t * 2.0, ceil_h, wall_t, 2.0));
                    sub.spawn((
                        Mesh3d(north_wall),
                        MeshMaterial3d(mats.wall_mat.clone()),
                        Transform::from_xyz(
                            cx,
                            floor_y + ceil_h * 0.5,
                            m(room.min_z_mm) - wall_t * 0.5,
                        ),
                    ));
                    for side in [-1.0f32, 1.0] {
                        let side_wall = meshes.add(tiled_box_mesh(wall_t, ceil_h, rd + 0.4, 2.0));
                        sub.spawn((
                            Mesh3d(side_wall),
                            MeshMaterial3d(mats.wall_mat.clone()),
                            Transform::from_xyz(
                                cx + side * (rw * 0.5 + wall_t * 0.5),
                                floor_y + ceil_h * 0.5,
                                cz,
                            ),
                        ));
                    }

                    // Overhead curved stone vaulted arch ribs (`拱券石肋`) — 3 ribs per chamber
                    let rib_mesh = meshes.add(build_vaulted_arch_rib_mesh(
                        rw + 0.5,
                        spring_y,
                        rise_m,
                        0.42,
                        0.54,
                        12,
                    ));
                    for &z_frac in &[-0.32f32, 0.0, 0.32] {
                        arch_ribs_spawned += 1;
                        sub.spawn((
                            OuterCryptArchRibVis {
                                region,
                                room_id: room.room_id,
                            },
                            Mesh3d(rib_mesh.clone()),
                            MeshMaterial3d(mats.rib_stone_mat.clone()),
                            Transform::from_xyz(cx, floor_y, cz + rd * z_frac),
                        ));
                    }

                    // Carved octagonal stone pillars supporting the vaulted arch ribs at room bays
                    let pillar_mesh =
                        meshes.add(build_carved_crypt_pillar_mesh(spring_y + 0.25, 0.34));
                    for &(sx, sz) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        pillars_spawned += 1;
                        sub.spawn((
                            OuterCryptPillarVis {
                                region,
                                room_id: room.room_id,
                            },
                            Mesh3d(pillar_mesh.clone()),
                            MeshMaterial3d(mats.pillar_mat.clone()),
                            Transform::from_xyz(
                                cx + sx * (rw * 0.44),
                                floor_y,
                                cz + sz * (rd * 0.34),
                            ),
                        ));
                    }

                    // Restrained cool deep-vault keystone fill (`W14-3`) so warm bronze braziers
                    // dominate torchlit chiaroscuro contrast while arch ribs stay legible above crush.
                    sub.spawn((
                        PointLight {
                            color: if room.role == CryptRoomRole::ReliquaryBossSanctum {
                                Color::srgb(0.50, 0.72, 0.86)
                            } else {
                                Color::srgb(0.48, 0.64, 0.78)
                            },
                            intensity: OUTER_CRYPT_KEYSTONE_LIGHT_INTENSITY,
                            range: (rw.max(rd) * 1.45).clamp(14.0, 22.0),
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(cx, floor_y + spring_y + rise_m * 0.6, cz),
                    ));
                }

                // 3. Vaulted connecting stone corridors between rooms (zero flat bare cuboid strips!)
                for corr in &layout.corridors {
                    corridors_spawned += 1;
                    let cx = m((corr.min_x_mm + corr.max_x_mm) / 2);
                    let cz = m((corr.min_z_mm + corr.max_z_mm) / 2);
                    let cw = m(corr.max_x_mm - corr.min_x_mm).max(2.4);
                    let cd = m(corr.max_z_mm - corr.min_z_mm).max(2.4);
                    let ch = m(corr.ceiling_mm).max(3.4);
                    let cfloor = meshes.add(tiled_box_mesh(cw + 0.4, 0.64, cd + 0.4, 1.6));
                    sub.spawn((
                        Mesh3d(cfloor),
                        MeshMaterial3d(mats.floor_mat.clone()),
                        Transform::from_xyz(cx, floor_y - 0.32, cz),
                    ));
                    let span = cw.min(cd);
                    let rib = meshes.add(build_vaulted_arch_rib_mesh(
                        span + 0.3,
                        ch - 1.0,
                        0.92,
                        0.34,
                        0.44,
                        10,
                    ));
                    let yaw = if cw > cd {
                        std::f32::consts::FRAC_PI_2
                    } else {
                        0.0
                    };
                    for &t_off in &[-0.28f32, 0.28] {
                        arch_ribs_spawned += 1;
                        let (rx, rz) = if cw > cd {
                            (cx + cw * t_off, cz)
                        } else {
                            (cx, cz + cd * t_off)
                        };
                        sub.spawn((
                            OuterCryptArchRibVis {
                                region,
                                room_id: corr.from_room_id,
                            },
                            Mesh3d(rib.clone()),
                            MeshMaterial3d(mats.rib_stone_mat.clone()),
                            Transform::from_xyz(rx, floor_y, rz)
                                .with_rotation(Quat::from_rotation_y(yaw)),
                        ));
                    }
                }

                // 4. Warm torch / sculpted bronze floor brazier pools creating dramatic chiaroscuro
                for spot in &layout.braziers {
                    braziers_spawned += 1;
                    let bx = m(spot.x_mm);
                    let bz = m(spot.z_mm);
                    sub.spawn((
                        OuterCryptBrazierVis {
                            region,
                            room_id: spot.room_id,
                        },
                        Transform::from_xyz(bx, floor_y, bz),
                        Visibility::Inherited,
                    ))
                    .with_children(|br| {
                        if let Some(t) = tex {
                            br.spawn((
                                WorldAssetRoot(t.glb_m87_palace_floor_brazier.clone()),
                                Transform::from_scale(Vec3::splat(0.95)),
                            ));
                        } else {
                            br.spawn((
                                Mesh3d(cyl_m.clone()),
                                MeshMaterial3d(mats.bronze_mat.clone()),
                                Transform::from_xyz(0.0, 0.56, 0.0)
                                    .with_scale(Vec3::new(0.76, 1.12, 0.76)),
                            ));
                        }
                        br.spawn((
                            Mesh3d(flame_m.clone()),
                            MeshMaterial3d(mats.fire_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 1.04, 0.0),
                        ));
                        br.spawn((
                            PointLight {
                                color: Color::srgb(1.0, 0.76, 0.44),
                                intensity: if spot.is_sanctum { 108_000.0 } else { 84_000.0 },
                                range: if spot.is_sanctum { 19.0 } else { 16.5 },
                                shadow_maps_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.0, 1.42, 0.0),
                        ));
                    });
                }

                // 5. Destructible subterranean substance props (`DestructibleCryptProp`)
                for prop in &layout.props {
                    props_spawned += 1;
                    let px = m(prop.x_mm);
                    let pz = m(prop.z_mm);
                    if let Some(sp) = street_props
                        && uses_sculpted_street_prop(prop.kind)
                    {
                        sub.spawn((
                            OuterCryptPropVis {
                                region,
                                prop_id: prop.prop_id,
                                kind: prop.kind,
                            },
                            Transform::from_xyz(px, floor_y, pz).with_scale(Vec3::splat(1.04)),
                            Visibility::Inherited,
                        ))
                        .with_children(|p| match prop.kind {
                            PropKind::WaterCistern => spawn_water_cistern(p, sp),
                            PropKind::OilPressVat => spawn_oil_press_vat(p, sp),
                            PropKind::CargoBale => spawn_cargo_cask(p, sp),
                            _ => {}
                        });
                    } else if let Some(t) = tex {
                        let glb = match prop.kind {
                            PropKind::IncenseCenser => t.glb_m87_bronze_incense_censer.clone(),
                            PropKind::WineJar => t.glb_wine_jar.clone(),
                            PropKind::WineVat => t.glb_wine_vat.clone(),
                            PropKind::TimberCrate => t.prop_market_crates.clone(),
                            _ => t.glb_bronze_ding.clone(),
                        };
                        sub.spawn((
                            OuterCryptPropVis {
                                region,
                                prop_id: prop.prop_id,
                                kind: prop.kind,
                            },
                            WorldAssetRoot(glb),
                            Transform::from_xyz(px, floor_y, pz).with_scale(Vec3::splat(1.05)),
                        ));
                    } else {
                        sub.spawn((
                            OuterCryptPropVis {
                                region,
                                prop_id: prop.prop_id,
                                kind: prop.kind,
                            },
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.prop_mat.clone()),
                            Transform::from_xyz(px, floor_y + 0.45, pz)
                                .with_scale(Vec3::new(0.85, 0.90, 0.85)),
                        ));
                    }
                }

                // 6. Guaranteed Elden Ring-style exit shortcut shrine (`归途石龛`)
                let sx = m(layout.shortcut_x_mm);
                let sz = m(layout.shortcut_z_mm);
                if let Some(t) = tex {
                    sub.spawn((
                        WorldAssetRoot(t.glb_stone_stupa_brazier.clone()),
                        Transform::from_xyz(sx, floor_y, sz).with_scale(Vec3::splat(1.08)),
                    ));
                } else {
                    sub.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.trigger_jade_mat.clone()),
                        Transform::from_xyz(sx, floor_y + 0.9, sz)
                            .with_scale(Vec3::new(0.8, 1.8, 0.8)),
                    ));
                }
            });
        })
        .id();

    OuterCryptSpawnSummary {
        region,
        root_entity,
        rooms_spawned,
        corridors_spawned,
        arch_ribs_spawned,
        pillars_spawned,
        braziers_spawned,
        props_spawned,
    }
}

// =============================================================================
// Wave-22 (`W22-6`): Concealed Secret Entrances, Subtle Clues & Walkable 3D Realms
// =============================================================================

/// Shared textured PBR + linear VFX material bundle for Wave-22 concealed secret entrances &
/// walkable subterranean realms (zero untextured lit `StandardMaterial` literals in production!).
#[derive(Clone)]
pub struct SecretRealmMaterials {
    pub stone_floor_mat: Handle<StandardMaterial>,
    pub sanctum_floor_mat: Handle<StandardMaterial>,
    pub ashlar_wall_mat: Handle<StandardMaterial>,
    pub mossy_ruin_mat: Handle<StandardMaterial>,
    pub bedrock_apron_mat: Handle<StandardMaterial>,
    pub wood_mat: Handle<StandardMaterial>,
    pub iron_grate_mat: Handle<StandardMaterial>,
    pub bronze_mat: Handle<StandardMaterial>,
    pub water_curtain_mat: Handle<StandardMaterial>,
    pub canal_water_mat: Handle<StandardMaterial>,
    pub rune_seal_mat: Handle<StandardMaterial>,
    pub cold_mist_mat: Handle<StandardMaterial>,
    pub jade_lit_mat: Handle<StandardMaterial>,
    pub fire_lit_mat: Handle<StandardMaterial>,
    pub hazard_mat: Handle<StandardMaterial>,
    pub lantern_glow_mat: Handle<StandardMaterial>,
}

impl SecretRealmMaterials {
    pub fn from_textures(
        tex: &ProceduralTextures,
        materials: &mut Assets<StandardMaterial>,
        runes_mist_tex: Option<Handle<Image>>,
    ) -> Self {
        let bounce = LinearRgba::new(0.030, 0.040, 0.054, 1.0);
        let mk_pbr = |materials: &mut Assets<StandardMaterial>,
                      triple: &crate::textures::PbrTriple,
                      tint: Color,
                      roughness: f32,
                      metallic: f32,
                      emissive: LinearRgba| {
            materials.add(StandardMaterial {
                base_color: tint,
                base_color_texture: Some(triple.diffuse.clone()),
                normal_map_texture: Some(triple.normal.clone()),
                occlusion_texture: Some(triple.arm.clone()),
                metallic_roughness_texture: Some(triple.arm.clone()),
                emissive,
                perceptual_roughness: roughness,
                metallic,
                ..default()
            })
        };
        let rune_tex = runes_mist_tex.clone();
        Self {
            stone_floor_mat: mk_pbr(
                materials,
                &tex.cinema_flagstone,
                Color::srgb(0.36, 0.39, 0.43),
                0.76,
                0.0,
                bounce,
            ),
            sanctum_floor_mat: mk_pbr(
                materials,
                &tex.cinema_flagstone,
                Color::srgb(0.32, 0.38, 0.44),
                0.66,
                0.0,
                LinearRgba::new(0.034, 0.050, 0.062, 1.0),
            ),
            ashlar_wall_mat: mk_pbr(
                materials,
                &tex.cinema_ashlar_wall,
                Color::srgb(0.33, 0.36, 0.40),
                0.86,
                0.0,
                bounce,
            ),
            mossy_ruin_mat: mk_pbr(
                materials,
                &tex.cinema_cliff_granite,
                Color::srgb(0.28, 0.36, 0.31),
                0.88,
                0.0,
                LinearRgba::new(0.022, 0.034, 0.030, 1.0),
            ),
            bedrock_apron_mat: mk_pbr(
                materials,
                &tex.cinema_cliff_granite,
                Color::srgb(
                    OUTER_CRYPT_BEDROCK_BASE_RGB[0],
                    OUTER_CRYPT_BEDROCK_BASE_RGB[1],
                    OUTER_CRYPT_BEDROCK_BASE_RGB[2],
                ),
                0.92,
                0.0,
                LinearRgba::new(
                    OUTER_CRYPT_BEDROCK_EMISSIVE_RGB[0],
                    OUTER_CRYPT_BEDROCK_EMISSIVE_RGB[1],
                    OUTER_CRYPT_BEDROCK_EMISSIVE_RGB[2],
                    1.0,
                ),
            ),
            wood_mat: tex.oak_timber.to_material(
                materials,
                Color::srgb(0.38, 0.27, 0.18),
                0.72,
                0.04,
            ),
            iron_grate_mat: tex.bare_steel.to_material(
                materials,
                Color::srgb(0.28, 0.32, 0.36),
                0.48,
                0.78,
            ),
            bronze_mat: tex
                .brass
                .to_material(materials, Color::srgb(0.76, 0.58, 0.26), 0.34, 0.80),
            water_curtain_mat: materials.add(StandardMaterial {
                base_color: Color::srgba(0.56, 0.78, 0.84, 0.48),
                base_color_texture: rune_tex.clone(),
                emissive: LinearRgba::new(0.10, 0.22, 0.28, 1.0),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                ..default()
            }),
            canal_water_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.06, 0.18, 0.24),
                normal_map_texture: Some(tex.water_normal.clone()),
                emissive: LinearRgba::new(0.016, 0.082, 0.110, 1.0),
                perceptual_roughness: 0.12,
                metallic: 0.20,
                reflectance: 0.88,
                ..default()
            }),
            rune_seal_mat: materials.add(StandardMaterial {
                base_color: Color::srgba(0.46, 0.84, 0.76, 0.72),
                base_color_texture: rune_tex.clone(),
                emissive: LinearRgba::new(0.22, 0.92, 0.78, 1.0),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                ..default()
            }),
            cold_mist_mat: materials.add(StandardMaterial {
                base_color: Color::srgba(0.68, 0.78, 0.82, 0.24),
                base_color_texture: rune_tex,
                emissive: LinearRgba::new(0.08, 0.14, 0.18, 1.0),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                ..default()
            }),
            jade_lit_mat: mk_pbr(
                materials,
                &tex.celadon_glaze,
                Color::srgb(0.38, 0.86, 0.76),
                0.30,
                0.08,
                LinearRgba::new(0.20, 1.15, 0.94, 1.0),
            ),
            fire_lit_mat: materials.add(StandardMaterial {
                base_color: Color::srgba(1.0, 0.76, 0.36, 0.92),
                base_color_texture: Some(tex.vfx_flame_plume.clone()),
                emissive: LinearRgba::new(3.0, 1.38, 0.30, 1.0),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                ..default()
            }),
            hazard_mat: mk_pbr(
                materials,
                &tex.cinema_ashlar_wall,
                Color::srgb(0.62, 0.26, 0.18),
                0.62,
                0.15,
                LinearRgba::new(0.45, 0.12, 0.06, 1.0),
            ),
            lantern_glow_mat: materials.add(StandardMaterial {
                base_color: Color::srgba(0.98, 0.82, 0.44, 0.92),
                emissive: LinearRgba::new(2.2, 1.35, 0.42, 1.0),
                unlit: true,
                ..default()
            }),
        }
    }

    #[cfg(test)]
    pub fn headless_default(materials: &mut Assets<StandardMaterial>) -> Self {
        let mut unlit = |r: f32, g: f32, b: f32, a: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgba(r, g, b, a),
                unlit: true,
                ..default()
            })
        };
        Self {
            stone_floor_mat: unlit(0.36, 0.39, 0.43, 1.0),
            sanctum_floor_mat: unlit(0.32, 0.38, 0.44, 1.0),
            ashlar_wall_mat: unlit(0.33, 0.36, 0.40, 1.0),
            mossy_ruin_mat: unlit(0.28, 0.36, 0.31, 1.0),
            bedrock_apron_mat: unlit(0.14, 0.16, 0.20, 1.0),
            wood_mat: unlit(0.38, 0.27, 0.18, 1.0),
            iron_grate_mat: unlit(0.28, 0.32, 0.36, 1.0),
            bronze_mat: unlit(0.76, 0.58, 0.26, 1.0),
            water_curtain_mat: unlit(0.56, 0.78, 0.84, 0.48),
            canal_water_mat: unlit(0.06, 0.18, 0.24, 1.0),
            rune_seal_mat: unlit(0.46, 0.84, 0.76, 0.72),
            cold_mist_mat: unlit(0.68, 0.78, 0.82, 0.24),
            jade_lit_mat: unlit(0.38, 0.86, 0.76, 1.0),
            fire_lit_mat: unlit(1.0, 0.76, 0.36, 0.92),
            hazard_mat: unlit(0.62, 0.26, 0.18, 1.0),
            lantern_glow_mat: unlit(0.98, 0.82, 0.44, 0.92),
        }
    }
}

/// Telemetry summary returned when spawning concealed Wave-22 secret realm entrance(s).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmEntranceSummary {
    pub region: WorldRegionId,
    pub entrances_spawned: usize,
    pub clues_spawned: usize,
    pub puzzle_pieces_spawned: usize,
}

/// Telemetry summary returned when building a walkable 3D subterranean `SecretRealmLayout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretRealmLayoutSpawnSummary {
    pub realm: SecretRealmId,
    pub archetype: SecretRealmArchetype,
    pub root_entity: Entity,
    pub rooms_spawned: usize,
    pub corridors_spawned: usize,
    pub stair_treads_spawned: usize,
    pub pillars_spawned: usize,
    pub bridges_spawned: usize,
    pub services_spawned: usize,
    pub alcoves_spawned: usize,
    pub levers_spawned: usize,
    pub traps_spawned: usize,
}

/// Spawns one disguised Wave-22 secret entrance (one of 6 `SecretEntranceKind` silhouettes),
/// its interactive multi-step puzzle pieces (`BaguaTrigramDial`, `WuXingBrazierSequence`,
/// `HarmonicBellChimes`, `WeightedStelePlates`), and its 2 subtle non-spoiler environmental clues.
#[allow(clippy::too_many_arguments)]
pub fn spawn_secret_realm_entrance_assembly(
    spec: &SecretRealmSpec,
    surface_y_m: f32,
    clue_y_m: [f32; 2],
    scope_region: Option<WorldRegionId>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &SecretRealmMaterials,
    tex: Option<&ProceduralTextures>,
) -> (Entity, usize, usize) {
    let cube_m = meshes.add(Cuboid::from_length(1.0));
    let cyl_m = meshes.add(Cylinder::new(0.5, 1.0));
    let ring_m = meshes.add(build_ring_mesh(0.68, 1.0, 24));
    let arch_m = meshes.add(build_vaulted_arch_rib_mesh(3.2, 0.25, 2.1, 0.36, 0.72, 10));
    let ex = m(spec.entrance_x_mm);
    let ez = m(spec.entrance_z_mm);

    let mut root_cmd = commands.spawn((
        OverworldGroundSlab,
        SecretRealmEntranceRoot {
            realm: spec.id,
            region: spec.region,
            entrance_kind: spec.entrance_kind,
            puzzle_kind: spec.puzzle_kind,
        },
        Transform::from_xyz(ex, surface_y_m, ez),
        Visibility::Visible,
    ));
    if let Some(reg) = scope_region {
        root_cmd.insert(RegionEntityScope(reg));
    }
    let puzzle_count = usize::from(spec.puzzle_step_count);

    let root_ent = root_cmd
        .with_children(|p| {
            // 1. Disguised 3D Entrance Assembly tailored strictly to `spec.entrance_kind` (NEVER an open door!)
            match spec.entrance_kind {
                SecretEntranceKind::WaterfallCavern => {
                    // Mossy dark rock cleft arch + cascading translucent waterfall curtain + sliding back seal
                    p.spawn((
                        Mesh3d(arch_m.clone()),
                        MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -0.45).with_scale(Vec3::new(1.15, 1.25, 1.4)),
                    ));
                    for side in [-1.0f32, 1.0f32] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                            Transform::from_xyz(side * 1.95, 1.65, -0.55)
                                .with_scale(Vec3::new(1.25, 3.4, 1.8)),
                        ));
                    }
                    // Cascading waterfall sheet veiling the cavern cleft
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.water_curtain_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 1.70, 0.36)
                            .with_scale(Vec3::new(2.75, 3.35, 0.14)),
                    ));
                    let closed_pos = Vec3::new(0.0, 1.35, -0.42);
                    p.spawn((
                        SecretRealmSealedDoorVis {
                            realm: spec.id,
                            entrance_kind: spec.entrance_kind,
                            closed_pos,
                        },
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_translation(closed_pos)
                            .with_scale(Vec3::new(2.2, 2.6, 0.42)),
                    ));
                }
                SecretEntranceKind::DisguisedDryWell => {
                    // Moss-choked circular stone well curb + weathered timber windlass + pivoting stone cap
                    p.spawn((
                        Mesh3d(ring_m.clone()),
                        MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                        Transform::from_xyz(0.0, 0.85, 0.0).with_scale(Vec3::new(1.65, 1.0, 1.65)),
                    ));
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(0.0, 0.42, 0.0).with_scale(Vec3::new(2.8, 0.84, 2.8)),
                    ));
                    for side in [-1.0f32, 1.0f32] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.wood_mat.clone()),
                            Transform::from_xyz(side * 1.28, 1.42, 0.0)
                                .with_scale(Vec3::new(0.18, 2.1, 0.18)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.wood_mat.clone()),
                        Transform::from_xyz(0.0, 2.28, 0.0)
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.16, 2.75, 0.16)),
                    ));
                    let closed_pos = Vec3::new(0.0, 0.88, 0.0);
                    p.spawn((
                        SecretRealmSealedDoorVis {
                            realm: spec.id,
                            entrance_kind: spec.entrance_kind,
                            closed_pos,
                        },
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                        Transform::from_translation(closed_pos)
                            .with_scale(Vec3::new(2.15, 0.18, 2.15)),
                    ));
                }
                SecretEntranceKind::CliffsideCrevice => {
                    // Twin angled granite rock buttresses wedging a vine-draped cliff fissure
                    for side in [-1.0f32, 1.0f32] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                            Transform::from_xyz(side * 1.65, 1.85, -0.30)
                                .with_rotation(Quat::from_rotation_z(-side * 0.14))
                                .with_scale(Vec3::new(1.55, 3.85, 1.90)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                        Transform::from_xyz(0.0, 3.45, -0.35)
                            .with_scale(Vec3::new(3.8, 0.95, 1.95)),
                    ));
                    let closed_pos = Vec3::new(0.0, 1.45, -0.25);
                    p.spawn((
                        SecretRealmSealedDoorVis {
                            realm: spec.id,
                            entrance_kind: spec.entrance_kind,
                            closed_pos,
                        },
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_translation(closed_pos)
                            .with_scale(Vec3::new(1.55, 2.85, 0.45)),
                    ));
                }
                SecretEntranceKind::RotatableBuddhistShrine => {
                    // Carved Song stone Buddhist niche pedestal + rotatable bronze statue pivot door
                    p.spawn((
                        Mesh3d(arch_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -0.50).with_scale(Vec3::new(1.05, 1.15, 1.2)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(0.0, 0.36, 0.0).with_scale(Vec3::new(2.2, 0.72, 1.7)),
                    ));
                    let closed_pos = Vec3::new(0.0, 1.38, 0.02);
                    p.spawn((
                        SecretRealmSealedDoorVis {
                            realm: spec.id,
                            entrance_kind: spec.entrance_kind,
                            closed_pos,
                        },
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.bronze_mat.clone()),
                        Transform::from_translation(closed_pos)
                            .with_scale(Vec3::new(1.05, 1.75, 0.88)),
                    ));
                }
                SecretEntranceKind::HearthstoneCellarTrapdoor => {
                    // Brick Song hearth surround + iron-bound flagstone floor slab trapdoor
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(0.0, 0.55, -1.10)
                            .with_scale(Vec3::new(2.6, 1.10, 0.75)),
                    ));
                    for side in [-1.0f32, 1.0f32] {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                            Transform::from_xyz(side * 1.15, 0.34, 0.05)
                                .with_scale(Vec3::new(0.32, 0.68, 2.2)),
                        ));
                    }
                    let closed_pos = Vec3::new(0.0, 0.12, 0.10);
                    p.spawn((
                        SecretRealmSealedDoorVis {
                            realm: spec.id,
                            entrance_kind: spec.entrance_kind,
                            closed_pos,
                        },
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.iron_grate_mat.clone()),
                        Transform::from_translation(closed_pos)
                            .with_scale(Vec3::new(1.85, 0.18, 1.85)),
                    ));
                }
                SecretEntranceKind::SunkenCanalSluiceGrate => {
                    // Stone quay culvert arch + wrought-iron vertical sluice grate bars
                    p.spawn((
                        Mesh3d(arch_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -0.35).with_scale(Vec3::new(1.10, 1.05, 1.5)),
                    ));
                    p.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.canal_water_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.05, 0.75).with_scale(Vec3::new(2.8, 0.08, 2.2)),
                    ));
                    let closed_pos = Vec3::new(0.0, 1.15, -0.10);
                    p.spawn((
                        SecretRealmSealedDoorVis {
                            realm: spec.id,
                            entrance_kind: spec.entrance_kind,
                            closed_pos,
                        },
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.iron_grate_mat.clone()),
                        Transform::from_translation(closed_pos)
                            .with_scale(Vec3::new(2.35, 2.15, 0.22)),
                    ));
                }
            }

            // 2. Subtle Ground-Level Cold-Draft Mist Wisp (always restrained, zero neon beacon)
            p.spawn((
                Mesh3d(cube_m.clone()),
                MeshMaterial3d(mats.cold_mist_mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, 0.22, 1.15).with_scale(Vec3::new(2.4, 0.34, 1.6)),
            ));

            // 3. Carved Rune Seal Decal (`secret_dungeon_runes_mist.png`, `is_srgb = false`):
            //    starts `Visibility::Hidden` so ZERO spoilers leak while `DiscoveryStage::Hidden`!
            p.spawn((
                SecretRealmRuneSealVis { realm: spec.id },
                Mesh3d(ring_m.clone()),
                MeshMaterial3d(mats.rune_seal_mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, 0.08, 1.35).with_scale(Vec3::new(1.25, 1.0, 1.25)),
                Visibility::Hidden,
            ));

            // 4. Multi-Step Interactive Puzzle Props arranged cleanly in front of the concealed entrance
            for step_idx in 0..spec.puzzle_step_count {
                let frac = if spec.puzzle_step_count <= 1 {
                    0.5
                } else {
                    f32::from(step_idx) / f32::from(spec.puzzle_step_count - 1)
                };
                let angle = (frac - 0.5) * 1.45;
                let px = angle.sin() * 2.85;
                let pz = 1.65 + angle.cos() * 1.15;
                match spec.puzzle_kind {
                    SecretPuzzleKind::BaguaTrigramDial => {
                        let base_y = 0.62;
                        p.spawn((
                            SecretRealmPuzzleStepVis {
                                realm: spec.id,
                                step_idx,
                                kind: spec.puzzle_kind,
                                base_y,
                            },
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                            Transform::from_xyz(px, base_y, pz)
                                .with_scale(Vec3::new(0.72, 0.96, 0.72)),
                        ));
                    }
                    SecretPuzzleKind::WuXingBrazierSequence => {
                        if let Some(t) = tex {
                            p.spawn((
                                WorldAssetRoot(t.glb_bronze_ding.clone()),
                                Transform::from_xyz(px, 0.0, pz).with_scale(Vec3::splat(0.74)),
                            ));
                        } else {
                            p.spawn((
                                Mesh3d(cyl_m.clone()),
                                MeshMaterial3d(mats.bronze_mat.clone()),
                                Transform::from_xyz(px, 0.42, pz)
                                    .with_scale(Vec3::new(0.62, 0.84, 0.62)),
                            ));
                        }
                        let base_y = 1.02;
                        p.spawn((
                            SecretRealmPuzzleStepVis {
                                realm: spec.id,
                                step_idx,
                                kind: spec.puzzle_kind,
                                base_y,
                            },
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.fire_lit_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(px, base_y, pz).with_scale(Vec3::splat(0.38)),
                            Visibility::Hidden,
                        ));
                    }
                    SecretPuzzleKind::HarmonicBellChimes => {
                        p.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.wood_mat.clone()),
                            Transform::from_xyz(px, 1.05, pz)
                                .with_scale(Vec3::new(0.14, 2.1, 0.14)),
                        ));
                        let base_y = 1.48;
                        p.spawn((
                            SecretRealmPuzzleStepVis {
                                realm: spec.id,
                                step_idx,
                                kind: spec.puzzle_kind,
                                base_y,
                            },
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.bronze_mat.clone()),
                            Transform::from_xyz(px, base_y, pz + 0.14)
                                .with_scale(Vec3::new(0.34, 0.56, 0.34)),
                        ));
                    }
                    SecretPuzzleKind::WeightedStelePlates => {
                        let base_y = 0.12;
                        p.spawn((
                            SecretRealmPuzzleStepVis {
                                realm: spec.id,
                                step_idx,
                                kind: spec.puzzle_kind,
                                base_y,
                            },
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                            Transform::from_xyz(px, base_y, pz)
                                .with_scale(Vec3::new(0.95, 0.18, 0.95)),
                        ));
                    }
                }
            }
        })
        .id();

    // 5. Two Subtle Non-Spoiler Environmental Clue Props placed at exact `spec.clues[0..2]` coords
    for (ci, clue) in spec.clues.iter().enumerate() {
        let cx = m(clue.x_mm);
        let cz = m(clue.z_mm);
        let cy = clue_y_m[ci];
        let mut clue_cmd = commands.spawn((
            OverworldGroundSlab,
            SecretRealmClueVis {
                realm: spec.id,
                clue_idx: clue.clue_idx,
                tell: clue.tell,
            },
            Transform::from_xyz(cx, cy, cz),
            Visibility::Visible,
        ));
        if let Some(reg) = scope_region {
            clue_cmd.insert(RegionEntityScope(reg));
        }
        clue_cmd.with_children(|c| {
            match clue.tell {
                EnvironmentalTellKind::ColdDraftMist => {
                    c.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.cold_mist_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::new(1.6, 0.36, 1.4)),
                    ));
                }
                EnvironmentalTellKind::CarvedSteleFragment => {
                    c.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                        Transform::from_xyz(0.0, 0.58, 0.0)
                            .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.32, 0.12, -0.09))
                            .with_scale(Vec3::new(0.68, 1.24, 0.24)),
                    ));
                }
                EnvironmentalTellKind::MossySeamCrack => {
                    c.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                        Transform::from_xyz(0.0, 0.12, 0.0)
                            .with_rotation(Quat::from_rotation_y(0.45))
                            .with_scale(Vec3::new(1.35, 0.22, 0.52)),
                    ));
                }
                EnvironmentalTellKind::EchoingWaterDrip => {
                    c.spawn((
                        Mesh3d(ring_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(0.88, 1.0, 0.88)),
                    ));
                    c.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.canal_water_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::new(1.1, 0.08, 1.1)),
                    ));
                }
                EnvironmentalTellKind::WornPivotScuff => {
                    c.spawn((
                        Mesh3d(ring_m.clone()),
                        MeshMaterial3d(mats.stone_floor_mat.clone()),
                        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::new(1.05, 1.0, 1.05)),
                    ));
                }
                EnvironmentalTellKind::RustedSluiceRing => {
                    c.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(0.0, 0.28, 0.0).with_scale(Vec3::new(0.85, 0.56, 0.85)),
                    ));
                    c.spawn((
                        Mesh3d(ring_m.clone()),
                        MeshMaterial3d(mats.iron_grate_mat.clone()),
                        Transform::from_xyz(0.0, 0.58, 0.22)
                            .with_rotation(Quat::from_rotation_x(0.85))
                            .with_scale(Vec3::splat(0.36)),
                    ));
                }
            }
            // Subtle inspected-clue ground trace (strictly `Visibility::Hidden` until player inspects!)
            c.spawn((
                SecretRealmClueTraceVis {
                    realm: spec.id,
                    clue_idx: clue.clue_idx,
                },
                Mesh3d(ring_m.clone()),
                MeshMaterial3d(mats.rune_seal_mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, 0.07, 0.0).with_scale(Vec3::splat(0.82)),
                Visibility::Hidden,
            ));
        });
    }

    (root_ent, spec.clues.len(), puzzle_count)
}

/// Streams all concealed Wave-22 secret realm entrances & subtle clues belonging to an outer
/// macro-continent `region` under `RegionEntityScope(region)` (`<= 3/3` LRU eviction compliant).
pub fn spawn_secret_realm_entrances_for_region(
    region: WorldRegionId,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    asset_server: Option<&AssetServer>,
) -> Option<SecretRealmEntranceSummary> {
    let matching: Vec<&SecretRealmSpec> = SECRET_REALM_SPECS
        .iter()
        .filter(|s| s.region == region)
        .collect();
    if matching.is_empty() {
        return None;
    }
    let runes_tex = asset_server.map(load_secret_runes_mist_texture);
    let mats = SecretRealmMaterials::from_textures(tex, materials, runes_tex);
    let mut entrances_spawned = 0usize;
    let mut clues_spawned = 0usize;
    let mut puzzle_pieces_spawned = 0usize;
    for spec in matching {
        let surf_y = m(spec.surface_elev_mm);
        let (_, clues_n, puzzles_n) = spawn_secret_realm_entrance_assembly(
            spec,
            surf_y,
            [surf_y, surf_y],
            Some(region),
            commands,
            meshes,
            &mats,
            Some(tex),
        );
        entrances_spawned += 1;
        clues_spawned += clues_n;
        puzzle_pieces_spawned += puzzles_n;
    }
    Some(SecretRealmEntranceSummary {
        region,
        entrances_spawned,
        clues_spawned,
        puzzle_pieces_spawned,
    })
}

/// Deterministically builds the complete walkable 3D subterranean geometry for any Wave-22
/// `SecretRealmLayout` (`MultiLevelDungeon` `B1..B3` stairs, `ProceduralMaze` walls/shortcuts/alcoves,
/// `UndergroundCity` vaulted pillars/lantern plazas/canal bridges, `AncientRuins` toppled colonnades
/// & mossy sword-stele/armillary sanctums) — usable both live and in headless ECS unit tests!
#[allow(clippy::too_many_lines)]
pub fn spawn_secret_realm_layout_3d(
    layout: &SecretRealmLayout,
    shortcut_levers_mask: u8,
    looted_alcoves_mask: u8,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &SecretRealmMaterials,
    tex: Option<&ProceduralTextures>,
) -> SecretRealmLayoutSpawnSummary {
    let cube_m = meshes.add(Cuboid::from_length(1.0));
    let cyl_m = meshes.add(Cylinder::new(0.5, 1.0));
    let ring_m = meshes.add(build_ring_mesh(0.68, 1.0, 24));
    let pillar_m = meshes.add(build_carved_crypt_pillar_mesh(4.2, 0.42));
    let broken_pillar_m = meshes.add(build_carved_crypt_pillar_mesh(2.3, 0.40));
    let wall_mat = if layout.archetype == SecretRealmArchetype::AncientRuins {
        mats.mossy_ruin_mat.clone()
    } else {
        mats.ashlar_wall_mat.clone()
    };

    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_z = f32::INFINITY;
    let mut max_z = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    for r in &layout.rooms {
        min_x = min_x.min(m(r.min_x_mm));
        max_x = max_x.max(m(r.max_x_mm));
        min_z = min_z.min(m(r.min_z_mm));
        max_z = max_z.max(m(r.max_z_mm));
        min_y = min_y.min(m(r.y_mm));
    }
    if !min_x.is_finite() {
        min_x = m(layout.origin_x_mm) - 12.0;
        max_x = m(layout.origin_x_mm) + 12.0;
        min_z = m(layout.origin_z_mm) - 12.0;
        max_z = m(layout.origin_z_mm) + 12.0;
        min_y = -24.0;
    }

    let mut rooms_spawned = 0usize;
    let mut corridors_spawned = 0usize;
    let mut stair_treads_spawned = 0usize;
    let mut pillars_spawned = 0usize;
    let mut bridges_spawned = 0usize;
    let mut services_spawned = 0usize;
    let mut alcoves_spawned = 0usize;
    let mut levers_spawned = 0usize;
    let mut traps_spawned = 0usize;

    let root_entity = commands
        .spawn((
            SecretRealmActiveRoot {
                realm: layout.realm,
                archetype: layout.archetype,
                run_index: layout.run_index,
            },
            Transform::IDENTITY,
            Visibility::Visible,
        ))
        .with_children(|root| {
            // 0. Recessed Dark Basalt Bedrock Apron eliminating void clear-color leaks around cutaway rooms
            let apron_w = (max_x - min_x) + 64.0;
            let apron_d = (max_z - min_z) + 64.0;
            let apron_cx = (min_x + max_x) * 0.5;
            let apron_cz = (min_z + max_z) * 0.5;
            let apron_mesh = meshes.add(tiled_box_mesh(apron_w, 0.55, apron_d, 2.0));
            root.spawn((
                Mesh3d(apron_mesh),
                MeshMaterial3d(mats.bedrock_apron_mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(apron_cx, min_y - 0.85, apron_cz),
            ));

            // 1. Walkable Chambers (`layout.rooms`) with archetype-tailored masonry, cutaway walls & vaults
            let is_open_edge = |room_id: u8, side_dir: u8| -> bool {
                let Some(room) = layout.rooms.iter().find(|r| r.id == room_id) else {
                    return false;
                };
                let (rcx, _, rcz) = room.center_mm();
                for cor in &layout.corridors {
                    if cor.room_a != room_id && cor.room_b != room_id {
                        continue;
                    }
                    let ccx = (cor.min_x_mm + cor.max_x_mm) / 2;
                    let ccz = (cor.min_z_mm + cor.max_z_mm) / 2;
                    let dx = ccx - rcx;
                    let dz = ccz - rcz;
                    let matches_dir = match side_dir {
                        0 => dz < 0 && dz.abs() >= dx.abs(), // North (-Z)
                        1 => dx < 0 && dx.abs() > dz.abs(),  // West (-X)
                        _ => dx > 0 && dx.abs() > dz.abs(),  // East (+X)
                    };
                    if matches_dir {
                        return true;
                    }
                }
                false
            };

            for room in &layout.rooms {
                rooms_spawned += 1;
                let rcx = m((room.min_x_mm + room.max_x_mm) / 2);
                let rcz = m((room.min_z_mm + room.max_z_mm) / 2);
                let rw = m(room.max_x_mm - room.min_x_mm).max(2.4);
                let rd = m(room.max_z_mm - room.min_z_mm).max(2.4);
                let ry = m(room.y_mm);
                let floor_mat = if room.role == SecretRoomRole::BossSanctum {
                    mats.sanctum_floor_mat.clone()
                } else if layout.archetype == SecretRealmArchetype::AncientRuins {
                    mats.mossy_ruin_mat.clone()
                } else {
                    mats.stone_floor_mat.clone()
                };
                let slab_m = meshes.add(tiled_box_mesh(rw + 0.5, 0.70, rd + 0.5, 2.0));
                root.spawn((
                    SecretRealmRoomVis {
                        realm: layout.realm,
                        room_id: room.id,
                        role: room.role,
                        floor_level: room.floor_level,
                    },
                    Mesh3d(slab_m),
                    MeshMaterial3d(floor_mat),
                    Transform::from_xyz(rcx, ry - 0.35, rcz),
                ));

                // Cutaway North & Side Walls (skipping sides opened by connected corridors; South left open for isometric readability)
                let wall_h = match layout.archetype {
                    SecretRealmArchetype::AncientRuins => 2.85,
                    SecretRealmArchetype::UndergroundCity => 4.85,
                    _ => 4.10,
                };
                if !is_open_edge(room.id, 0) {
                    let north_w = meshes.add(tiled_box_mesh(rw + 0.8, wall_h, 0.65, 2.0));
                    root.spawn((
                        Mesh3d(north_w),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(rcx, ry + wall_h * 0.5, m(room.min_z_mm) - 0.32),
                    ));
                }
                if !is_open_edge(room.id, 1) {
                    let west_w = meshes.add(tiled_box_mesh(0.65, wall_h, rd + 0.5, 2.0));
                    root.spawn((
                        Mesh3d(west_w),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(m(room.min_x_mm) - 0.32, ry + wall_h * 0.5, rcz),
                    ));
                }
                if !is_open_edge(room.id, 2) {
                    let east_w = meshes.add(tiled_box_mesh(0.65, wall_h, rd + 0.5, 2.0));
                    root.spawn((
                        Mesh3d(east_w),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(m(room.max_x_mm) + 0.32, ry + wall_h * 0.5, rcz),
                    ));
                }

                // Overhead vaulted stone arch ribs for Dungeons, Underground Cities, and Sanctums
                if matches!(
                    layout.archetype,
                    SecretRealmArchetype::MultiLevelDungeon | SecretRealmArchetype::UndergroundCity
                ) || room.role == SecretRoomRole::BossSanctum
                {
                    let rib = meshes.add(build_vaulted_arch_rib_mesh(
                        (rw + 0.6).min(15.0),
                        wall_h - 0.45,
                        1.45,
                        0.38,
                        0.52,
                        10,
                    ));
                    root.spawn((
                        Mesh3d(rib),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(rcx, ry, rcz),
                    ));
                }

                // Subterranean canal water basin beneath Underground City canal rooms
                if room.role == SecretRoomRole::SubterraneanCanal {
                    let water_m = meshes.add(tiled_box_mesh(rw + 4.5, 0.14, rd + 2.5, 2.2));
                    root.spawn((
                        Mesh3d(water_m),
                        MeshMaterial3d(mats.canal_water_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(rcx, ry - 0.62, rcz),
                    ));
                }

                // Entry return archway & Boss Sanctum carved reliquary dais + bronze inlays
                if room.role == SecretRoomRole::EntryVestibule {
                    if let Some(t) = tex {
                        root.spawn((
                            WorldAssetRoot(t.glb_tomb_portal_arch.clone()),
                            Transform::from_xyz(rcx, ry, m(room.max_z_mm) - 0.85)
                                .with_scale(Vec3::splat(0.92)),
                        ));
                    } else {
                        let portal_arch =
                            meshes.add(build_vaulted_arch_rib_mesh(3.0, 0.2, 2.2, 0.36, 0.62, 10));
                        root.spawn((
                            Mesh3d(portal_arch),
                            MeshMaterial3d(mats.bronze_mat.clone()),
                            Transform::from_xyz(rcx, ry, m(room.max_z_mm) - 0.85),
                        ));
                    }
                } else if room.role == SecretRoomRole::BossSanctum {
                    root.spawn((
                        Mesh3d(ring_m.clone()),
                        MeshMaterial3d(mats.rune_seal_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(rcx, ry + 0.05, rcz)
                            .with_scale(Vec3::new(3.4, 1.0, 3.4)),
                    ));
                    for &(sx, sz) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        let bx = rcx + sx * (rw * 0.34).min(4.2);
                        let bz = rcz + sz * (rd * 0.34).min(4.2);
                        root.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.bronze_mat.clone()),
                            Transform::from_xyz(bx, ry + 0.48, bz)
                                .with_scale(Vec3::new(0.68, 0.96, 0.68)),
                        ));
                        root.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.fire_lit_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(bx, ry + 1.18, bz).with_scale(Vec3::splat(0.44)),
                        ));
                    }
                } else if matches!(
                    room.role,
                    SecretRoomRole::VaultedPlaza | SecretRoomRole::GhostMarketArcade
                ) {
                    // Warm hanging Song paper lanterns in Underground City plazas & market arcades
                    for sx in [-1.0f32, 1.0f32] {
                        let lx = rcx + sx * (rw * 0.32).min(4.0);
                        root.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.lantern_glow_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(lx, ry + 3.25, rcz)
                                .with_scale(Vec3::new(0.36, 0.56, 0.36)),
                        ));
                    }
                }

                // Balanced shadowless room bounce light (warm amber for interiors, moonlit jade for ruins)
                let (l_col, l_int) = match (layout.archetype, room.role) {
                    (_, SecretRoomRole::BossSanctum) => (Color::srgb(0.98, 0.72, 0.34), 110_000.0),
                    (SecretRealmArchetype::AncientRuins, _) => {
                        (Color::srgb(0.56, 0.80, 0.86), 54_000.0)
                    }
                    (SecretRealmArchetype::UndergroundCity, _) => {
                        (Color::srgb(1.0, 0.74, 0.36), 86_000.0)
                    }
                    _ => (Color::srgb(0.88, 0.66, 0.38), 64_000.0),
                };
                root.spawn((
                    PointLight {
                        color: l_col,
                        intensity: l_int,
                        range: 17.5,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(rcx, ry + 3.55, rcz),
                ));
            }

            // 2. Connected Orthogonal Polyline Corridors + Multi-Level Stepped Staircases + Shortcut Gates
            for cor in &layout.corridors {
                corridors_spawned += 1;
                let ccx = m((cor.min_x_mm + cor.max_x_mm) / 2);
                let ccz = m((cor.min_z_mm + cor.max_z_mm) / 2);
                let cw = m(cor.max_x_mm - cor.min_x_mm).max(1.2);
                let cd = m(cor.max_z_mm - cor.min_z_mm).max(1.2);
                let cy = m(cor.y_mm);

                if cor.is_stair_transition {
                    let ya = layout
                        .rooms
                        .iter()
                        .find(|r| r.id == cor.room_a)
                        .map_or(cy, |r| m(r.y_mm));
                    let yb = layout
                        .rooms
                        .iter()
                        .find(|r| r.id == cor.room_b)
                        .map_or(cy, |r| m(r.y_mm));
                    let steps = 8usize;
                    let along_x = cw >= cd;
                    let (ax, az) = layout
                        .rooms
                        .iter()
                        .find(|r| r.id == cor.room_a)
                        .map_or((ccx, ccz), |r| (m(r.center_mm().0), m(r.center_mm().2)));
                    let (bx, bz) = layout
                        .rooms
                        .iter()
                        .find(|r| r.id == cor.room_b)
                        .map_or((ccx, ccz), |r| (m(r.center_mm().0), m(r.center_mm().2)));
                    let dir_sign = if along_x {
                        if bx >= ax { 1.0f32 } else { -1.0f32 }
                    } else if bz >= az {
                        1.0f32
                    } else {
                        -1.0f32
                    };
                    for s in 0..steps {
                        stair_treads_spawned += 1;
                        let t0 = (s as f32 + 0.5) / steps as f32;
                        let sy = ya + (yb - ya) * t0;
                        let (tx, tz, sw, sd) = if along_x {
                            let step_w = (cw / steps as f32).max(0.45);
                            let x = ccx + dir_sign * ((t0 - 0.5) * cw);
                            (x, ccz, step_w + 0.12, cd)
                        } else {
                            let step_d = (cd / steps as f32).max(0.45);
                            let z = ccz + dir_sign * ((t0 - 0.5) * cd);
                            (ccx, z, cw, step_d + 0.12)
                        };
                        let tread_m = meshes.add(tiled_box_mesh(sw, 0.55, sd, 1.6));
                        root.spawn((
                            SecretRealmCorridorVis {
                                realm: layout.realm,
                                corridor_id: cor.id,
                                is_stair: true,
                                shortcut_lever: cor.requires_shortcut_lever,
                            },
                            Mesh3d(tread_m),
                            MeshMaterial3d(mats.stone_floor_mat.clone()),
                            Transform::from_xyz(tx, sy - 0.275, tz),
                        ));
                    }
                } else {
                    let cor_m = meshes.add(tiled_box_mesh(cw, 0.62, cd, 1.8));
                    root.spawn((
                        SecretRealmCorridorVis {
                            realm: layout.realm,
                            corridor_id: cor.id,
                            is_stair: false,
                            shortcut_lever: cor.requires_shortcut_lever,
                        },
                        Mesh3d(cor_m),
                        MeshMaterial3d(mats.stone_floor_mat.clone()),
                        Transform::from_xyz(ccx, cy - 0.31, ccz),
                    ));
                }

                // Retractable Shortcut Iron Gate across lever-locked shortcut passages
                if let Some(lever_id) = cor.requires_shortcut_lever {
                    let unlocked = (shortcut_levers_mask & (1u8 << lever_id.min(7))) != 0;
                    let base_y = cy + 1.55;
                    let (gw, gd) = if cw >= cd { (0.36, cd) } else { (cw, 0.36) };
                    let gate_m = meshes.add(tiled_box_mesh(gw, 3.1, gd, 1.4));
                    root.spawn((
                        SecretRealmShortcutGateVis {
                            realm: layout.realm,
                            lever_id,
                            base_y,
                        },
                        Mesh3d(gate_m),
                        MeshMaterial3d(mats.iron_grate_mat.clone()),
                        Transform::from_xyz(ccx, if unlocked { base_y - 3.4 } else { base_y }, ccz),
                        if unlocked {
                            Visibility::Hidden
                        } else {
                            Visibility::Inherited
                        },
                    ));
                }
            }

            // 3. Carved Upright & Toppled Ruin Pillars (`layout.pillars`)
            for pil in &layout.pillars {
                pillars_spawned += 1;
                let px = m(pil.x_mm);
                let py = m(pil.y_mm);
                let pz = m(pil.z_mm);
                let r_scale = (m(pil.radius_mm) / 0.42).clamp(0.65, 1.8);
                if pil.toppled {
                    root.spawn((
                        Mesh3d(broken_pillar_m.clone()),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(px, py + 0.42, pz)
                            .with_rotation(Quat::from_euler(
                                EulerRot::YXZ,
                                (px + pz) * 0.25,
                                0.0,
                                1.38,
                            ))
                            .with_scale(Vec3::new(r_scale, 1.0, r_scale)),
                    ));
                } else {
                    root.spawn((
                        Mesh3d(pillar_m.clone()),
                        MeshMaterial3d(wall_mat.clone()),
                        Transform::from_xyz(px, py, pz)
                            .with_scale(Vec3::new(r_scale, 1.0, r_scale)),
                    ));
                }
            }

            // 4. Subterranean Canal Stone Bridges (`layout.canal_bridges`)
            for br in &layout.canal_bridges {
                bridges_spawned += 1;
                let bx = m((br.min_x_mm + br.max_x_mm) / 2);
                let bz = m((br.min_z_mm + br.max_z_mm) / 2);
                let bw = m(br.max_x_mm - br.min_x_mm).max(2.0);
                let bd = m(br.max_z_mm - br.min_z_mm).max(2.0);
                let by = m(br.deck_y_mm);
                let deck_m = meshes.add(tiled_box_mesh(bw, 0.36, bd, 1.8));
                root.spawn((
                    SecretRealmBridgeVis {
                        realm: layout.realm,
                    },
                    Mesh3d(deck_m),
                    MeshMaterial3d(mats.stone_floor_mat.clone()),
                    Transform::from_xyz(bx, by - 0.10, bz),
                ));
                for side in [-1.0f32, 1.0f32] {
                    root.spawn((
                        Mesh3d(cube_m.clone()),
                        MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                        Transform::from_xyz(bx, by + 0.48, bz + side * (bd * 0.48))
                            .with_scale(Vec3::new(bw, 0.72, 0.24)),
                    ));
                }
            }

            // 5. Subterranean Traps (`layout.traps`)
            for tr in &layout.traps {
                traps_spawned += 1;
                let rad = m(tr.radius_mm).clamp(0.7, 2.6);
                root.spawn((
                    SecretRealmTrapVis {
                        realm: layout.realm,
                        trap_id: tr.id,
                        period_ticks: tr.period_ticks,
                        phase_ticks: tr.phase_ticks,
                    },
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(mats.hazard_mat.clone()),
                    Transform::from_xyz(m(tr.x_mm), m(tr.y_mm) + 0.06, m(tr.z_mm))
                        .with_scale(Vec3::new(rad * 1.5, 0.12, rad * 1.5)),
                ));
            }

            // 6. Shortcut Levers (`layout.shortcut_levers`)
            for lv in &layout.shortcut_levers {
                levers_spawned += 1;
                let pulled = (shortcut_levers_mask & (1u8 << lv.id.min(7))) != 0;
                let lx = m(lv.x_mm);
                let ly = m(lv.y_mm);
                let lz = m(lv.z_mm);
                root.spawn((
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                    Transform::from_xyz(lx, ly + 0.42, lz).with_scale(Vec3::new(0.64, 0.84, 0.64)),
                ));
                root.spawn((
                    SecretRealmLeverVis {
                        realm: layout.realm,
                        lever_id: lv.id,
                    },
                    Mesh3d(cyl_m.clone()),
                    MeshMaterial3d(if pulled {
                        mats.jade_lit_mat.clone()
                    } else {
                        mats.bronze_mat.clone()
                    }),
                    Transform::from_xyz(lx, ly + 1.05, lz)
                        .with_rotation(Quat::from_rotation_z(if pulled { -0.58 } else { 0.48 }))
                        .with_scale(Vec3::new(0.12, 0.92, 0.12)),
                ));
            }

            // 7. Hidden Treasure Alcoves (`layout.alcoves`)
            for alc in &layout.alcoves {
                alcoves_spawned += 1;
                let looted = (looted_alcoves_mask & (1u8 << alc.id.min(7))) != 0;
                let ax = m(alc.x_mm);
                let ay = m(alc.y_mm);
                let az = m(alc.z_mm);
                root.spawn((
                    SecretRealmAlcoveVis {
                        realm: layout.realm,
                        alcove_id: alc.id,
                    },
                    Mesh3d(cube_m.clone()),
                    MeshMaterial3d(if alc.is_epic_reliquary {
                        mats.bronze_mat.clone()
                    } else {
                        mats.wood_mat.clone()
                    }),
                    Transform::from_xyz(ax, ay + 0.42, az).with_scale(Vec3::new(
                        1.15,
                        if looted { 0.34 } else { 0.78 },
                        0.76,
                    )),
                ));
                if alc.is_epic_reliquary && !looted {
                    root.spawn((
                        Mesh3d(ring_m.clone()),
                        MeshMaterial3d(mats.rune_seal_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(ax, ay + 0.06, az).with_scale(Vec3::splat(1.15)),
                    ));
                }
            }

            // 8. Underground City Services & Ancient Ruin Sanctum Monuments (`layout.city_services`)
            for svc in &layout.city_services {
                services_spawned += 1;
                let sx = m(svc.x_mm);
                let sy = m(svc.y_mm);
                let sz = m(svc.z_mm);
                root.spawn((
                    SecretRealmServiceVis {
                        realm: layout.realm,
                        kind: svc.kind,
                    },
                    Transform::from_xyz(sx, sy, sz),
                    Visibility::Inherited,
                ))
                .with_children(|sp| match svc.kind {
                    SecretCityServiceKind::GhostMerchant => {
                        sp.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.wood_mat.clone()),
                            Transform::from_xyz(0.0, 0.48, 0.0)
                                .with_scale(Vec3::new(2.2, 0.96, 0.95)),
                        ));
                        sp.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.lantern_glow_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.85, 1.55, 0.0)
                                .with_scale(Vec3::new(0.28, 0.46, 0.28)),
                        ));
                    }
                    SecretCityServiceKind::AncientShrine => {
                        sp.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                            Transform::from_xyz(0.0, 0.95, 0.0)
                                .with_scale(Vec3::new(1.1, 1.9, 1.1)),
                        ));
                        sp.spawn((
                            Mesh3d(ring_m.clone()),
                            MeshMaterial3d(mats.jade_lit_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 2.02, 0.0).with_scale(Vec3::splat(0.75)),
                        ));
                    }
                    SecretCityServiceKind::SwordSteleAltar => {
                        // Tall mossy Tang sword stele (`剑碑`) flanked by ancient bronze swords
                        sp.spawn((
                            Mesh3d(cube_m.clone()),
                            MeshMaterial3d(mats.mossy_ruin_mat.clone()),
                            Transform::from_xyz(0.0, 1.65, 0.0)
                                .with_scale(Vec3::new(1.15, 3.30, 0.36)),
                        ));
                        for side in [-1.0f32, 1.0f32] {
                            sp.spawn((
                                Mesh3d(cube_m.clone()),
                                MeshMaterial3d(mats.bronze_mat.clone()),
                                Transform::from_xyz(side * 0.95, 0.85, 0.45)
                                    .with_rotation(Quat::from_rotation_z(side * 0.14))
                                    .with_scale(Vec3::new(0.08, 1.65, 0.16)),
                            ));
                        }
                    }
                    SecretCityServiceKind::ObservatoryArmillary => {
                        // Stepped octagonal plinth + tilted bronze Song armillary sphere (`浑天仪`)
                        sp.spawn((
                            Mesh3d(cyl_m.clone()),
                            MeshMaterial3d(mats.ashlar_wall_mat.clone()),
                            Transform::from_xyz(0.0, 0.42, 0.0)
                                .with_scale(Vec3::new(1.9, 0.84, 1.9)),
                        ));
                        sp.spawn((
                            Mesh3d(ring_m.clone()),
                            MeshMaterial3d(mats.bronze_mat.clone()),
                            Transform::from_xyz(0.0, 1.65, 0.0)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.72, 0.35, 0.48))
                                .with_scale(Vec3::splat(1.22)),
                        ));
                        sp.spawn((
                            Mesh3d(ring_m.clone()),
                            MeshMaterial3d(mats.jade_lit_mat.clone()),
                            NotShadowCaster,
                            Transform::from_xyz(0.0, 1.65, 0.0)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, -0.58, 0.85, 0.22))
                                .with_scale(Vec3::splat(0.92)),
                        ));
                    }
                });
            }

            // 9. Grounded Subterranean Props (`layout.props`)
            for prop in &layout.props {
                let px = m(prop.x_mm);
                let py = m(prop.y_mm);
                let pz = m(prop.z_mm);
                if let Some(t) = tex {
                    let glb = match prop.kind {
                        PropKind::IncenseCenser => t.glb_incense_censer.clone(),
                        _ => t.glb_bronze_ding.clone(),
                    };
                    root.spawn((
                        WorldAssetRoot(glb),
                        Transform::from_xyz(px, py, pz)
                            .with_rotation(sim_yaw_quat(prop.yaw_u16))
                            .with_scale(Vec3::splat(1.0)),
                    ));
                } else {
                    root.spawn((
                        Mesh3d(cyl_m.clone()),
                        MeshMaterial3d(mats.wood_mat.clone()),
                        Transform::from_xyz(px, py + 0.45, pz)
                            .with_scale(Vec3::new(0.68, 0.90, 0.68)),
                    ));
                }
            }
        })
        .id();

    SecretRealmLayoutSpawnSummary {
        realm: layout.realm,
        archetype: layout.archetype,
        root_entity,
        rooms_spawned,
        corridors_spawned,
        stair_treads_spawned,
        pillars_spawned,
        bridges_spawned,
        services_spawned,
        alcoves_spawned,
        levers_spawned,
        traps_spawned,
    }
}

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct SecretDungeonRenderParams<'w, 's> {
    door_q: Query<
        'w,
        's,
        (&'static SecretRealmSealedDoorVis, &'static mut Transform),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
            Without<SecretRealmPuzzleStepVis>,
            Without<SecretRealmRuneSealVis>,
            Without<SecretRealmClueTraceVis>,
            Without<SecretRealmShortcutGateVis>,
            Without<SecretRealmLeverVis>,
            Without<SecretRealmAlcoveVis>,
            Without<SecretRealmTrapVis>,
        ),
    >,
    puzzle_step_q: Query<
        'w,
        's,
        (
            &'static SecretRealmPuzzleStepVis,
            &'static mut Transform,
            &'static mut Visibility,
            &'static mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            (
                Without<TombGateVis>,
                Without<TombPuzzleVis>,
                Without<TombChestVis>,
                Without<TombPropVis>,
                Without<TombGuardVis>,
                Without<TombBossVis>,
                Without<TombMirrorVis>,
                Without<TombLightBeamVis>,
                Without<TombJadeSealHaloVis>,
            ),
            (
                Without<SecretRealmSealedDoorVis>,
                Without<SecretRealmRuneSealVis>,
                Without<SecretRealmClueTraceVis>,
                Without<SecretRealmShortcutGateVis>,
                Without<SecretRealmLeverVis>,
                Without<SecretRealmAlcoveVis>,
                Without<SecretRealmTrapVis>,
            ),
        ),
    >,
    rune_seal_q: Query<
        'w,
        's,
        (
            &'static SecretRealmRuneSealVis,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombPropVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
            Without<SecretRealmSealedDoorVis>,
            Without<SecretRealmPuzzleStepVis>,
            Without<SecretRealmClueTraceVis>,
            Without<SecretRealmShortcutGateVis>,
            Without<SecretRealmLeverVis>,
            Without<SecretRealmAlcoveVis>,
            Without<SecretRealmTrapVis>,
        ),
    >,
    clue_trace_q: Query<
        'w,
        's,
        (&'static SecretRealmClueTraceVis, &'static mut Visibility),
        (
            Without<TombGateVis>,
            Without<TombPropVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
            Without<SecretRealmPuzzleStepVis>,
            Without<SecretRealmRuneSealVis>,
            Without<SecretRealmShortcutGateVis>,
        ),
    >,
    shortcut_gate_q: Query<
        'w,
        's,
        (
            &'static SecretRealmShortcutGateVis,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombPropVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
            Without<SecretRealmSealedDoorVis>,
            Without<SecretRealmPuzzleStepVis>,
            Without<SecretRealmRuneSealVis>,
            Without<SecretRealmClueTraceVis>,
            Without<SecretRealmLeverVis>,
            Without<SecretRealmAlcoveVis>,
            Without<SecretRealmTrapVis>,
        ),
    >,
    lever_q: Query<
        'w,
        's,
        (
            &'static SecretRealmLeverVis,
            &'static mut Transform,
            &'static mut MeshMaterial3d<StandardMaterial>,
        ),
        (
            Without<TombGateVis>,
            Without<TombPuzzleVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
            Without<SecretRealmSealedDoorVis>,
            Without<SecretRealmPuzzleStepVis>,
            Without<SecretRealmRuneSealVis>,
            Without<SecretRealmShortcutGateVis>,
            Without<SecretRealmAlcoveVis>,
            Without<SecretRealmTrapVis>,
        ),
    >,
    alcove_q: Query<
        'w,
        's,
        (&'static SecretRealmAlcoveVis, &'static mut Transform),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
            Without<SecretRealmSealedDoorVis>,
            Without<SecretRealmPuzzleStepVis>,
            Without<SecretRealmRuneSealVis>,
            Without<SecretRealmShortcutGateVis>,
            Without<SecretRealmLeverVis>,
            Without<SecretRealmTrapVis>,
        ),
    >,
    trap_q: Query<
        'w,
        's,
        (&'static SecretRealmTrapVis, &'static mut Transform),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
            Without<SecretRealmSealedDoorVis>,
            Without<SecretRealmPuzzleStepVis>,
            Without<SecretRealmRuneSealVis>,
            Without<SecretRealmShortcutGateVis>,
            Without<SecretRealmLeverVis>,
            Without<SecretRealmAlcoveVis>,
        ),
    >,
}

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct TombM88OpticalParams<'w, 's> {
    shaft_mats: ResMut<'w, Assets<SongVolumetricShaftMaterial>>,
    mirror_q: Query<
        'w,
        's,
        (&'static TombMirrorVis, &'static mut Transform),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombLightBeamVis>,
            Without<TombJadeSealHaloVis>,
        ),
    >,
    beam_q: Query<
        'w,
        's,
        (
            &'static TombLightBeamVis,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombPropVis>,
            Without<TombMirrorVis>,
            Without<TombJadeSealHaloVis>,
        ),
    >,
    seal_halo_q: Query<
        'w,
        's,
        (
            &'static TombJadeSealHaloVis,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        (
            Without<TombGateVis>,
            Without<TombChestVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
            Without<TombPropVis>,
            Without<TombMirrorVis>,
            Without<TombLightBeamVis>,
        ),
    >,
}

#[derive(Resource)]
pub struct TombRenderState {
    pub spawned_revision: u32,
    pub root: Option<Entity>,
    pub cube_m: Handle<Mesh>,
    pub cyl_m: Handle<Mesh>,
    pub sphere_m: Handle<Mesh>,
    pub ring_m: Handle<Mesh>,
    pub beam_cyl_m: Handle<Mesh>,
    pub floor_mat: Handle<SongWeatheredFacadeMaterial>,
    pub boss_floor_mat: Handle<SongWeatheredFacadeMaterial>,
    pub cavern_bedrock_mat: Handle<SongWeatheredFacadeMaterial>,
    pub cavern_water_mat: Handle<StandardMaterial>,
    pub wall_mat: Handle<SongWeatheredFacadeMaterial>,
    pub secret_wall_mat: Handle<StandardMaterial>,
    pub gate_iron_mat: Handle<StandardMaterial>,
    pub gold_mat: Handle<StandardMaterial>,
    pub jade_off_mat: Handle<StandardMaterial>,
    pub jade_on_mat: Handle<StandardMaterial>,
    pub beam_core_mat: Handle<StandardMaterial>,
    pub fire_on_mat: Handle<StandardMaterial>,
    pub chest_epic_mat: Handle<StandardMaterial>,
    pub chest_rare_mat: Handle<StandardMaterial>,
    pub guard_mat: Handle<StandardMaterial>,
    pub boss_armor_mat: Handle<StandardMaterial>,
    pub boss_cloak_mat: Handle<StandardMaterial>,
    pub boss_frost_mat: Handle<StandardMaterial>,
    pub loot_spawned: FxHashMap<u32, Entity>,
    /// Wave-22 (`W22-6`): Reusable textured PBR + linear VFX materials for concealed secret entrances & realms.
    pub secret_mats: SecretRealmMaterials,
    pub secret_runes_mist_loaded: bool,
    pub active_secret_key: Option<(SecretRealmId, u32)>,
    pub active_secret_root: Option<Entity>,
}

/// Spawns the 6 Overworld Secret Tomb Entrance Archways (`tomb_portal_arch.glb`) & initializes
/// reusable 2K-weathered PBR material/mesh handles for zero-hitch dynamic PCG subterranean rebuilds.
#[allow(clippy::too_many_arguments)]
pub fn spawn_overworld_tomb_entrances(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    facade_materials: &mut Assets<SongWeatheredFacadeMaterial>,
    tex: &ProceduralTextures,
    scene: &jianghu_world::SettlementScene,
) {
    let cube_m = meshes.add(Cuboid::from_length(1.0));
    let cyl_m = meshes.add(Cylinder::new(0.5, 1.0));
    let sphere_m = meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());
    let ring_m = meshes.add(build_ring_mesh(0.68, 1.0, 28));
    let beam_cyl_m = meshes.add(Cylinder::new(0.38, 1.0));

    // Place all 5 world-wide Secret Underground Tomb-City Overworld Archways!
    for site in TombSiteId::ALL {
        let meta = site.meta();
        let gx = m(meta.entrance_x_mm);
        let gz = m(meta.entrance_z_mm);
        let gy = m(scene
            .terrain_height_at(meta.entrance_x_mm, meta.entrance_z_mm, 20_000)
            .0);
        let accent = Color::srgb(meta.accent_rgb[0], meta.accent_rgb[1], meta.accent_rgb[2]);
        commands
            .spawn((Transform::from_xyz(gx, gy, gz), Visibility::Visible))
            .with_children(|p| {
                p.spawn((
                    WorldAssetRoot(tex.glb_tomb_portal_arch.clone()),
                    Transform::from_scale(Vec3::splat(1.12)),
                ));
                p.spawn((
                    PointLight {
                        color: accent,
                        intensity: 14_000.0,
                        range: 10.5,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 2.2, 0.85),
                ));
            });
    }

    // M88 Zero-Bloat 2K Weathered Basalt/Obsidian PBR + 0.85m Plinth Contact AO + Live AFTERLIGHT 6-Lobe GI!
    // Calibrated deep obsidian-basalt albedos preserve rich shadow troughs (fixing `WASHED_OUT_RANGE`).
    let floor_mat = tex.cinema_flagstone.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.38, 0.42, 0.46),
        0.70,
        0.06,
        0.94,
        0.72,
        0.35,
        1.15,
        0.26,
        0.85,
        0.24,
    );
    let boss_floor_mat = tex.cinema_flagstone.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.34, 0.39, 0.45),
        0.62,
        0.08,
        0.96,
        0.58,
        0.42,
        1.05,
        0.24,
        0.85,
        0.20,
    );
    let cavern_bedrock_mat = tex.cinema_cliff_granite.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.30, 0.34, 0.40),
        0.86,
        0.02,
        1.05,
        0.84,
        0.65,
        0.85,
        0.22,
        1.20,
        0.38,
    );
    let cavern_water_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.16, 0.22),
        normal_map_texture: Some(tex.water_normal.clone()),
        emissive: LinearRgba::new(0.015, 0.085, 0.115, 1.0),
        perceptual_roughness: 0.10,
        metallic: 0.22,
        reflectance: 0.90,
        ..default()
    });
    let wall_mat = tex.cinema_ashlar_wall.to_weathered_facade_material(
        facade_materials,
        Color::srgb(0.34, 0.37, 0.42),
        0.82,
        0.05,
        1.04,
        0.76,
        0.88,
        1.15,
        0.26,
        0.95,
        0.28,
    );
    let secret_wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.64, 0.62),
        base_color_texture: Some(tex.cinema_ashlar_wall.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_ashlar_wall.normal.clone()),
        metallic_roughness_texture: Some(tex.cinema_ashlar_wall.arm.clone()),
        emissive: LinearRgba::new(0.004, 0.022, 0.020, 1.0),
        perceptual_roughness: 0.84,
        ..default()
    });
    let gate_iron_mat =
        tex.bare_steel
            .to_material(materials, Color::srgb(0.32, 0.36, 0.40), 0.46, 0.78);
    let gold_mat = tex
        .brass
        .to_material(materials, Color::srgb(0.88, 0.70, 0.28), 0.30, 0.86);
    let jade_off_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.56, 0.52),
        base_color_texture: Some(tex.cinema_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_flagstone.normal.clone()),
        metallic_roughness_texture: Some(tex.cinema_flagstone.arm.clone()),
        emissive: LinearRgba::new(0.02, 0.11, 0.09, 1.0),
        perceptual_roughness: 0.52,
        ..default()
    });
    let jade_on_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.96, 0.86),
        base_color_texture: Some(tex.cinema_flagstone.diffuse.clone()),
        normal_map_texture: Some(tex.cinema_flagstone.normal.clone()),
        emissive: LinearRgba::new(0.32, 1.95, 1.65, 1.0),
        perceptual_roughness: 0.28,
        ..default()
    });
    let beam_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.56, 0.98, 0.94, 0.86),
        emissive: LinearRgba::new(0.85, 2.35, 2.15, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let fire_on_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.74, 0.34, 0.94),
        base_color_texture: Some(tex.vfx_flame_plume.clone()),
        emissive: LinearRgba::new(3.2, 1.45, 0.30, 1.0),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    let chest_epic_mat =
        tex.brass
            .to_material(materials, Color::srgb(0.86, 0.62, 0.20), 0.32, 0.76);
    let chest_rare_mat =
        tex.oak_timber
            .to_material(materials, Color::srgb(0.46, 0.30, 0.18), 0.58, 0.12);
    let guard_mat =
        tex.char_shanwen_armor
            .to_material(materials, Color::srgb(0.44, 0.42, 0.38), 0.56, 0.45);
    let boss_armor_mat =
        tex.char_shanwen_armor
            .to_material(materials, Color::srgb(0.22, 0.26, 0.30), 0.38, 0.78);
    let boss_cloak_mat =
        tex.char_song_brocade
            .to_material(materials, Color::srgb(0.62, 0.14, 0.12), 0.68, 0.04);
    let boss_frost_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.86, 0.98),
        base_color_texture: Some(tex.celadon_glaze.diffuse.clone()),
        normal_map_texture: Some(tex.celadon_glaze.normal.clone()),
        metallic_roughness_texture: Some(tex.celadon_glaze.arm.clone()),
        emissive: LinearRgba::new(0.25, 1.25, 1.85, 1.0),
        perceptual_roughness: 0.22,
        metallic: 0.24,
        ..default()
    });

    // Wave-22 (`W22-6`): Spawn all 5 Core Hub concealed secret realm entrances & subtle environmental clues!
    // (The 7 Outer Continent secret realms stream on demand under `RegionEntityScope` in `macro_streaming.rs`.)
    let secret_mats = SecretRealmMaterials::from_textures(tex, materials, None);
    for spec in &SECRET_REALM_SPECS {
        if spec.region.is_continent_macro() {
            continue;
        }
        let ent_y = m(scene
            .terrain_height_at(spec.entrance_x_mm, spec.entrance_z_mm, 20_000)
            .0);
        let c0_y = m(scene
            .terrain_height_at(spec.clues[0].x_mm, spec.clues[0].z_mm, 20_000)
            .0);
        let c1_y = m(scene
            .terrain_height_at(spec.clues[1].x_mm, spec.clues[1].z_mm, 20_000)
            .0);
        spawn_secret_realm_entrance_assembly(
            spec,
            ent_y,
            [c0_y, c1_y],
            None,
            commands,
            meshes,
            &secret_mats,
            Some(tex),
        );
    }

    commands.insert_resource(TombRenderState {
        spawned_revision: 0,
        root: None,
        cube_m,
        cyl_m,
        sphere_m,
        ring_m,
        beam_cyl_m,
        floor_mat,
        boss_floor_mat,
        cavern_bedrock_mat,
        cavern_water_mat,
        wall_mat,
        secret_wall_mat,
        gate_iron_mat,
        gold_mat,
        jade_off_mat,
        jade_on_mat,
        beam_core_mat,
        fire_on_mat,
        chest_epic_mat,
        chest_rare_mat,
        guard_mat,
        boss_armor_mat,
        boss_cloak_mat,
        boss_frost_mat,
        loot_spawned: FxHashMap::default(),
        secret_mats,
        secret_runes_mist_loaded: false,
        active_secret_key: None,
        active_secret_root: None,
    });
}

/// Reactively builds/rebuilds the subterranean PCG Tomb-City AND Wave-22 Secret Realms whenever
/// entering or resetting, and animates concealed entrances, puzzle steps, gates, guards, boss & loot!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_tomb_dungeon_scene(
    mut commands: Commands,
    sim_res: Res<crate::SimRes>,
    tex: Res<ProceduralTextures>,
    asset_server: Option<Res<AssetServer>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: ResMut<TombRenderState>,
    mut optical: TombM88OpticalParams,
    mut secret: SecretDungeonRenderParams,
    mut gate_q: Query<(&TombGateVis, &mut Transform, &mut Visibility)>,
    mut puzzle_q: Query<
        (&TombPuzzleVis, &mut MeshMaterial3d<StandardMaterial>),
        Without<TombGateVis>,
    >,
    mut chest_q: Query<
        (&TombChestVis, &mut Transform),
        (
            Without<TombGateVis>,
            Without<TombGuardVis>,
            Without<TombBossVis>,
        ),
    >,
    mut prop_q: Query<(&TombPropVis, &mut Visibility), Without<TombGateVis>>,
    mut guard_q: Query<
        (&TombGuardVis, &mut Transform, &mut Visibility),
        (
            Without<TombGateVis>,
            Without<TombPropVis>,
            Without<TombBossVis>,
        ),
    >,
    mut boss_q: Query<
        (&TombBossVis, &mut Transform, &mut Visibility),
        (
            Without<TombGateVis>,
            Without<TombPropVis>,
            Without<TombGuardVis>,
        ),
    >,
) {
    let sim = &sim_res.0;
    let tomb = &sim.active_tomb;
    let floor_y = m(TOMB_FLOOR_Y_MM);
    let t = sim.tick as f32 / 60.0;

    // 0. Bind Wave-22 Houdini linear (`is_srgb = false`) runes & cold-draft mist texture once live
    if !state.secret_runes_mist_loaded
        && let Some(asrv) = asset_server.as_deref()
    {
        let linear_tex = load_secret_runes_mist_texture(asrv);
        for handle in [
            &state.secret_mats.rune_seal_mat,
            &state.secret_mats.cold_mist_mat,
            &state.secret_mats.water_curtain_mat,
        ] {
            if let Some(mut mat) = materials.get_mut(handle) {
                mat.base_color_texture = Some(linear_tex.clone());
            }
        }
        state.secret_runes_mist_loaded = true;
    }

    // 0b. Wave-22 Reactive 3D Secret Realm Subterranean Layout Builder & Live Puzzle Animation!
    if let Some(layout) = sim.active_secret_realm_layout() {
        let key = (layout.realm, layout.run_index);
        if state.active_secret_key != Some(key) {
            if let Some(old) = state.active_secret_root.take() {
                commands.entity(old).despawn();
            }
            let prog = sim.secret_dungeons.progress(layout.realm);
            let sum = spawn_secret_realm_layout_3d(
                layout,
                prog.shortcut_levers_mask,
                prog.looted_alcoves_mask,
                &mut commands,
                &mut meshes,
                &state.secret_mats,
                Some(&tex),
            );
            state.active_secret_root = Some(sum.root_entity);
            state.active_secret_key = Some(key);
        }
    } else if let Some(old) = state.active_secret_root.take() {
        commands.entity(old).despawn();
        state.active_secret_key = None;
    }

    // Animate concealed overworld doors, carved rune seals, clue traces & interactive puzzle pieces
    for (dv, mut tf) in &mut secret.door_q {
        let unsealed = sim.secret_dungeons.progress(dv.realm).stage == DiscoveryStage::Unsealed;
        let (target_pos, target_rot) = if unsealed {
            match dv.entrance_kind {
                SecretEntranceKind::RotatableBuddhistShrine => (
                    dv.closed_pos + Vec3::new(0.85, 0.0, -0.35),
                    Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                ),
                SecretEntranceKind::HearthstoneCellarTrapdoor => (
                    dv.closed_pos + Vec3::new(0.0, 0.72, -0.82),
                    Quat::from_rotation_x(-1.18),
                ),
                SecretEntranceKind::SunkenCanalSluiceGrate => {
                    (dv.closed_pos + Vec3::new(0.0, 2.05, 0.0), Quat::IDENTITY)
                }
                SecretEntranceKind::DisguisedDryWell => (
                    dv.closed_pos + Vec3::new(1.55, 0.02, 0.0),
                    Quat::from_rotation_y(0.65),
                ),
                SecretEntranceKind::WaterfallCavern | SecretEntranceKind::CliffsideCrevice => {
                    (dv.closed_pos + Vec3::new(1.75, 0.0, 0.0), Quat::IDENTITY)
                }
            }
        } else {
            (dv.closed_pos, Quat::IDENTITY)
        };
        tf.translation = tf.translation.lerp(target_pos, 0.16);
        tf.rotation = tf.rotation.slerp(target_rot, 0.16);
    }

    for (rv, mut tf, mut vis) in &mut secret.rune_seal_q {
        let stage = sim.secret_dungeons.progress(rv.realm).stage;
        let want_vis = if stage == DiscoveryStage::Hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *vis != want_vis {
            *vis = want_vis;
        }
        if stage != DiscoveryStage::Hidden {
            let speed = match stage {
                DiscoveryStage::Clued => 0.18,
                DiscoveryStage::Revealed => 0.55,
                DiscoveryStage::Unsealed => 1.10,
                DiscoveryStage::Hidden => 0.0,
            };
            tf.rotation = Quat::from_rotation_y(t * speed);
        }
    }

    for (cv, mut vis) in &mut secret.clue_trace_q {
        let mask = sim.secret_dungeons.progress(cv.realm).clues_inspected_mask;
        let inspected = (mask & (1u8 << cv.clue_idx.min(1))) != 0;
        let want = if inspected {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
        }
    }

    for (pv, mut tf, mut vis, mut mat_h) in &mut secret.puzzle_step_q {
        let prog = sim.secret_dungeons.progress(pv.realm);
        let lit =
            prog.stage == DiscoveryStage::Unsealed || pv.step_idx < prog.puzzle_steps_completed;
        match pv.kind {
            SecretPuzzleKind::WuXingBrazierSequence => {
                let want = if lit {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if *vis != want {
                    *vis = want;
                }
                if lit {
                    let flicker = 0.36 + (t * 6.5 + f32::from(pv.step_idx) * 1.4).sin() * 0.05;
                    tf.scale = Vec3::new(flicker, flicker * 1.35, flicker);
                }
            }
            SecretPuzzleKind::BaguaTrigramDial => {
                let target_yaw = if lit {
                    f32::from(pv.step_idx + 1) * std::f32::consts::FRAC_PI_4
                } else {
                    0.0
                };
                tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(target_yaw), 0.20);
                let target_mat = if lit {
                    &state.secret_mats.jade_lit_mat
                } else {
                    &state.secret_mats.ashlar_wall_mat
                };
                if mat_h.0 != *target_mat {
                    mat_h.0 = target_mat.clone();
                }
            }
            SecretPuzzleKind::HarmonicBellChimes => {
                let sway = if lit {
                    (t * 5.2 + f32::from(pv.step_idx)).sin() * 0.16
                } else {
                    0.0
                };
                tf.rotation = Quat::from_rotation_z(sway);
                let target_mat = if lit {
                    &state.secret_mats.jade_lit_mat
                } else {
                    &state.secret_mats.bronze_mat
                };
                if mat_h.0 != *target_mat {
                    mat_h.0 = target_mat.clone();
                }
            }
            SecretPuzzleKind::WeightedStelePlates => {
                let target_y = if lit { pv.base_y - 0.07 } else { pv.base_y };
                tf.translation.y += (target_y - tf.translation.y) * 0.22;
                let target_mat = if lit {
                    &state.secret_mats.jade_lit_mat
                } else {
                    &state.secret_mats.ashlar_wall_mat
                };
                if mat_h.0 != *target_mat {
                    mat_h.0 = target_mat.clone();
                }
            }
        }
    }

    // Live sync inside an active subterranean secret realm (shortcut gates, levers, alcoves & traps)
    if let Some(active_realm) = sim.secret_dungeons.active_realm {
        let prog = sim.secret_dungeons.progress(active_realm);
        for (gv, mut tf, mut vis) in &mut secret.shortcut_gate_q {
            if gv.realm != active_realm {
                continue;
            }
            let open = (prog.shortcut_levers_mask & (1u8 << gv.lever_id.min(7))) != 0;
            let want = if open {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            if *vis != want {
                *vis = want;
            }
            tf.translation.y = if open { gv.base_y - 3.4 } else { gv.base_y };
        }
        for (lv, mut tf, mut mat_h) in &mut secret.lever_q {
            if lv.realm != active_realm {
                continue;
            }
            let pulled = (prog.shortcut_levers_mask & (1u8 << lv.lever_id.min(7))) != 0;
            tf.rotation = Quat::from_rotation_z(if pulled { -0.58 } else { 0.48 });
            let target_mat = if pulled {
                &state.secret_mats.jade_lit_mat
            } else {
                &state.secret_mats.bronze_mat
            };
            if mat_h.0 != *target_mat {
                mat_h.0 = target_mat.clone();
            }
        }
        for (av, mut tf) in &mut secret.alcove_q {
            if av.realm != active_realm {
                continue;
            }
            let looted = (prog.looted_alcoves_mask & (1u8 << av.alcove_id.min(7))) != 0;
            tf.scale.y = if looted { 0.34 } else { 0.78 };
        }
        for (tv, mut tf) in &mut secret.trap_q {
            if tv.realm != active_realm {
                continue;
            }
            let period = u64::from(tv.period_ticks.max(1));
            let phase = (sim.tick.wrapping_add(u64::from(tv.phase_ticks))) % period;
            let hot = phase < (period / 3).max(1);
            tf.scale.y = if hot { 0.30 } else { 0.10 };
        }
    }

    // 1. Rebuild subterranean geometry cleanly whenever `layout_revision` changes!
    if tomb.active_inside && state.spawned_revision != tomb.layout_revision {
        if let Some(old) = state.root.take() {
            commands.entity(old).despawn();
        }
        for (_, ent) in state.loot_spawned.drain() {
            commands.entity(ent).despawn();
        }
        state.spawned_revision = tomb.layout_revision;
        let layout = &tomb.layout;
        let meta = layout.site.meta();
        let accent = Color::srgb(meta.accent_rgb[0], meta.accent_rgb[1], meta.accent_rgb[2]);
        let street_props = StreetPropAssets::build(&mut meshes, &mut materials, &tex);

        let root_ent = commands
            .spawn((TombCityRoot, Transform::IDENTITY, Visibility::Visible))
            .with_children(|root| {
                // 0) Continuous Subterranean Basalt Cavern Bedrock + Vaulted Rock Cavern Ceiling Canopy
                //    (eliminates pitch-black void sky above cutaway walls & frames cyan skylight oculi!)
                let cx0 = m(layout.origin_x_mm);
                let cz0 = m(layout.origin_z_mm - 26_000);
                let bedrock_mesh = meshes.add(tiled_box_mesh(124.0, 0.6, 124.0, 2.8));
                root.spawn((
                    Mesh3d(bedrock_mesh),
                    MeshMaterial3d(state.cavern_bedrock_mat.clone()),
                    Transform::from_xyz(cx0, floor_y - 1.45, cz0),
                ));
                let ceiling_mesh = meshes.add(tiled_box_mesh(124.0, 0.7, 124.0, 3.0));
                root.spawn((
                    Mesh3d(ceiling_mesh),
                    MeshMaterial3d(state.cavern_bedrock_mat.clone()),
                    NotShadowCaster,
                    Transform::from_xyz(cx0, floor_y + 6.85, cz0),
                ));
                // Controlled cool-slate cavern ceiling bounce fills (preserving dark shadow pockets
                // so warm bronze braziers & cyan optical beams achieve full chiaroscuro contrast!)
                for &(rlx, rlz) in &[
                    (cx0, m(layout.origin_z_mm - 5_500)),
                    (cx0, m(layout.origin_z_mm - 13_500)),
                    (
                        m(layout.light_puzzle.seal_x_mm),
                        m(layout.light_puzzle.seal_z_mm + 2_000),
                    ),
                    (m(layout.boss_x_mm), m(layout.boss_z_mm + 1_200)),
                    (m(layout.boss_x_mm - 4_500), m(layout.boss_z_mm - 2_000)),
                    (m(layout.boss_x_mm + 4_500), m(layout.boss_z_mm - 2_000)),
                ] {
                    root.spawn((
                        PointLight {
                            color: Color::srgb(0.44, 0.64, 0.80),
                            intensity: 42_000.0,
                            range: 22.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(rlx, floor_y + 5.25, rlz),
                    ));
                }
                for side in [-1.0f32, 1.0f32] {
                    let water_mesh = meshes.add(tiled_box_mesh(3.8, 0.16, 66.0, 2.2));
                    root.spawn((
                        Mesh3d(water_mesh),
                        MeshMaterial3d(state.cavern_water_mat.clone()),
                        Transform::from_xyz(cx0 + side * 8.2, floor_y - 0.88, cz0),
                    ));
                }
                for k in 0..24i32 {
                    let ang = (k as f32 / 24.0) * std::f32::consts::TAU;
                    let rx = cx0 + ang.cos() * (22.0 + ((k * 7) % 11) as f32 * 1.4);
                    let rz = cz0 + ang.sin() * (28.0 + ((k * 5) % 9) as f32 * 1.5);
                    root.spawn((
                        WorldAssetRoot(tex.glb_taihu_rock.clone()),
                        Transform::from_xyz(rx, floor_y - 1.15, rz)
                            .with_rotation(Quat::from_rotation_y(ang))
                            .with_scale(Vec3::splat(1.35 + (k % 3) as f32 * 0.45)),
                    ));
                    if k % 4 == 0 {
                        root.spawn((
                            WorldAssetRoot(tex.glb_stone_lantern.clone()),
                            Transform::from_xyz(
                                rx * 0.88 + cx0 * 0.12,
                                floor_y - 1.12,
                                rz * 0.88 + cz0 * 0.12,
                            )
                            .with_scale(Vec3::splat(1.18)),
                        ));
                    }
                }

                // a) Properly UV-Tiled Subterranean Stone Floor Slabs + North/Side Cutaway Walls
                for room in &layout.rooms {
                    let cx = m((room.min_x + room.max_x) / 2);
                    let cz = m((room.min_z + room.max_z) / 2);
                    let rw = m(room.max_x - room.min_x).max(2.0);
                    let rd = m(room.max_z - room.min_z).max(2.0);
                    let fmat = if room.role == TombRoomRole::BossVault {
                        state.boss_floor_mat.clone()
                    } else {
                        state.floor_mat.clone()
                    };
                    let floor_mesh = meshes.add(tiled_box_mesh(rw + 0.8, 0.85, rd + 0.8, 2.0));
                    root.spawn((
                        Mesh3d(floor_mesh),
                        MeshMaterial3d(fmat),
                        Transform::from_xyz(cx, floor_y - 0.425, cz),
                    ));
                    if matches!(
                        room.role,
                        TombRoomRole::BossVault
                            | TombRoomRole::EntryShrine
                            | TombRoomRole::PuzzleSanctum
                            | TombRoomRole::GuardHall
                    ) {
                        root.spawn((
                            Mesh3d(state.cube_m.clone()),
                            MeshMaterial3d(state.gold_mat.clone()),
                            Transform::from_xyz(cx, floor_y + 0.025, cz).with_scale(Vec3::new(
                                rw * 0.84,
                                0.04,
                                0.20,
                            )),
                        ));
                        root.spawn((
                            Mesh3d(state.cube_m.clone()),
                            MeshMaterial3d(state.gold_mat.clone()),
                            Transform::from_xyz(cx, floor_y + 0.025, cz).with_scale(Vec3::new(
                                0.20,
                                0.04,
                                rd * 0.84,
                            )),
                        ));
                    }
                    if matches!(
                        room.role,
                        TombRoomRole::EntryShrine
                            | TombRoomRole::GuardHall
                            | TombRoomRole::PuzzleSanctum
                            | TombRoomRole::SecretAlcove
                            | TombRoomRole::ShortcutGallery
                            | TombRoomRole::BossVault
                    ) && room.id < 10
                    {
                        let wall_h = 5.4f32;
                        if matches!(
                            room.role,
                            TombRoomRole::BossVault
                                | TombRoomRole::SecretAlcove
                                | TombRoomRole::PuzzleSanctum
                                | TombRoomRole::GuardHall
                        ) {
                            let wm = meshes.add(tiled_box_mesh(rw + 1.0, wall_h, 0.8, 2.2));
                            root.spawn((
                                Mesh3d(wm),
                                MeshMaterial3d(state.wall_mat.clone()),
                                Transform::from_xyz(
                                    cx,
                                    floor_y + wall_h * 0.5,
                                    m(room.min_z) - 0.40,
                                ),
                            ));
                        }
                        if matches!(
                            room.role,
                            TombRoomRole::BossVault
                                | TombRoomRole::EntryShrine
                                | TombRoomRole::PuzzleSanctum
                        ) {
                            for side in [-1.0f32, 1.0f32] {
                                let wm = meshes.add(tiled_box_mesh(0.8, wall_h, rd + 0.6, 2.2));
                                root.spawn((
                                    Mesh3d(wm),
                                    MeshMaterial3d(state.wall_mat.clone()),
                                    Transform::from_xyz(
                                        cx + side * (rw * 0.5 + 0.40),
                                        floor_y + wall_h * 0.5,
                                        cz,
                                    ),
                                ));
                            }
                        }
                        // Curved Song masonry vaulted arch ribs (`拱券石肋`) replacing flat slabs
                        let rib_m = meshes.add(build_vaulted_arch_rib_mesh(
                            rw + 0.9,
                            4.15,
                            1.55,
                            0.44,
                            0.58,
                            12,
                        ));
                        for &rz_off in &[-rd * 0.30, 0.0, rd * 0.30] {
                            root.spawn((
                                Mesh3d(rib_m.clone()),
                                MeshMaterial3d(state.wall_mat.clone()),
                                Transform::from_xyz(cx, floor_y, cz + rz_off),
                            ));
                        }
                        for &(sx, sz) in &[(-1.0f32, -1.0f32), (1.0, -1.0)] {
                            let lx = cx + sx * (rw * 0.42);
                            let lz = cz + sz * (rd * 0.40);
                            root.spawn((
                                WorldAssetRoot(tex.glb_stone_lantern.clone()),
                                Transform::from_xyz(lx, floor_y, lz).with_scale(Vec3::splat(1.06)),
                            ));
                            root.spawn((
                                Mesh3d(state.sphere_m.clone()),
                                MeshMaterial3d(state.fire_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(lx, floor_y + 1.48, lz)
                                    .with_scale(Vec3::splat(0.24)),
                            ));
                            // M35 Meshingun/Leartes-grade dense candle-shrine clusters & carved stone rubble beside corner lanterns
                            for c_idx in 0..3 {
                                let ca = c_idx as f32 * 2.1 + sx * 0.7;
                                let cx_c = lx - sx * (0.62 + ca.cos() * 0.24);
                                let cz_c = lz + 0.56 + ca.sin() * 0.22;
                                let ch = 0.24 + (c_idx as f32) * 0.08;
                                root.spawn((
                                    Mesh3d(state.cyl_m.clone()),
                                    MeshMaterial3d(state.gold_mat.clone()),
                                    Transform::from_xyz(cx_c, floor_y + ch * 0.5, cz_c)
                                        .with_scale(Vec3::new(0.06, ch, 0.06)),
                                ));
                                root.spawn((
                                    Mesh3d(state.sphere_m.clone()),
                                    MeshMaterial3d(state.fire_on_mat.clone()),
                                    NotShadowCaster,
                                    Transform::from_xyz(cx_c, floor_y + ch + 0.06, cz_c)
                                        .with_scale(Vec3::splat(0.065)),
                                ));
                            }
                            // Cracked ashlar fracture rubble + climbing root vine accent
                            root.spawn((
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.wall_mat.clone()),
                                Transform::from_xyz(lx + sx * 0.48, floor_y + 0.14, lz + 0.52)
                                    .with_rotation(Quat::from_euler(
                                        EulerRot::YXZ,
                                        sx * 0.42,
                                        0.16,
                                        -0.20,
                                    ))
                                    .with_scale(Vec3::new(0.46, 0.26, 0.34)),
                            ));
                        }
                        // M88 Band-Free `Jimenez IGN` Cyan Skylight Oculus Shafts + Warm Sculpted Bronze Braziers!
                        // Pairs `AFTERLIGHT` 6-lobe cool-cyan skylight bounce with warm amber brazier chiaroscuro.
                        if matches!(
                            room.role,
                            TombRoomRole::EntryShrine
                                | TombRoomRole::GuardHall
                                | TombRoomRole::PuzzleSanctum
                                | TombRoomRole::BossVault
                        ) {
                            let (sx, sz, beam_w) = if room.role == TombRoomRole::PuzzleSanctum {
                                (
                                    m(layout.light_puzzle.oculus_x_mm),
                                    m(layout.light_puzzle.oculus_z_mm),
                                    1.65f32,
                                )
                            } else {
                                (cx - 1.2, cz - 0.8, 2.10f32)
                            };
                            let ign_shaft_mat = optical.shaft_mats.add(ExtendedMaterial {
                                base: StandardMaterial {
                                    base_color: Color::srgba(0.46, 0.84, 0.96, 0.115),
                                    unlit: true,
                                    alpha_mode: AlphaMode::Blend,
                                    cull_mode: None,
                                    depth_bias: 1.0,
                                    ..default()
                                },
                                extension: SongVolumetricShaftExt {
                                    shaft_cfg: SongVolumetricShaftParams {
                                        tint_opacity: Vec4::new(0.48, 0.86, 0.98, 0.115),
                                        anim_params: Vec4::new(0.0, 0.18, 2.8, 1.95),
                                    },
                                },
                            });
                            root.spawn((
                                Mesh3d(state.beam_cyl_m.clone()),
                                MeshMaterial3d(ign_shaft_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(sx, floor_y + 4.4, sz)
                                    .with_rotation(Quat::from_euler(
                                        EulerRot::XYZ,
                                        0.08,
                                        0.0,
                                        -0.10,
                                    ))
                                    .with_scale(Vec3::new(beam_w, 9.6, beam_w)),
                                VolumetricShaftBeam {
                                    kind: ShaftKind::GoldenSunbeam,
                                    base_opacity: 0.115,
                                    mat_handle: ign_shaft_mat,
                                },
                            ));
                            // Cool cyan skylight oculus bounce fill contrasting warm bronze palace braziers
                            root.spawn((
                                PointLight {
                                    color: Color::srgb(0.46, 0.82, 0.98),
                                    intensity: 68_000.0,
                                    range: 19.0,
                                    shadow_maps_enabled: false,
                                    ..default()
                                },
                                Transform::from_xyz(sx, floor_y + 6.4, sz),
                            ));
                        }
                        // M88 Sculpted Palace Bronze Braziers (`m87_palace_floor_brazier.glb`) +
                        // Warm `AFTERLIGHT` Indirect Bounce Probes flanking key subterranean halls!
                        if matches!(
                            room.role,
                            TombRoomRole::EntryShrine
                                | TombRoomRole::PuzzleSanctum
                                | TombRoomRole::BossVault
                        ) {
                            let brazier_off = if room.role == TombRoomRole::BossVault {
                                4.4f32
                            } else {
                                3.1f32
                            };
                            for (bi, &side) in [-1.0f32, 1.0f32].iter().enumerate() {
                                let bx = cx + side * brazier_off;
                                let bz = cz
                                    + if room.role == TombRoomRole::PuzzleSanctum {
                                        0.4
                                    } else {
                                        -1.2
                                    };
                                root.spawn((
                                    WorldAssetRoot(tex.glb_m87_palace_floor_brazier.clone()),
                                    Transform::from_xyz(bx, floor_y, bz)
                                        .with_rotation(Quat::from_rotation_y(side * 0.45)),
                                ));
                                root.spawn((
                                    PointLight {
                                        color: Color::srgb(1.0, 0.66, 0.28),
                                        intensity: 95_000.0,
                                        range: 17.5,
                                        shadow_maps_enabled: false,
                                        ..default()
                                    },
                                    Transform::from_xyz(bx, floor_y + 1.35, bz),
                                    AfterlightBounceLight {
                                        zone: SongGiZone::UndergroundTombHall,
                                        base_lumens: 95_000.0,
                                        phase: (room.id as f32) * 1.1 + bi as f32 * 0.8,
                                    },
                                ));
                            }
                        }
                        if room.role == TombRoomRole::BossVault {
                            // 4 flanking Soulslike stone guardian statues on carved plinths + imperial wall banners
                            for &(gx, gz) in
                                &[(-6.2f32, 4.4f32), (6.2, 4.4), (-6.2, -3.2), (6.2, -3.2)]
                            {
                                // Pedestal
                                root.spawn((
                                    Mesh3d(state.cube_m.clone()),
                                    MeshMaterial3d(state.wall_mat.clone()),
                                    Transform::from_xyz(cx + gx, floor_y + 0.45, cz + gz)
                                        .with_scale(Vec3::new(1.10, 0.90, 1.10)),
                                ));
                                // Robed warrior torso & helm
                                root.spawn((
                                    Mesh3d(state.cyl_m.clone()),
                                    MeshMaterial3d(state.guard_mat.clone()),
                                    Transform::from_xyz(cx + gx, floor_y + 1.72, cz + gz)
                                        .with_scale(Vec3::new(0.48, 1.65, 0.44)),
                                ));
                                root.spawn((
                                    Mesh3d(state.sphere_m.clone()),
                                    MeshMaterial3d(state.gold_mat.clone()),
                                    Transform::from_xyz(cx + gx, floor_y + 2.74, cz + gz)
                                        .with_scale(Vec3::new(0.26, 0.30, 0.26)),
                                ));
                                // Vertical ceremonial halberd staff
                                root.spawn((
                                    Mesh3d(state.cyl_m.clone()),
                                    MeshMaterial3d(state.gate_iron_mat.clone()),
                                    Transform::from_xyz(
                                        cx + gx - gx.signum() * 0.42,
                                        floor_y + 1.95,
                                        cz + gz,
                                    )
                                    .with_scale(Vec3::new(0.06, 2.85, 0.06)),
                                ));
                            }
                            // 4 tattered crimson-gold imperial banners along North Ashlar Wall
                            for &bx_off in &[-5.6f32, -2.4, 2.4, 5.6] {
                                root.spawn((
                                    Mesh3d(state.cube_m.clone()),
                                    MeshMaterial3d(state.boss_cloak_mat.clone()),
                                    Transform::from_xyz(
                                        cx + bx_off,
                                        floor_y + 2.15,
                                        m(room.min_z) + 0.06,
                                    )
                                    .with_scale(Vec3::new(0.76, 2.10, 0.06)),
                                ));
                                root.spawn((
                                    Mesh3d(state.cube_m.clone()),
                                    MeshMaterial3d(state.gold_mat.clone()),
                                    Transform::from_xyz(
                                        cx + bx_off,
                                        floor_y + 3.16,
                                        m(room.min_z) + 0.08,
                                    )
                                    .with_scale(Vec3::new(0.92, 0.10, 0.10)),
                                ));
                            }
                        }
                        let light_col = if room.role == TombRoomRole::BossVault {
                            accent
                        } else {
                            Color::srgb(1.0, 0.66, 0.30)
                        };
                        root.spawn((
                            PointLight {
                                color: light_col,
                                intensity: if room.role == TombRoomRole::BossVault {
                                    180_000.0
                                } else {
                                    125_000.0
                                },
                                range: 18.5,
                                shadow_maps_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(cx, floor_y + 3.8, cz),
                        ));
                    }
                }

                // b) Entry Return Archway + Reset Shrine (`归墟石龛`) + Imperial Boss Sarcophagus
                root.spawn((
                    WorldAssetRoot(tex.glb_tomb_portal_arch.clone()),
                    Transform::from_xyz(
                        m(layout.entry_spawn_x_mm),
                        floor_y,
                        m(layout.origin_z_mm - 1_500),
                    )
                    .with_scale(Vec3::splat(0.95)),
                ));
                root.spawn((
                    WorldAssetRoot(tex.glb_stone_stupa_brazier.clone()),
                    Transform::from_xyz(
                        m(layout.reset_shrine_x_mm),
                        floor_y,
                        m(layout.reset_shrine_z_mm),
                    )
                    .with_scale(Vec3::splat(1.15)),
                ));
                root.spawn((
                    WorldAssetRoot(tex.glb_tomb_sarcophagus.clone()),
                    Transform::from_xyz(m(layout.boss_x_mm), floor_y, m(layout.boss_z_mm - 3_800))
                        .with_scale(Vec3::splat(1.22)),
                ));

                // c) Carved Octagonal Obsidian Pillars + Flared Song Capitals
                let carved_pillar_m = meshes.add(build_carved_crypt_pillar_mesh(4.2, 0.42));
                for pil in &layout.pillars {
                    let px = m(pil.x_mm);
                    let pz = m(pil.z_mm);
                    root.spawn((
                        Mesh3d(carved_pillar_m.clone()),
                        MeshMaterial3d(state.wall_mat.clone()),
                        Transform::from_xyz(px, floor_y, pz),
                    ));
                    root.spawn((
                        Mesh3d(state.cube_m.clone()),
                        MeshMaterial3d(state.gold_mat.clone()),
                        Transform::from_xyz(px, floor_y + 4.18, pz)
                            .with_scale(Vec3::new(1.16, 0.20, 1.16)),
                    ));
                }

                // d) Retractable Iron Gates & Cracked Secret Illusion Wall
                for g in &layout.gates {
                    let gx = m((g.min_x + g.max_x) / 2);
                    let gz = m((g.min_z + g.max_z) / 2);
                    let gw = m(g.max_x - g.min_x).max(0.7);
                    let gd = m(g.max_z - g.min_z).max(0.7);
                    let mat = if g.id == 2 {
                        state.secret_wall_mat.clone()
                    } else {
                        state.gate_iron_mat.clone()
                    };
                    let gate_mesh = meshes.add(tiled_box_mesh(gw, 3.3, gd, 1.8));
                    root.spawn((
                        TombGateVis {
                            id: g.id,
                            base_y: floor_y + 1.65,
                        },
                        Mesh3d(gate_mesh),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(gx, floor_y + 1.65, gz),
                    ));
                }

                // e) Interactive Puzzles (Bagua Plate, Oil Brazier, Shortcut Winch)
                for pz_node in &layout.puzzles {
                    if pz_node.kind == TombPuzzleKind::CrackedSecretWall {
                        continue;
                    }
                    let px = m(pz_node.x_mm);
                    let pz = m(pz_node.z_mm);
                    match pz_node.kind {
                        TombPuzzleKind::BaguaPlate => {
                            // Carved octagonal nephrite-jade stone relief dais + golden bronze Bagua border ring!
                            root.spawn((
                                TombPuzzleVis {
                                    id: pz_node.id,
                                    kind: pz_node.kind,
                                },
                                Mesh3d(state.cyl_m.clone()),
                                MeshMaterial3d(state.jade_off_mat.clone()),
                                Transform::from_xyz(px, floor_y + 0.07, pz)
                                    .with_scale(Vec3::new(1.85, 0.14, 1.85)),
                            ));
                            root.spawn((
                                Mesh3d(state.ring_m.clone()),
                                MeshMaterial3d(state.gold_mat.clone()),
                                Transform::from_xyz(px, floor_y + 0.145, pz)
                                    .with_scale(Vec3::new(1.06, 1.0, 1.06)),
                            ));
                        }
                        TombPuzzleKind::OilBrazier => {
                            root.spawn((
                                WorldAssetRoot(tex.glb_bronze_ding.clone()),
                                Transform::from_xyz(px, floor_y, pz).with_scale(Vec3::splat(1.18)),
                            ));
                            root.spawn((
                                TombPuzzleVis {
                                    id: pz_node.id,
                                    kind: pz_node.kind,
                                },
                                Mesh3d(state.sphere_m.clone()),
                                MeshMaterial3d(state.jade_off_mat.clone()),
                                Transform::from_xyz(px, floor_y + 1.15, pz)
                                    .with_scale(Vec3::splat(0.55)),
                            ));
                        }
                        TombPuzzleKind::ShortcutWinch => {
                            root.spawn((
                                TombPuzzleVis {
                                    id: pz_node.id,
                                    kind: pz_node.kind,
                                },
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.gold_mat.clone()),
                                Transform::from_xyz(px, floor_y + 0.85, pz)
                                    .with_scale(Vec3::new(0.45, 1.5, 0.45)),
                            ));
                        }
                        TombPuzzleKind::CrackedSecretWall => {}
                    }
                }

                // e2) M88 Interactive 3-Mirror Skylight Optical Beam Puzzle (`青铜聚光镜` + `日晷玄玉印台`)!
                let lp = &layout.light_puzzle;
                for mir in &lp.mirrors {
                    let yaw_rad = f32::from(mir.yaw_octant & 7) * std::f32::consts::FRAC_PI_4;
                    root.spawn((
                        TombMirrorVis { id: mir.id },
                        WorldAssetRoot(tex.glb_m88_bronze_mirror_stand.clone()),
                        Transform::from_xyz(m(mir.x_mm), floor_y, m(mir.z_mm))
                            .with_rotation(Quat::from_rotation_y(yaw_rad)),
                        Visibility::Inherited,
                    ));
                }
                // Sculpted Imperial Jade Sun-Seal Pedestal (`m88_jade_sun_seal_pedestal.glb`)
                let seal_x = m(lp.seal_x_mm);
                let seal_z = m(lp.seal_z_mm);
                root.spawn((
                    WorldAssetRoot(tex.glb_m88_jade_sun_seal_pedestal.clone()),
                    Transform::from_xyz(seal_x, floor_y, seal_z),
                    Visibility::Inherited,
                ));
                // Glowing Relic Seal Activation Halo & Vertical Cyan-Gold Beam when puzzle solved!
                let seal_shaft_mat = optical.shaft_mats.add(ExtendedMaterial {
                    base: StandardMaterial {
                        base_color: Color::srgba(0.38, 0.96, 0.84, 0.16),
                        unlit: true,
                        alpha_mode: AlphaMode::Blend,
                        cull_mode: None,
                        depth_bias: 1.0,
                        ..default()
                    },
                    extension: SongVolumetricShaftExt {
                        shaft_cfg: SongVolumetricShaftParams {
                            tint_opacity: Vec4::new(0.42, 0.98, 0.86, 0.16),
                            anim_params: Vec4::new(0.0, 0.42, 3.6, 1.75),
                        },
                    },
                });
                root.spawn((
                    TombJadeSealHaloVis,
                    Transform::from_xyz(seal_x, floor_y + 0.08, seal_z),
                    if lp.seal_unlocked {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                ))
                .with_children(|sp| {
                    sp.spawn((
                        Mesh3d(state.ring_m.clone()),
                        MeshMaterial3d(state.jade_on_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(1.65)),
                    ));
                    sp.spawn((
                        Mesh3d(state.beam_cyl_m.clone()),
                        MeshMaterial3d(seal_shaft_mat.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0.0, 3.4, 0.0).with_scale(Vec3::new(0.95, 6.8, 0.95)),
                        VolumetricShaftBeam {
                            kind: ShaftKind::IncensePlume,
                            base_opacity: 0.16,
                            mat_handle: seal_shaft_mat,
                        },
                    ));
                    sp.spawn((
                        PointLight {
                            color: Color::srgb(0.32, 0.98, 0.84),
                            intensity: 48_000.0,
                            range: 12.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 1.45, 0.0),
                    ));
                });

                // 4 Dynamic Horizontal/Oculus Optical Light-Beam Shafts (`Oculus -> M0 -> M1 -> M2 -> Jade Seal`)
                for seg_idx in 0..4usize {
                    let beam_halo_mat = optical.shaft_mats.add(ExtendedMaterial {
                        base: StandardMaterial {
                            base_color: Color::srgba(0.42, 0.94, 0.90, 0.14),
                            unlit: true,
                            alpha_mode: AlphaMode::Blend,
                            cull_mode: None,
                            depth_bias: 1.0,
                            ..default()
                        },
                        extension: SongVolumetricShaftExt {
                            shaft_cfg: SongVolumetricShaftParams {
                                tint_opacity: Vec4::new(0.46, 0.96, 0.92, 0.14),
                                anim_params: Vec4::new(0.0, 0.55, 3.2, 1.75),
                            },
                        },
                    });
                    root.spawn((
                        TombLightBeamVis { seg_idx },
                        Transform::from_xyz(seal_x, floor_y + 1.16, seal_z),
                        Visibility::Hidden,
                    ))
                    .with_children(|bp| {
                        // Slender luminous cyan-jade optical core (`0.09 m` diameter)
                        bp.spawn((
                            Mesh3d(state.cyl_m.clone()),
                            MeshMaterial3d(state.beam_core_mat.clone()),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::new(0.18, 1.0, 0.18)),
                        ));
                        // Silky Jimenez IGN volumetric outer optical aura
                        bp.spawn((
                            Mesh3d(state.beam_cyl_m.clone()),
                            MeshMaterial3d(beam_halo_mat.clone()),
                            NotShadowCaster,
                            Transform::from_scale(Vec3::new(0.55, 1.0, 0.55)),
                            VolumetricShaftBeam {
                                kind: ShaftKind::IncensePlume,
                                base_opacity: 0.14,
                                mat_handle: beam_halo_mat,
                            },
                        ));
                    });
                }

                // f) Tomb Treasure Chests (Secret Epic Reliquary & Shortcut Coffer)
                for ch in &layout.chests {
                    let mat = if ch.is_secret_epic {
                        state.chest_epic_mat.clone()
                    } else {
                        state.chest_rare_mat.clone()
                    };
                    root.spawn((
                        TombChestVis { id: ch.id },
                        Mesh3d(state.cube_m.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(m(ch.x_mm), floor_y + 0.42, m(ch.z_mm))
                            .with_scale(Vec3::new(1.18, 0.78, 0.74)),
                    ));
                }

                // g) Tactical Substance Props inside Tomb & Boss Vault (A3 sculpted `world_street_props`!)
                for (pi, prop) in layout.props.iter().enumerate() {
                    if uses_sculpted_street_prop(prop.kind) {
                        root.spawn((
                            TombPropVis { idx: pi },
                            Transform::from_xyz(m(prop.x_mm), floor_y, m(prop.z_mm))
                                .with_rotation(sim_yaw_quat(prop.yaw_u16))
                                .with_scale(Vec3::splat(1.08)),
                            Visibility::Inherited,
                        ))
                        .with_children(|p| match prop.kind {
                            PropKind::WaterCistern => spawn_water_cistern(p, &street_props),
                            PropKind::OilPressVat => spawn_oil_press_vat(p, &street_props),
                            PropKind::CargoBale => spawn_cargo_cask(p, &street_props),
                            _ => {}
                        });
                    } else {
                        let glb = match prop.kind {
                            PropKind::IncenseCenser => tex.glb_incense_censer.clone(),
                            _ => tex.glb_bronze_ding.clone(),
                        };
                        root.spawn((
                            TombPropVis { idx: pi },
                            WorldAssetRoot(glb),
                            Transform::from_xyz(m(prop.x_mm), floor_y, m(prop.z_mm))
                                .with_rotation(sim_yaw_quat(prop.yaw_u16))
                                .with_scale(Vec3::splat(1.14)),
                        ));
                    }
                }

                // h) Subterranean Armored Terracotta Tomb Guardians
                for (gi, g) in tomb.guards.iter().enumerate() {
                    let sc = if g.is_elite { 1.16 } else { 1.0 };
                    root.spawn((
                        TombGuardVis { idx: gi },
                        Transform::from_xyz(m(g.x_mm), floor_y, m(g.z_mm))
                            .with_scale(Vec3::splat(sc)),
                        Visibility::Inherited,
                    ))
                    .with_children(|gp| {
                        gp.spawn((
                            Mesh3d(tex.mesh_song_robe.clone()),
                            MeshMaterial3d(state.guard_mat.clone()),
                            Transform::IDENTITY,
                        ));
                        gp.spawn((
                            Mesh3d(tex.mesh_song_head.clone()),
                            MeshMaterial3d(state.boss_armor_mat.clone()),
                            Transform::from_xyz(0.0, 1.32, 0.0),
                        ));
                        gp.spawn((
                            Mesh3d(state.cube_m.clone()),
                            MeshMaterial3d(state.gold_mat.clone()),
                            Transform::from_xyz(0.45, 1.05, 0.28)
                                .with_scale(Vec3::new(1.15, 0.08, 0.06)),
                        ));
                    });
                }

                // i) Unique Multi-Phase Subterranean Tomb Boss (`XuanjiaGeneral` / `FrostWraith` / `CinderWyrm`)
                let b = &tomb.boss;
                root.spawn((
                    TombBossVis { kind: b.kind },
                    Transform::from_xyz(m(b.x_mm), floor_y, m(b.z_mm))
                        .with_rotation(sim_yaw_quat(b.yaw_u16)),
                    Visibility::Inherited,
                ))
                .with_children(|bp| {
                    match b.kind {
                        TombBossKind::IronPagodaDreadlord => {
                            // M83 Sculpted Blender 5.3 Towering `镇岳铁浮屠 · 幽冥战尊` Lamellar Dreadnought!
                            bp.spawn((
                                WorldAssetRoot(tex.glb_m83_iron_pagoda_boss_statue.clone()),
                                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(1.12)),
                            ));
                            bp.spawn((
                                Mesh3d(state.ring_m.clone()),
                                MeshMaterial3d(state.fire_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::splat(2.15)),
                            ));
                        }
                        TombBossKind::CinderWyrmSovereign => {
                            bp.spawn((
                                WorldAssetRoot(tex.glb_spirit_dragon.clone()),
                                Transform::from_xyz(0.0, 0.35, 0.0).with_scale(Vec3::splat(1.55)),
                            ));
                        }
                        TombBossKind::FrostWraithMatriarch => {
                            bp.spawn((
                                Mesh3d(tex.mesh_song_robe.clone()),
                                MeshMaterial3d(state.boss_frost_mat.clone()),
                                Transform::from_scale(Vec3::splat(1.38)),
                            ));
                            bp.spawn((
                                Mesh3d(tex.mesh_song_head.clone()),
                                MeshMaterial3d(state.boss_frost_mat.clone()),
                                Transform::from_xyz(0.0, 1.82, 0.0).with_scale(Vec3::splat(1.32)),
                            ));
                            bp.spawn((
                                Mesh3d(state.ring_m.clone()),
                                MeshMaterial3d(state.jade_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.0, 1.15, 0.0).with_scale(Vec3::splat(1.45)),
                            ));
                        }
                        TombBossKind::XuanjiaGeneral => {
                            // Towering Ironclad Terracotta Warlord with Horned Gilded Crest & Jade Halberd!
                            bp.spawn((
                                Mesh3d(tex.mesh_song_robe.clone()),
                                MeshMaterial3d(state.boss_armor_mat.clone()),
                                Transform::from_scale(Vec3::new(1.52, 1.48, 1.52)),
                            ));
                            bp.spawn((
                                WorldAssetRoot(tex.glb_hero_cuirass.clone()),
                                Transform::from_xyz(0.0, 1.42, 0.0)
                                    .with_rotation(Quat::from_rotation_y(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(1.58)),
                            ));
                            bp.spawn((
                                WorldAssetRoot(tex.glb_tomb_boss_crest.clone()),
                                Transform::from_xyz(0.0, 2.02, 0.0)
                                    .with_rotation(Quat::from_rotation_y(
                                        std::f32::consts::FRAC_PI_2,
                                    ))
                                    .with_scale(Vec3::splat(1.52)),
                            ));
                            bp.spawn((
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.boss_cloak_mat.clone()),
                                Transform::from_xyz(-0.38, 1.25, 0.0)
                                    .with_rotation(Quat::from_rotation_z(-0.18))
                                    .with_scale(Vec3::new(0.10, 1.55, 0.84)),
                            ));
                            // Massive Gilded Dragon Halberd (`方天画戟`)
                            bp.spawn((
                                Mesh3d(state.cyl_m.clone()),
                                MeshMaterial3d(state.gold_mat.clone()),
                                Transform::from_xyz(0.55, 1.42, 0.42)
                                    .with_rotation(Quat::from_rotation_z(-0.28))
                                    .with_scale(Vec3::new(0.08, 2.95, 0.08)),
                            ));
                            bp.spawn((
                                Mesh3d(state.cube_m.clone()),
                                MeshMaterial3d(state.jade_on_mat.clone()),
                                NotShadowCaster,
                                Transform::from_xyz(0.95, 2.55, 0.42)
                                    .with_rotation(Quat::from_rotation_z(-0.28))
                                    .with_scale(Vec3::new(0.42, 0.72, 0.06)),
                            ));
                        }
                    }
                });
            })
            .id();
        state.root = Some(root_ent);
    } else if !tomb.active_inside
        && let Some(old) = state.root.take()
    {
        commands.entity(old).despawn();
        for (_, ent) in state.loot_spawned.drain() {
            commands.entity(ent).despawn();
        }
        state.spawned_revision = 0;
        return;
    }

    if !tomb.active_inside {
        return;
    }

    // 2. Sync live interactive gates, puzzles, chests, props, guards & boss!
    for (gv, mut tf, mut vis) in &mut gate_q {
        let opened = tomb
            .layout
            .gates
            .iter()
            .find(|g| g.id == gv.id)
            .is_some_and(|g| g.opened);
        if opened {
            *vis = Visibility::Hidden;
            tf.translation.y = gv.base_y - 3.6;
        } else {
            *vis = Visibility::Inherited;
            tf.translation.y = gv.base_y;
        }
    }
    for (pv, mut mat_h) in &mut puzzle_q {
        let solved = tomb
            .layout
            .puzzles
            .iter()
            .find(|p| p.id == pv.id)
            .is_some_and(|p| p.solved);
        if solved {
            let target = match pv.kind {
                TombPuzzleKind::OilBrazier => &state.fire_on_mat,
                _ => &state.jade_on_mat,
            };
            if mat_h.0 != *target {
                mat_h.0 = target.clone();
            }
        }
    }
    for (cv, mut tf) in &mut chest_q {
        let opened = tomb
            .layout
            .chests
            .iter()
            .find(|c| c.id == cv.id)
            .is_some_and(|c| c.opened);
        tf.scale.y = if opened { 0.36 } else { 0.78 };
    }
    for (pv, mut vis) in &mut prop_q {
        let broken = tomb.prop_broken.get(pv.idx).copied().unwrap_or(false);
        *vis = if broken {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (gv, mut tf, mut vis) in &mut guard_q {
        if let Some(g) = tomb.guards.get(gv.idx) {
            if !g.alive {
                *vis = Visibility::Hidden;
            } else {
                *vis = Visibility::Inherited;
                let ph = (f32::from(g.anim_phase) / 65_536.0) * std::f32::consts::TAU;
                tf.translation = Vec3::new(m(g.x_mm), floor_y + ph.sin().abs() * 0.08, m(g.z_mm));
                tf.rotation = sim_yaw_quat(g.yaw_u16);
            }
        }
    }
    for (bv, mut tf, mut vis) in &mut boss_q {
        let b = &tomb.boss;
        if !b.alive {
            *vis = Visibility::Hidden;
        } else {
            *vis = Visibility::Inherited;
            let ph = (f32::from(b.anim_phase) / 65_536.0) * std::f32::consts::TAU;
            let hover = if bv.kind == TombBossKind::CinderWyrmSovereign {
                0.35 + (t * 2.4).sin() * 0.18
            } else if bv.kind == TombBossKind::FrostWraithMatriarch {
                0.22 + (t * 3.0).sin() * 0.12
            } else {
                ph.sin().abs() * 0.10
            };
            let stagger_lean = if b.stagger_ticks > 0 { 0.32 } else { 0.0 };
            let enrage_scale = if b.phase >= 2 { 1.12 } else { 1.0 };
            tf.translation = Vec3::new(m(b.x_mm), floor_y + hover, m(b.z_mm));
            tf.rotation = sim_yaw_quat(b.yaw_u16) * Quat::from_rotation_z(stagger_lean);
            tf.scale = Vec3::splat(enrage_scale);
        }
    }

    // 2b. M88 Animate Rotating Bronze Mirrors, Optical Light-Beam Chain & Jade Sun-Seal Halo!
    let lp = &tomb.layout.light_puzzle;
    for (mv, mut tf) in &mut optical.mirror_q {
        if let Some(mir) = lp.mirrors.get(mv.id as usize) {
            let target_yaw = f32::from(mir.yaw_octant & 7) * std::f32::consts::FRAC_PI_4;
            tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(target_yaw), 0.28);
        }
    }
    for (bv, mut tf, mut vis) in &mut optical.beam_q {
        let Some(seg) = lp.segments.get(bv.seg_idx) else {
            *vis = Visibility::Hidden;
            continue;
        };
        if !seg.active {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        if bv.seg_idx == 0 {
            // Vertical cyan skylight oculus core descending directly onto Mirror 0 disc (`y = +1.16..+6.8 m`)
            let mx = m(seg.x1_mm);
            let mz = m(seg.z1_mm);
            tf.translation = Vec3::new(mx, floor_y + 3.98, mz);
            tf.rotation = Quat::IDENTITY;
            tf.scale = Vec3::new(1.15, 5.64, 1.15);
        } else {
            let p0 = Vec3::new(m(seg.x0_mm), floor_y + 1.16, m(seg.z0_mm));
            let p1 = Vec3::new(m(seg.x1_mm), floor_y + 1.16, m(seg.z1_mm));
            let delta = p1 - p0;
            let len = delta.length().max(0.1);
            let dir = delta / len;
            tf.translation = (p0 + p1) * 0.5;
            tf.rotation = Quat::from_rotation_arc(Vec3::Y, dir);
            let pulse = 1.0 + (t * 5.2 + bv.seg_idx as f32).sin() * 0.08;
            tf.scale = Vec3::new(pulse, len, pulse);
        }
    }
    for (_, mut tf, mut vis) in &mut optical.seal_halo_q {
        if lp.seal_unlocked {
            *vis = Visibility::Inherited;
            tf.rotation = Quat::from_rotation_y(t * 0.95);
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 3. Spawn & despawn iconic Diablo/Elden-Ring-grade beaming Tier 1..5 vertical Boss Loot Pillars!
    let active_drop_ids: Vec<u32> = tomb
        .loot_drops
        .iter()
        .filter(|d| !d.collected)
        .map(|d| d.id)
        .collect();
    state.loot_spawned.retain(|id, ent| {
        let keep = active_drop_ids.contains(id);
        if !keep {
            commands.entity(*ent).despawn();
        }
        keep
    });
    for drop in &tomb.loot_drops {
        if drop.collected || state.loot_spawned.contains_key(&drop.id) {
            continue;
        }
        let (base_col, hdr_emissive, beam_h, beam_r) = match drop.rarity_code {
            4 => (
                Color::srgba(1.0, 0.72, 0.16, 0.56),
                LinearRgba::new(5.8, 2.8, 0.35, 1.0),
                7.6f32,
                0.56f32, // T5 Mythic Imperial Gold-Crimson Pillar
            ),
            3 => (
                Color::srgba(0.80, 0.36, 1.0, 0.54),
                LinearRgba::new(3.4, 0.85, 5.2, 1.0),
                6.4,
                0.48, // T4 Epic Amethyst Pillar
            ),
            2 => (
                Color::srgba(0.24, 0.76, 1.0, 0.52),
                LinearRgba::new(0.45, 2.4, 4.8, 1.0),
                5.4,
                0.44, // T3 Rare Azure Pillar
            ),
            1 => (
                Color::srgba(0.26, 0.94, 0.56, 0.48),
                LinearRgba::new(0.35, 3.2, 1.45, 1.0),
                4.6,
                0.40, // T2 Uncommon Jade Pillar
            ),
            _ => (
                Color::srgba(0.96, 0.90, 0.74, 0.46),
                LinearRgba::new(2.2, 1.95, 1.30, 1.0),
                3.8,
                0.36, // T1 Guaranteed Relic-Material Amber-Ivory Beam
            ),
        };
        let outer_beam_mat = materials.add(StandardMaterial {
            base_color: base_col,
            emissive: hdr_emissive * 0.65,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let core_beam_mat = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: hdr_emissive * 1.45,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let ring_mat = materials.add(StandardMaterial {
            base_color: base_col,
            emissive: hdr_emissive * 1.25,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            cull_mode: None,
            ..default()
        });
        let light_col = match drop.rarity_code {
            4 => Color::srgb(1.0, 0.68, 0.18),
            3 => Color::srgb(0.76, 0.36, 1.0),
            2 => Color::srgb(0.28, 0.72, 1.0),
            1 => Color::srgb(0.26, 0.92, 0.56),
            _ => Color::srgb(0.96, 0.88, 0.68),
        };
        let lx = m(drop.x_mm);
        let lz = m(drop.z_mm);
        let ent = commands
            .spawn((
                TombLootDropVis,
                Transform::from_xyz(lx, floor_y + 0.05, lz),
                Visibility::Visible,
            ))
            .with_children(|lp| {
                // Ornate gilded reliquary coffer on stone floor
                lp.spawn((
                    Mesh3d(state.cube_m.clone()),
                    MeshMaterial3d(state.gold_mat.clone()),
                    Transform::from_xyz(0.0, 0.28, 0.0)
                        .with_rotation(Quat::from_rotation_y(0.78))
                        .with_scale(Vec3::new(0.64, 0.44, 0.64)),
                ));
                // Glowing rarity ground halo ring
                lp.spawn((
                    Mesh3d(state.ring_m.clone()),
                    MeshMaterial3d(ring_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::splat(1.25)),
                ));
                // Outer translucent additive rarity light pillar
                lp.spawn((
                    Mesh3d(state.beam_cyl_m.clone()),
                    MeshMaterial3d(outer_beam_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, beam_h * 0.5, 0.0).with_scale(Vec3::new(
                        beam_r * 2.2,
                        beam_h,
                        beam_r * 2.2,
                    )),
                ));
                // Brilliant central HDR skyward core needle
                lp.spawn((
                    Mesh3d(state.beam_cyl_m.clone()),
                    MeshMaterial3d(core_beam_mat),
                    NotShadowCaster,
                    Transform::from_xyz(0.0, beam_h * 0.5, 0.0).with_scale(Vec3::new(
                        beam_r * 0.62,
                        beam_h * 1.04,
                        beam_r * 0.62,
                    )),
                ));
                lp.spawn((
                    PointLight {
                        color: light_col,
                        intensity: 26_000.0 + f32::from(drop.rarity_code) * 10_000.0,
                        range: 11.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 1.5, 0.0),
                ));
            })
            .id();
        state.loot_spawned.insert(drop.id, ent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use jianghu_world::OUTER_WAVE4_5B_REGIONS;

    #[test]
    fn m106_vaulted_arch_rib_and_carved_pillar_meshes_are_valid_and_tangent_bearing() {
        let arch = build_vaulted_arch_rib_mesh(8.0, 3.6, 1.5, 0.42, 0.56, 12);
        let pillar = build_carved_crypt_pillar_mesh(4.2, 0.40);
        for (name, mesh) in [("arch_rib", &arch), ("carved_pillar", &pillar)] {
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("{name} missing positions");
            };
            let Some(VertexAttributeValues::Float32x3(norms)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("{name} missing normals");
            };
            let Some(VertexAttributeValues::Float32x4(tans)) =
                mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
            else {
                panic!("{name} missing tangents");
            };
            assert!(pos.len() >= 24, "{name} too few vertices");
            assert!(pos.iter().flatten().all(|v| v.is_finite()));
            assert!(norms.iter().all(|n| Vec3::from(*n).is_normalized()));
            assert!(tans.iter().flatten().all(|v| v.is_finite()));
            let idx_len = mesh.indices().expect("indices").len();
            assert!(idx_len >= 36 && idx_len % 3 == 0);
        }

        // Verify arch crown rises strictly above its springline (`spring_y = 3.6`, `rise = 1.5`)
        let Some(VertexAttributeValues::Float32x3(arch_pos)) =
            arch.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            unreachable!();
        };
        let min_y = arch_pos.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let max_y = arch_pos
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            min_y >= 3.55 && max_y >= 5.10,
            "arch Y span {min_y}..{max_y}"
        );
    }

    #[test]
    fn m106_subterranean_fog_config_eliminates_washed_out_grey_veil() {
        let fog = subterranean_fog_config();
        let lin = fog.color.to_linear();
        // Low-luminance obsidian fog (`luma < 0.05`) + disabled solar inscatter prevents grey lift!
        let luma = 0.2126 * lin.red + 0.7152 * lin.green + 0.0722 * lin.blue;
        assert!(luma < 0.02, "subterranean fog too bright: luma={luma}");
        assert_eq!(fog.directional_light_color, Color::NONE);
        match fog.falloff {
            FogFalloff::Linear { start, end } => {
                assert!(start >= 120.0 && end > start + 150.0);
            }
            other => panic!("expected calibrated linear fog falloff, got {other:?}"),
        }
    }

    #[test]
    fn m106_outer_crypt_layouts_and_headless_ecs_streaming_cover_all_10_wave4_5b_regions() {
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            OuterCryptMaterials::headless_default(&mut materials)
        };

        let mut total_rooms = 0usize;
        let mut total_props = 0usize;
        let mut total_ribs = 0usize;
        let mut total_pillars = 0usize;
        let mut total_braziers = 0usize;

        for &reg in &OUTER_WAVE4_5B_REGIONS {
            let spec = secret_crypt_entrance_for_region(reg)
                .unwrap_or_else(|| panic!("expected M106 secret crypt spec for {reg:?}"));
            let layout = build_outer_crypt_layout(&spec);

            assert_eq!(layout.region, reg);
            assert_eq!(layout.rooms.len(), spec.rooms.len());
            assert!(layout.rooms.len() >= 3);
            assert!(!layout.corridors.is_empty());
            assert!(layout.floor_elev_mm <= layout.surface_elev_mm - MIN_CRYPT_DEPTH_MM);

            // Verify ZERO room-to-room AABB overlap in every outer crypt!
            for i in 0..layout.rooms.len() {
                for j in (i + 1)..layout.rooms.len() {
                    assert!(
                        !layout.rooms[i].overlaps_xz(&layout.rooms[j]),
                        "outer crypt {reg:?} rooms {} and {} overlap!",
                        layout.rooms[i].room_id,
                        layout.rooms[j].room_id
                    );
                }
            }

            // Spawn into headless ECS under `RegionEntityScope(reg)`, verify counts, then evict cleanly!
            let summary = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let sum = {
                    let mut commands = Commands::new(&mut q, world);
                    spawn_outer_crypt_layout(&layout, &mut commands, &mut meshes, &mats, None)
                };
                q.apply(world);
                sum
            });

            assert_eq!(summary.rooms_spawned, spec.rooms.len());
            assert_eq!(summary.props_spawned, spec.total_destructible_props());
            assert!(summary.arch_ribs_spawned >= spec.rooms.len() * 3);
            assert!(summary.pillars_spawned >= spec.rooms.len() * 4);
            assert!(summary.braziers_spawned >= spec.rooms.len() * 2);

            let live_rooms = world
                .query::<&OuterCryptRoomVis>()
                .iter(&world)
                .filter(|r| r.region == reg)
                .count();
            let live_ribs = world
                .query::<&OuterCryptArchRibVis>()
                .iter(&world)
                .filter(|r| r.region == reg)
                .count();
            let live_pillars = world
                .query::<&OuterCryptPillarVis>()
                .iter(&world)
                .filter(|p| p.region == reg)
                .count();
            let live_braziers = world
                .query::<&OuterCryptBrazierVis>()
                .iter(&world)
                .filter(|b| b.region == reg)
                .count();
            let live_props = world
                .query::<&OuterCryptPropVis>()
                .iter(&world)
                .filter(|p| p.region == reg)
                .count();
            assert_eq!(live_rooms, summary.rooms_spawned);
            assert_eq!(live_ribs, summary.arch_ribs_spawned);
            assert_eq!(live_pillars, summary.pillars_spawned);
            assert_eq!(live_braziers, summary.braziers_spawned);
            assert_eq!(live_props, summary.props_spawned);

            total_rooms += summary.rooms_spawned;
            total_props += summary.props_spawned;
            total_ribs += summary.arch_ribs_spawned;
            total_pillars += summary.pillars_spawned;
            total_braziers += summary.braziers_spawned;

            // Despawn via `RegionEntityScope(reg)` and verify 0 leftover entities!
            let victims: Vec<Entity> = world
                .query::<(Entity, &RegionEntityScope)>()
                .iter(&world)
                .filter_map(|(e, s)| (s.0 == reg).then_some(e))
                .collect();
            assert_eq!(victims.len(), 1);
            for ent in victims {
                world.despawn(ent);
            }
            assert_eq!(world.query::<&OuterCryptRoot>().iter(&world).count(), 0);
            assert_eq!(world.query::<&OuterCryptRoomVis>().iter(&world).count(), 0);
            assert_eq!(world.query::<&OuterCryptPropVis>().iter(&world).count(), 0);
        }

        // All 10 Wave 4-5B outer crypts (`37` rooms, `77` destructible props) verified!
        assert_eq!(total_rooms, 37);
        assert_eq!(total_props, 77);
        assert!(total_ribs >= 111);
        assert!(total_pillars >= 148);
        assert!(total_braziers >= 80);
    }

    #[test]
    fn t2_is_subterranean_active_unifies_m106_crypt_visibility_and_room0_alignment() {
        use jianghu_core::ContentRegistry;
        use jianghu_world::OUTER_WAVE4_5B_REGIONS;

        let mut sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
        assert!(!is_subterranean_active(&sim));

        sim.active_tomb.active_inside = true;
        assert!(is_subterranean_active(&sim));
        sim.active_tomb.active_inside = false;
        assert!(!is_subterranean_active(&sim));

        sim.outer_bosses_crypts.active_crypt_idx = Some(0);
        assert!(
            is_subterranean_active(&sim),
            "M106 active_crypt_idx must activate unified subterranean mode"
        );

        // A3 sculpted prop routing check
        assert!(uses_sculpted_street_prop(PropKind::WaterCistern));
        assert!(uses_sculpted_street_prop(PropKind::OilPressVat));
        assert!(uses_sculpted_street_prop(PropKind::CargoBale));
        assert!(!uses_sculpted_street_prop(PropKind::IncenseCenser));

        // Verify OuterCryptRoot does NOT carry OverworldGroundSlab (keeps underground rooms visible!)
        // while OuterCryptEntranceVis DOES carry OverworldGroundSlab (hides surface portal!)
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            OuterCryptMaterials::headless_default(&mut materials)
        };
        for &reg in &OUTER_WAVE4_5B_REGIONS {
            let spec = secret_crypt_entrance_for_region(reg).unwrap();
            let layout = build_outer_crypt_layout(&spec);
            let (rx0, ry0, rz0) = layout.room_center_mm(0).expect("Room 0 center");
            assert_eq!(rx0, spec.entrance_x_mm);
            assert_eq!(ry0, spec.floor_elev_mm());
            assert_eq!(
                rz0,
                spec.entrance_z_mm - 4_000 - layout.rooms[0].span_z_mm() / 2
            );

            let summary = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let sum = {
                    let mut commands = Commands::new(&mut q, world);
                    spawn_outer_crypt_layout(&layout, &mut commands, &mut meshes, &mats, None)
                };
                q.apply(world);
                sum
            });
            assert!(
                !world
                    .entity(summary.root_entity)
                    .contains::<OverworldGroundSlab>(),
                "OuterCryptRoot for {reg:?} must NOT carry OverworldGroundSlab"
            );
            let entrance_slabs = world
                .query_filtered::<Entity, (With<OuterCryptEntranceVis>, With<OverworldGroundSlab>)>(
                )
                .iter(&world)
                .count();
            assert_eq!(
                entrance_slabs, 1,
                "Overworld surface entrance for {reg:?} must carry OverworldGroundSlab"
            );
            world.despawn(summary.root_entity);
        }
    }

    #[test]
    fn w13_outer_crypt_spawns_recessed_bedrock_apron_and_zero_child_visibility_visible() {
        use jianghu_world::OUTER_WAVE4_5B_REGIONS;

        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            OuterCryptMaterials::headless_default(&mut materials)
        };

        for &reg in &OUTER_WAVE4_5B_REGIONS {
            let spec = secret_crypt_entrance_for_region(reg).unwrap();
            let layout = build_outer_crypt_layout(&spec);
            let floor_y = m(layout.floor_elev_mm);
            let summary = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let sum = {
                    let mut commands = Commands::new(&mut q, world);
                    spawn_outer_crypt_layout(&layout, &mut commands, &mut meshes, &mats, None)
                };
                q.apply(world);
                sum
            });

            // 1. Subterranean container starts Hidden above ground (zero blue light bleed onto
            //    sunlit plazas!) and holds the recessed basalt bedrock apron (`floor_y - 0.14 m`)!
            let sub_containers: Vec<(Entity, Visibility)> = world
                .query::<(Entity, &OuterCryptSubterraneanVis, &Visibility)>()
                .iter(&world)
                .filter(|(_, s, _)| s.region == reg)
                .map(|(e, _, &v)| (e, v))
                .collect();
            assert_eq!(
                sub_containers.len(),
                1,
                "{reg:?} must wrap all subterranean crypt geometry & lights in 1 OuterCryptSubterraneanVis"
            );
            assert_eq!(
                sub_containers[0].1,
                Visibility::Hidden,
                "{reg:?} OuterCryptSubterraneanVis must start Hidden above ground"
            );
            const {
                assert!(OUTER_CRYPT_PERIMETER_LIGHT_RANGE_M <= 20.0);
            }

            let aprons: Vec<(Entity, Vec3)> = world
                .query::<(Entity, &OuterCryptBedrockApronVis, &Transform)>()
                .iter(&world)
                .filter(|(_, a, _)| a.region == reg)
                .map(|(e, _, tf)| (e, tf.translation))
                .collect();
            assert_eq!(
                aprons.len(),
                1,
                "{reg:?} outer crypt must spawn exactly 1 OuterCryptBedrockApronVis slab"
            );
            let (apron_ent, apron_pos) = aprons[0];
            assert!(
                world.entity(apron_ent).contains::<NotShadowCaster>(),
                "{reg:?} OuterCryptBedrockApronVis must carry NotShadowCaster"
            );
            let expected_center_y =
                floor_y - OUTER_CRYPT_BEDROCK_RECESS_M - OUTER_CRYPT_BEDROCK_THICKNESS_M * 0.5;
            assert!(
                (apron_pos.y - expected_center_y).abs() < 1e-4,
                "{reg:?} bedrock apron top must sit at floor_y - 0.14 m (expected center y={expected_center_y:.3}, got {:.3})",
                apron_pos.y
            );

            // 2. ZERO children/descendants of `OuterCryptRoot` use `Visibility::Visible`!
            let mut stack: Vec<Entity> = world
                .get::<Children>(summary.root_entity)
                .expect("outer crypt root children")
                .iter()
                .collect();
            while let Some(kid) = stack.pop() {
                if let Some(vis) = world.get::<Visibility>(kid) {
                    assert_ne!(
                        *vis,
                        Visibility::Visible,
                        "{reg:?} OuterCrypt descendant must use Visibility::Inherited or Hidden (never Visibility::Visible)"
                    );
                }
                if let Some(ch) = world.get::<Children>(kid) {
                    stack.extend(ch.iter());
                }
            }
            world.despawn(summary.root_entity);
        }

        // 3. Static audit across ALL 6 W13-3 owned files: zero child-builder `.spawn((..., Visibility::Visible))`!
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for rel in [
            "macro_interior_render.rs",
            "tomb_render.rs",
            "chunk_stream.rs",
            "raid_render.rs",
            "open_road_render.rs",
            "world_render.rs",
        ] {
            let text = std::fs::read_to_string(src_dir.join(rel))
                .unwrap_or_else(|e| panic!("failed reading {rel}: {e}"));
            let lines: Vec<&str> = text.lines().collect();
            for (idx, line) in lines.iter().enumerate() {
                if !line.contains("Visibility::Visible") || line.trim_start().starts_with("//") {
                    continue;
                }
                // Check recent preceding 12 lines for child-builder `.spawn(` (not `commands.spawn(`!)
                let start = idx.saturating_sub(12);
                let window = lines[start..=idx].join("\n");
                let has_child_spawn = ["root.spawn(", "p.spawn(", "b.spawn(", "ent.spawn("]
                    .iter()
                    .any(|pat| window.contains(pat));
                let has_cmd_spawn = window.contains("commands.spawn(");
                if has_child_spawn && !has_cmd_spawn {
                    panic!(
                        "child Visibility::Visible trap detected in {rel}:{} -> {}",
                        idx + 1,
                        line.trim()
                    );
                }
            }
        }
    }

    #[test]
    fn w14_outer_crypt_chiaroscuro_darkens_bedrock_and_spawns_stepped_basalt_ledges() {
        // 1. Calibrated subterranean chiaroscuro constants (`tour_15/16`: mean_luma ~60, SHADOW_CRUSH < 2%).
        assert!(
            OUTER_CRYPT_BEDROCK_BASE_RGB
                .iter()
                .all(|&c| (0.10..=0.22).contains(&c)),
            "bedrock base RGB must be deepened dark basalt, got {OUTER_CRYPT_BEDROCK_BASE_RGB:?}"
        );
        assert!(
            OUTER_CRYPT_BEDROCK_EMISSIVE_RGB
                .iter()
                .all(|&c| (0.012..=0.040).contains(&c)),
            "bedrock emissive must sit in chiaroscuro anti-crush band, got {OUTER_CRYPT_BEDROCK_EMISSIVE_RGB:?}"
        );
        const {
            assert!(OUTER_CRYPT_BEDROCK_TILE_M <= 1.50);
            assert!(OUTER_CRYPT_PERIMETER_LIGHT_INTENSITY <= 18_000.0);
            assert!(OUTER_CRYPT_PERIMETER_LIGHT_RANGE_M <= 18.0);
            assert!(OUTER_CRYPT_KEYSTONE_LIGHT_INTENSITY <= 40_000.0);
        }

        // 2. ECS spawn verifies stepped quarry basalt ledges live inside Hidden OuterCryptSubterraneanVis
        //    with `NotShadowCaster` and restrained perimeter lights (zero overworld light bleed!).
        let spec = secret_crypt_entrance_for_region(jianghu_world::OUTER_WAVE4_5B_REGIONS[0])
            .expect("Wave 4-5B region[0] must own an M106 outer crypt");
        let layout = build_outer_crypt_layout(&spec);
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let summary = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
            world.resource_scope(|world, mut materials: Mut<Assets<StandardMaterial>>| {
                let mats = OuterCryptMaterials::headless_default(&mut materials);
                let mut commands = world.commands();
                let s = spawn_outer_crypt_layout(&layout, &mut commands, &mut meshes, &mats, None);
                world.flush();
                s
            })
        });

        let ledges: Vec<Entity> = world
            .query_filtered::<Entity, With<OuterCryptBasaltLedgeVis>>()
            .iter(&world)
            .collect();
        assert_eq!(
            ledges.len(),
            OUTER_CRYPT_BASALT_LEDGE_COUNT,
            "outer crypt must spawn {OUTER_CRYPT_BASALT_LEDGE_COUNT} stepped basalt relief ledges"
        );
        for ent in ledges {
            assert!(
                world.entity(ent).contains::<NotShadowCaster>(),
                "every stepped basalt ledge must carry NotShadowCaster"
            );
            assert_ne!(
                world.get::<Visibility>(ent).copied(),
                Some(Visibility::Visible),
                "stepped basalt ledge must never override Hidden OuterCryptSubterraneanVis parent"
            );
        }

        let sub_ent = world
            .query_filtered::<Entity, With<OuterCryptSubterraneanVis>>()
            .single(&world)
            .expect("single OuterCryptSubterraneanVis");
        assert_eq!(
            world.get::<Visibility>(sub_ent).copied(),
            Some(Visibility::Hidden),
            "OuterCryptSubterraneanVis must start Hidden above ground (zero overworld light bleed)"
        );
        let sub_children = world
            .get::<Children>(sub_ent)
            .expect("OuterCryptSubterraneanVis children");
        let mut perimeter_lights = 0usize;
        for kid in sub_children.iter() {
            if let Some(pl) = world.get::<PointLight>(kid)
                && (pl.intensity - OUTER_CRYPT_PERIMETER_LIGHT_INTENSITY).abs() < 1.0
            {
                assert!(
                    pl.range <= OUTER_CRYPT_PERIMETER_LIGHT_RANGE_M + 1e-4,
                    "perimeter bounce light range must be clamped <= {OUTER_CRYPT_PERIMETER_LIGHT_RANGE_M}m"
                );
                perimeter_lights += 1;
            }
        }
        assert_eq!(
            perimeter_lights, 4,
            "expected 4 restrained subterranean perimeter lights inside OuterCryptSubterraneanVis"
        );
        world.despawn(summary.root_entity);
    }

    #[test]
    fn w22_secret_entrances_walkable_3d_realms_and_schedule_zero_b0001() {
        use jianghu_core::ContentRegistry;
        use jianghu_sim::{PlayerIntent, SecretDungeonIntent, SimWorld};

        // 1. Verify all 12 concealed secret entrances (6 distinct SecretEntranceKind disguises + 24 clues)
        //    spawn cleanly in headless ECS with OverworldGroundSlab and strictly Hidden rune seals!
        let mut world = World::new();
        world.insert_resource(Assets::<Mesh>::default());
        world.insert_resource(Assets::<StandardMaterial>::default());
        let mats = {
            let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
            SecretRealmMaterials::headless_default(&mut materials)
        };

        let mut entrance_kind_mask = 0u8;
        let mut puzzle_kind_mask = 0u8;
        for spec in &SECRET_REALM_SPECS {
            entrance_kind_mask |= 1u8 << (spec.entrance_kind as u8);
            puzzle_kind_mask |= 1u8 << (spec.puzzle_kind as u8);
            let y = m(spec.surface_elev_mm);
            world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut commands = world.commands();
                let (_root, clues_n, puzzles_n) = spawn_secret_realm_entrance_assembly(
                    spec,
                    y,
                    [y, y],
                    spec.region.is_continent_macro().then_some(spec.region),
                    &mut commands,
                    &mut meshes,
                    &mats,
                    None,
                );
                assert_eq!(clues_n, 2);
                assert_eq!(puzzles_n, usize::from(spec.puzzle_step_count));
                world.flush();
            });
        }
        assert_eq!(
            entrance_kind_mask, 0b11_1111,
            "all 6 concealed SecretEntranceKind disguises must be spawned"
        );
        assert_eq!(
            puzzle_kind_mask, 0b1111,
            "all 4 multi-step SecretPuzzleKind mechanisms must be spawned"
        );
        assert_eq!(
            world
                .query::<&SecretRealmEntranceRoot>()
                .iter(&world)
                .count(),
            12
        );
        assert_eq!(
            world.query::<&SecretRealmClueVis>().iter(&world).count(),
            24
        );
        // Zero spoilers at boot: every carved rune seal & clue trace starts strictly Hidden!
        for (_, vis) in world
            .query::<(&SecretRealmRuneSealVis, &Visibility)>()
            .iter(&world)
        {
            assert_eq!(
                *vis,
                Visibility::Hidden,
                "SecretRealmRuneSealVis must start Hidden (zero neon spoilers!)"
            );
        }
        for (_, vis) in world
            .query::<(&SecretRealmClueTraceVis, &Visibility)>()
            .iter(&world)
        {
            assert_eq!(*vis, Visibility::Hidden);
        }

        // 2. Verify all 12 walkable 3D SecretRealmLayouts across all 4 archetypes spawn rooms,
        //    connected corridors, stair treads (MultiLevelDungeon), shortcut gates/levers/alcoves
        //    (ProceduralMaze), canal bridges/services (UndergroundCity) & toppled ruin monuments!
        let mut total_stairs = 0usize;
        let mut total_bridges = 0usize;
        let mut total_services = 0usize;
        let mut total_alcoves = 0usize;
        let mut total_levers = 0usize;
        for realm in SecretRealmId::ALL {
            let layout = SecretRealmLayout::generate(42, realm, 0);
            let sum = world.resource_scope(|world, mut meshes: Mut<Assets<Mesh>>| {
                let mut commands = world.commands();
                let s = spawn_secret_realm_layout_3d(
                    &layout,
                    0,
                    0,
                    &mut commands,
                    &mut meshes,
                    &mats,
                    None,
                );
                world.flush();
                s
            });
            assert_eq!(sum.rooms_spawned, layout.rooms.len());
            assert_eq!(sum.corridors_spawned, layout.corridors.len());
            assert_eq!(sum.alcoves_spawned, layout.alcoves.len());
            assert_eq!(sum.levers_spawned, layout.shortcut_levers.len());
            if layout.archetype == SecretRealmArchetype::MultiLevelDungeon {
                assert!(
                    sum.stair_treads_spawned >= 8,
                    "MultiLevelDungeon {realm:?} must spawn stepped 3D stair treads"
                );
            }
            if layout.archetype == SecretRealmArchetype::UndergroundCity {
                assert!(sum.bridges_spawned >= 1 && sum.services_spawned >= 1);
            }
            if layout.archetype == SecretRealmArchetype::AncientRuins {
                assert!(sum.services_spawned >= 1);
            }
            total_stairs += sum.stair_treads_spawned;
            total_bridges += sum.bridges_spawned;
            total_services += sum.services_spawned;
            total_alcoves += sum.alcoves_spawned;
            total_levers += sum.levers_spawned;
            world.despawn(sum.root_entity);
        }
        assert!(total_stairs >= 24 && total_bridges >= 3 && total_services >= 6);
        assert!(total_alcoves >= 12 && total_levers >= 6);

        // 3. Verify `is_subterranean_active(sim)` activates when entering any Wave-22 Secret Realm!
        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
        assert!(!is_subterranean_active(&sim));
        let realm = SecretRealmId::BaguaShiftingLabyrinth;
        let spec = realm.spec();
        fn step(sim: &mut SimWorld, act: SecretDungeonIntent) {
            sim.step(PlayerIntent {
                secret_dungeon_action: Some(act),
                ..Default::default()
            });
        }
        step(
            &mut sim,
            SecretDungeonIntent::InspectSecretClue {
                realm: realm as u8,
                clue_idx: 0,
            },
        );
        step(
            &mut sim,
            SecretDungeonIntent::InspectSecretClue {
                realm: realm as u8,
                clue_idx: 1,
            },
        );
        for i in 0..spec.puzzle_step_count {
            step(
                &mut sim,
                SecretDungeonIntent::TriggerSecretPuzzleStep {
                    realm: realm as u8,
                    step_code: spec.puzzle_sequence[usize::from(i)],
                },
            );
        }
        step(&mut sim, SecretDungeonIntent::EnterSecretRealm(realm as u8));
        assert!(
            is_subterranean_active(&sim),
            "is_subterranean_active must be true inside an active Wave-22 secret realm"
        );
        step(&mut sim, SecretDungeonIntent::ExitSecretRealm);
        assert!(!is_subterranean_active(&sim));

        // 4. Verify `sync_tomb_dungeon_scene` initializes in a Bevy Schedule with 0 B0001 conflicts!
        let mut sched_world = World::new();
        sched_world.insert_resource(crate::SimRes(sim));
        sched_world.insert_resource(Assets::<Mesh>::default());
        sched_world.insert_resource(Assets::<StandardMaterial>::default());
        sched_world.insert_resource(Assets::<SongVolumetricShaftMaterial>::default());
        let mut sched = Schedule::default();
        sched.add_systems(sync_tomb_dungeon_scene);
        // Note: `initialize` validates all `Query` & `Res` disjointness (B0001) without needing ProceduralTextures!
        sched
            .initialize(&mut sched_world)
            .expect("sync_tomb_dungeon_scene must initialize with 0 B0001 conflicts");
    }
}
