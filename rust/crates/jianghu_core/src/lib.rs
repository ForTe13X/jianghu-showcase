//! Pure deterministic core types for Xingzhe Jianghu (zero scene-tree/engine coupling).
//!
//! Preserves AGENTS.md invariants:
//! - Named deterministic RNG streams (`RngService`).
//! - Fixed-point basis points (`Bps`) and millimeter chunk-anchored coordinates (`WorldPosMm`).
//! - Integer-only angle LUT trigonometry (no transcendental float math in sim logic).
//! - Direct loading of canonical JSON assets from `godot/labs/**/data/**`.

pub mod biopic_ontology;
pub mod completion_ledger;
pub mod cultivation;
pub mod data;
pub mod equipment_catalog;
pub mod fixed;
pub mod hash;
pub mod i18n;
pub mod ontology;
pub mod resident_dna;
pub mod rng;
pub mod sku_fx;
pub mod survey_data;
pub mod types;
pub mod user_options;

pub use biopic_ontology::{
    ANECDOTE_TRICK_COUNT, ANECDOTE_TRICKS, AnecdoteTrick, BIOPIC_ACT_COUNT, BiopicActId,
    CulinaryEpiphanyDish, EXTREME_FRONTIER_COUNT, ExtremeFrontier, HIGH_SECURITY_VAULT_COUNT,
    HIGH_SECURITY_VAULTS, HighSecurityVaultSpec, INSTRUMENTAL_AXIS_COUNT, InstrumentalAxis,
    LEGENDARY_COOKER_COUNT, LEGENDARY_COOKERS, LegendaryCookware, MatterAtom, MemoryImprint,
    POWER_WEB_CAST, POWER_WEB_CAST_COUNT, PowerWebMemberSpec, PowerWebRole,
    RARE_ATOMIC_INGREDIENTS, RARE_INGREDIENT_COUNT, SpinozaAffect, compute_epiphany_hash,
};
pub use completion_ledger::{
    CANONICAL_AR7_TOTAL, CANONICAL_AR7_VERIFIED, CANONICAL_GEO_CIRCUITS_FULL,
    CANONICAL_GEO_CIRCUITS_TOTAL, CANONICAL_GEO_REGIONS_PLAYABLE, CANONICAL_GEO_REGIONS_TOTAL,
    CANONICAL_MILESTONE_TAG, CANONICAL_QUEST_PINS, COMPLETION_FORMULA_LABEL, CompletionRollup,
    GapSeverity, JIANGHU_COMPLETION_PILLARS, PillarCompletionSpec, PillarProgress,
    UNIFIED_PROGRESS_SCHEMA_VERSION, UnifiedProgressSnapshot,
};
pub use cultivation::{
    ActiveSetSynergy, ActivityKind, CDR_CAP_BPS, CRIT_CAP_BPS, ComputedStats, CraftedItem,
    CurioSetBonus, ELEM_STAT_CAP_BPS, EQUIP_SLOT_COUNT, ElemAxis, ElemTriple, EquipSetId,
    EquipSlot, HeroBuild, HeroPantry, HeroUniformId, ItemAffixes, ItemRarity, JadeGem, JadeInlay,
    LootDrop, MATERIAL_COUNT, MAX_JADE_SOCKETS, MAX_JADE_TIER, MAX_SPARE_JADES, MAX_STASH_GEAR,
    MaterialKind, MenpaiId, MenpaiSkillId, MeridianStance, QinggongStats, QinggongTrait, RecipeId,
    SAVE_FORMAT_VERSION, STRONGHOLD_PROVENANCE, SaveSnapshot, SavedHeroBuild, SavedItem,
    SavedManual, SavedTreasure, TreasureRelic, WeaponClass, XinfaManual,
};
pub use equipment_catalog::{
    ItemDna, ItemDnaDescriptor, MaterialDomain, SEMANTIC_UNIQUE_TYPES, TOTAL_ENGRAVED_UNIQUE_TYPES,
};

