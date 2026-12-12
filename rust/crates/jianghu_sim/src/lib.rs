//! Deterministic 60 Hz real-time simulation supporting 100,000+ characters via 3-tier SoA LOD,
//! targeted x86_64 AVX2 + inline `asm!` numeric kernels, Soul Sacrifice offering deck combos,
//! seamless indoor/outdoor action combat, destructible props, and Six Doors crime escalation.

pub mod agents;
pub mod deck;
pub mod gastronomy;
pub mod hyper_scale;
pub mod kernels;
pub mod life_sim;
pub mod lisp_rules;
pub mod open_road;
pub mod sim;
pub mod society;
pub mod survey_calibration;
pub mod timing_wheel;
pub mod trade_supply;

pub use agents::{
    AI_ATTACK, AI_CHASE, AI_DEAD, AI_FLEE, AI_GUARD, AI_IDLE, AI_PATROL, AI_STUNNED, ANIM_ATTACK,
    ANIM_DASH, ANIM_DEAD, ANIM_GUARD, ANIM_IDLE, ANIM_RUN, ANIM_WALK, AgentStore,
    DEFAULT_POPULATION, MacroEvent, MacroEventKind, SimTier,
};
pub use deck::{
    DECK_SIZE, OFFERINGS_PER_PAGE, OfferingDeck, OfferingSkill, PAGE_COUNT, PAGE_TITLES,
};
pub use gastronomy::{
    CULINARY_VENUE_COUNT, CULINARY_VENUE_NAMES, CookedCreation, CulinaryCategory, CulinaryGrade,
    CulinaryMethod, CulinarySocialEvent, GastronomyState, INGREDIENT_SPECS, IngredientSpec,
    KnifeTechnique, PreservationKind, SONG_DISH_COUNT, SONG_INGREDIENT_COUNT, SONG_MENU,
    SongDishSpec, SongIngredientId, SongVessel,
};
pub use hyper_scale::{BYTES_PER_EMPIRE_RESIDENT, CompactSongEmpireSoa, HyperTickSummary};
pub use kernels::{
    DT_60HZ_Q16, KernelBackend, active_backend, apply_damping_q14, filter_within_radius_sq,
    integrate_positions_q16, lut64_remap_u8, lut64_remap_u8_scalar, mlp64_int8_score,
    mlp64_int8_score_scalar, sum_kinetic_energy,
};
pub use life_sim::{
    AmbientWeather, CarriedPropKind, HOUSEHOLD_NAMES, LIVING_RESIDENT_COUNT, LiveActivityGoal,
    LivingResident, LivingWorldRoutineState, SongHousehold, TownVenue, turn_towards_u16,
};
pub use lisp_rules::{
    CompiledMaskRule, SONG_HARD_AXIOMS, SONG_SOFT_BYTECODE, SONG_SOFT_CLAUSES, SongRuleContext,
    eval_song_hard_axioms_aot, eval_song_soft_batch_aot, eval_song_soft_batch_vm,
    eval_song_soft_score_aot,
};
pub use open_road::{
    CoachState, OpenRoadWorldState, OpenWorldPoi, RoadRole, SimRoadTraveler, SimTradeCoach,
    TravelSurvivalState,
};
pub use sim::{
    ActiveBossInfo, ActiveTombState, BossTelegraphShape, CombatLogEntry, DamagePopupKind,
    DebrisChunk, DecalKind, FloorDecal, PlayerIntent, PlayerState, Projectile, ProjectileKind,
    RAGE_MAX_BPS, SimAudioEvent, SimAudioKind, SimBoat, SimBossTelegraph, SimDamagePopup,
    SimHorseMount, SimMetrics, SimSkillField, SimSubstancePool, SimTombLootDrop, SimVfxEvent,
    SimVfxKind, SimWorld, SkillFieldKind, SubstancePoolKind, TOMB_BOSS_CASTER_ID,
    TombBossLiveState, TombGuardLive,
};
pub use society::{
    CohortAnomalyEvent, CohortAnomalyKind, CohortResidentSummary, CommonsenseAuditReport,
    LifeStage, MultiCohortTrackReport, RoutinePhase, SocialInteractionRecord, SongCitizen,
    SongOccupation, SongSocietyState, SupplyChainLedger, audit_lifetime_commonsense,
    audit_multi_cohort_lifetime_tracks,
};
pub use survey_calibration::{SurveyCalibrationReport, SurveyPillarCheck, SurveyRuntimeState};
pub use timing_wheel::{DEFAULT_WHEEL_SLOTS, HashedTimingWheel};
pub use trade_supply::{
    COMMODITY_COUNT, CorridorShipmentState, EmpireTradeSupplyState, ItemSupplyChainTrace,
    MacroCommodity, TRADE_CORRIDOR_COUNT, TradeCorridor,
};
