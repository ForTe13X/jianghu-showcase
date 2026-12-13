//! Pure deterministic core types for Xingzhe Jianghu (zero scene-tree/engine coupling).
//!
//! Preserves AGENTS.md invariants:
//! - Named deterministic RNG streams (`RngService`).
//! - Fixed-point basis points (`Bps`) and millimeter chunk-anchored coordinates (`WorldPosMm`).
//! - Integer-only angle LUT trigonometry (no transcendental float math in sim logic).
//! - Direct loading of canonical JSON assets from `godot/labs/**/data/**`.

pub mod biopic_ontology;
pub mod cultivation;
pub mod data;
pub mod equipment_catalog;
pub mod fixed;
pub mod hash;
pub mod i18n;
pub mod ontology;
pub mod rng;
pub mod survey_data;
pub mod types;

pub use biopic_ontology::{
    ANECDOTE_TRICK_COUNT, ANECDOTE_TRICKS, AnecdoteTrick, BIOPIC_ACT_COUNT, BiopicActId,
    CulinaryEpiphanyDish, EXTREME_FRONTIER_COUNT, ExtremeFrontier, HIGH_SECURITY_VAULT_COUNT,
    HIGH_SECURITY_VAULTS, HighSecurityVaultSpec, INSTRUMENTAL_AXIS_COUNT, InstrumentalAxis,
    LEGENDARY_COOKER_COUNT, LEGENDARY_COOKERS, LegendaryCookware, MatterAtom, MemoryImprint,
    POWER_WEB_CAST, POWER_WEB_CAST_COUNT, PowerWebMemberSpec, PowerWebRole,
    RARE_ATOMIC_INGREDIENTS, RARE_INGREDIENT_COUNT, SpinozaAffect, compute_epiphany_hash,
};
pub use cultivation::{
    ActiveSetSynergy, ActivityKind, CDR_CAP_BPS, CRIT_CAP_BPS, ComputedStats, CraftedItem,
    CurioSetBonus, ELEM_STAT_CAP_BPS, EQUIP_SLOT_COUNT, ElemAxis, ElemTriple, EquipSetId,
    EquipSlot, HeroBuild, HeroPantry, HeroUniformId, ItemAffixes, ItemRarity, JadeGem, JadeInlay,
    LootDrop, MATERIAL_COUNT, MAX_JADE_SOCKETS, MAX_JADE_TIER, MAX_STASH_GEAR, MaterialKind,
    MenpaiId, MenpaiSkillId, MeridianStance, QinggongStats, QinggongTrait, RecipeId,
    SAVE_FORMAT_VERSION, STRONGHOLD_PROVENANCE, SaveSnapshot, SavedHeroBuild, SavedItem,
    SavedManual, SavedTreasure, TreasureRelic, WeaponClass, XinfaManual,
};
pub use equipment_catalog::{
    ItemDna, ItemDnaDescriptor, MaterialDomain, SEMANTIC_UNIQUE_TYPES, TOTAL_ENGRAVED_UNIQUE_TYPES,
};

pub use data::{ContentRegistry, ItemDef, SkillDef, TileDef};
pub use fixed::{
    BPS_ONE, Bps, CHUNK_SIZE_M, CHUNK_SIZE_MM, ChunkCoord, WorldPosMm, atan2_u16, cos_bps,
    isqrt_u64, sin_bps,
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
pub use rng::{RngService, RngStream, RngStreamId};
pub use survey_data::{
    BotanicalElevationBand, CircuitSurvey1080, DemRasterMeta, DemographicsEconomySurvey,
    EmpireTotals1080, LifeTableBand, PingjiangTuMetrics, ProvenanceSource, SpectralMaterialSurvey,
    UnifiedSurveyPack, UrbanArchSurvey, YingzaoFashiGrade,
};
pub use types::{Element, EntityId, Faction};