pub use data::{ContentRegistry, ItemDef, SkillDef, TileDef};
pub use fixed::{
    BPS_ONE, Bps, CHUNK_SIZE_M, CHUNK_SIZE_MM, ChunkCoord, WorldPosMm, atan2_u16, cos_bps,
    isqrt_u64, isqrt_u128, sin_bps,
};
pub use hash::{StateHash, StateHasher};
pub use i18n::UiLocale;
pub use ontology::{
    CRAFT_STATION_COUNT, CraftStation, FINISHED_SUPPLIES, FINISHED_SUPPLY_COUNT,
    FUNCTIONAL_ROLE_COUNT, FinishedSupplySpec, FunctionalRole, INTERMEDIATE_COUNT, INTERMEDIATES,
    IntermediateSpec, ORIGIN_COUNT, OntologyAuditSummary, OntologySkuId, OriginCorridor,
    RAW_MATERIAL_COUNT, RAW_MATERIALS, RawMaterialSpec, SupplyDomain, primary_origin_for_supply,
    verify_ontology_invariants,
};
pub use resident_dna::{
    AR7_REF_HEIGHT_MM, AgeCohort, CharGenCohortAudit, FACE_PCA_AXIS_NAMES, FACS_24_CHANNEL_COUNT,
    FACS_24_CHANNEL_NAMES, Facs24Targets, FacsMood, GenderPresentation, MIN_ENTROPY_MILLI_BITS,
    REGIONAL_COHORT_SIZE, RESIDENT_DNA_BYTES, RIG_FLAG_72_JOINT_ENABLED, RIG_FLAG_FACS_24_ENABLED,
    RIG_FLAG_LEFT_HANDED, RIG_FLAG_MARTIAL_BEARING, RIG_FLAG_MODULAR_WARDROBE,
    RIG_FLAG_SCHOLAR_SPECTACLES, RIG_FLAG_WEATHER_CLOAK_READY, ResidentDNA, SONG_HEADGEAR_NAMES,
    SONG_INNER_COLLAR_NAMES, SONG_OUTER_ROBE_NAMES, SONG_PIGMENT_PALETTE_32, SONG_REGION_COUNT,
    SONG_RIG_72_JOINT_COUNT, SONG_RIG_72_SCHEMA, SONG_SASH_STYLE_NAMES, SongFabricWeave,
    SongFootwearArch, SongJointGroup, SongJointSpec, SongPigmentSpec, SongRig72Descriptor,
    SongSocialClass, SongWardrobeDescriptor, log2_milli_u64, shannon_entropy_milli_bits,
};
pub use rng::{RngService, RngStream, RngStreamId};
pub use sku_fx::{
    FINISHED_SKU_FX, SkuAnimClass, SkuCgiPropClass, SkuFxProfile, SkuSfxClass, SkuVfxClass,
    sku_fx_profile,
};
pub use survey_data::{
    BotanicalElevationBand, CircuitSurvey1080, DemRasterMeta, DemographicsEconomySurvey,
    EmpireTotals1080, LifeTableBand, PingjiangTuMetrics, ProvenanceSource, SpectralMaterialSurvey,
    UnifiedSurveyPack, UrbanArchSurvey, YingzaoFashiGrade,
};
pub use types::{Element, EntityId, Faction};
pub use user_options::{
    ARCHVIZ_FOV_DEFAULT_DEG, ARCHVIZ_FOV_PRESETS_DEG, AUDIO_MASTER_DEFAULT_PCT,
    AUDIO_MASTER_MAX_PCT, AUDIO_MASTER_PRESETS_PCT, ArchVizCardPolicy, ArchVizEyePreset,
    CrowdBudgetOption, DEFAULT_OPTIONS_FILE_PATH, ISO_ZOOM_DEFAULT_BPS, ISO_ZOOM_MAX_BPS,
    ISO_ZOOM_MIN_BPS, ISO_ZOOM_PRESETS_BPS, USER_OPTIONS_SCHEMA_VERSION, UserOptions,
    ViewModeOption, WeatherOption, format_archviz_fov_deg, format_audio_pct, format_bool_label,
    format_iso_zoom_bps, format_locale_label, locale_from_str_strict, locale_to_str,
    validate_persistence_path,
};
