//! Deterministic 60 Hz real-time simulation supporting 100,000+ characters via 3-tier SoA LOD,
//! targeted x86_64 AVX2 + inline `asm!` numeric kernels, Soul Sacrifice offering deck combos,
//! seamless indoor/outdoor action combat, destructible props, and Six Doors crime escalation.

pub mod aegis_crowd;
pub mod agents;
pub mod anthro_ethic_critic;
pub mod banquet_tournament;
pub mod biopic_legend;
pub mod bounty_board;
pub mod character_kernel;
pub mod citadel_raid;
pub mod combat_style;
pub mod companion_squad;
pub mod culinary_mastery;
pub mod deck;
pub mod desiring_living;
pub mod domain_reality;
pub mod empire_transit;
pub mod enemy_squads_lairs;
pub mod festivals;
pub mod gastronomy;
pub mod hyper_scale;
pub mod kernels;
pub mod life_sim;
pub mod lisp_rules;
pub mod living_campaign;
pub mod maritime_voyage;
pub mod mountain_ordeal;
pub mod mountain_trials;
pub mod narrative_exam;
pub mod npc_nav;
pub mod ontology_supply;
pub mod open_road;
pub mod playtester;
pub mod qinggong_climb;
pub mod secret_dungeons_sim;
pub mod sim;
pub mod sku_fx;
pub mod society;
pub mod supply_chain;
pub mod survey_calibration;
pub mod timing_wheel;
pub mod trade_supply;
pub mod weather;
pub mod wuxia_boss_gauntlet;

pub use aegis_crowd::{
    AegisCrowdMetrics, AegisCrowdShield, MAX_ACTIVE_CBF_CONSTRAINTS, NeighborPedestrian,
    PROVENANCE_LEDGER_CAP, RESERVED_WALL_SLOTS, SafeCrowdVelocity, SightingEventKind,
    SightingProvenanceLedger, SolidBox2dMm, SongShichenBudget, SongSightingRecord,
    has_clear_los_mm, segment_hits_aabb_mm,
};
pub use agents::{
    AI_ATTACK, AI_CHASE, AI_DEAD, AI_FLEE, AI_GUARD, AI_IDLE, AI_PATROL, AI_STUNNED, ANIM_ATTACK,
    ANIM_DASH, ANIM_DEAD, ANIM_GUARD, ANIM_IDLE, ANIM_RUN, ANIM_WALK, AgentStore,
    DEFAULT_POPULATION, MacroEvent, MacroEventKind, SimTier,
};
pub use anthro_ethic_critic::{
    AnthroEthicLivingReport, AnthroPillar, AnthroPillarResult, MonasticPreceptSample,
    audit_monastic_precepts, compute_gini, compute_spatial_crowding_pct, jensen_shannon_divergence,
    run_anthro_ethic_living_audit, shannon_entropy_bits,
};
pub use banquet_tournament::{
    BanquetMatchPhase, BanquetTournamentState, BanquetTrophyRank, BanquetVenueId,
    BanquetVerdictOutcome,
};
pub use biopic_legend::{CulinaryBiopicState, PowerWebLiveNode};
pub use bounty_board::{
    BOUNTY_SLOT_COUNT, BountyActionOutcome, BountyBoardState, BountyContract, BountyKind,
    BountyRank, BountyStatus,
};
pub use character_kernel::{
    CIVIC_CLINIC_FEE_WEN, CIVIC_HOUSEHOLD_SKU_DEFAULT_WEN, CIVIC_INCENSE_FEE_WEN,
    CIVIC_INN_BED_FEE_WEN, CIVIC_PROVISION_BUNDLE_WEN, CIVIC_SUMMER_GAUZE_WEN,
    CIVIC_THEATER_TICKET_WEN, CIVIC_WINTER_CLOAK_WEN, CIVIC_WORK_TUNIC_WEN, CharacterBody,
    CharacterMoveIntent, CharacterNeeds, CharacterStepOutcome, CharacterWeatherGear,
    CivicActionKind, CivicActionOutcome, CivicActionStatus, CivicActorMut,
    GAIT_RUN_HYSTERESIS_MM_S, GAIT_WALK_ENTER_MM_S, OUTER_WATER_CLEARANCE_MM,
    UMBRELLA_RAIN_WETNESS_THRESHOLD_BPS, civic_household_sku_price_wen, civic_household_sku_venue,
    complete_reserved_latrine_stall, execute_civic_action, point_in_outer_water,
    push_out_of_aabb_2d, reserve_latrine_stall, segment_hits_outer_water, step_character_body,
    step_character_needs,
};
pub use citadel_raid::{
    CITADEL_BALCONY_COUNT, CITADEL_SET_CHEST_COUNT, CITADEL_SHORTCUT_COUNT, CitadelRaidStepEvents,
    CitadelSetChestLive, DestructibleBalconyLive, IronPagodaBossLive, QinggongShortcutNode,
    StormveilCitadelRaidState,
};
pub use combat_style::{
    BATTLE_CUE_RING_CAP, BOSS_ACTOR_CITADEL, BOSS_ACTOR_LEGEND, BOSS_ACTOR_OUTER, BOSS_ACTOR_TOMB,
    BattleCueEvent, BattleCueEventsSince, BattleCueKind, BattleCueRing, COMPANION_ACTOR_BASE,
    CombatBeatKind, CombatStyleSpec, CombatStyleState, CombatStyleTickEvents, CombatantStyleSlot,
    CombatantStyleTable, EvadeDirection, EvadePhase, HERO_ACTOR_ID, HitReactImpulse, HitReactKind,
    MAX_COMBAT_LUNGE_SPEED_MM_S, MAX_EVADE_SPEED_MM_S, MAX_TRACKED_COMBATANTS,
    MIN_COLLAPSE_FALL_TICKS, ParryPhase, StrikePhase, StrikeSpec, WeaponFamily, combat_style_spec,
    planar_speed_mm_s,
};
pub use companion_squad::{
    COMPANION_COUNT, ComboExecResult, CompanionId, CompanionMember, CompanionSquadState, SquadOrder,
};
pub use culinary_mastery::{
    CulinaryMasteryState, CulinaryStage, REGIONAL_SPECIALTY_COUNT, REGIONAL_SPECIALTY_DISHES,
    RegionalSpecialtyDish, TastingOutcome,
};
pub use deck::{
    DECK_SIZE, OFFERINGS_PER_PAGE, OfferingDeck, OfferingSkill, PAGE_COUNT, PAGE_TITLES,
};
pub use desiring_living::{
    CompactSongResident, CoupledSongCohortReport, MEMORY_CONE_CAP, MemoryConeSlot,
    PreparedSongDayContext, PsychicDriverKind, SONG_ASSEMBLAGE_COUNT, SONG_ASSEMBLAGE_SPECS,
    SongAssemblageKind, SongAssemblageSpec, SongDesiringDecision, SongWorldContext,
    run_coupled_song_cohort, run_coupled_song_cohort_parallel,
};
pub use domain_reality::{
    DomainCheckResult, DomainDiscipline, DomainRealityReport, run_domain_reality_audit,
};
pub use empire_transit::{
    ActiveConvoyAmbush, ConvoyAmbushRaider, ConvoyCargoManifest, ConvoyInteractOutcome,
    ConvoyStatus, EMPIRE_CONVOY_COUNT, EmpireTransitNetwork, ImperialConvoy, PendingConvoyDelivery,
    TransitMode, TransitVisualKind,
};
pub use enemy_squads_lairs::{
    COVER_PER_LAIR, EnemySquadArchetype, EnemySquadsLairsState, GUARDS_PER_LAIR, LairCoverKind,
    LairCoverProp, M81SquadLairAudit, SquadCoverHitOutcome, SquadLairStepOutcome, TOTAL_LAIR_COVER,
    TOTAL_LAIR_GUARDS, TieredSquadEnemy, evaluate_m81_squad_lair_audit,
};
pub use festivals::{
    ChabaixiContestState, ChabaixiPlayerSession, FestivalActionEvents, LANTERN_BOAT_COUNT,
    LanternBoatLive, LanternBoatRideState, RIVER_LANTERN_COUNT, RiverLanternLive, SongFestivalId,
    SongFestivalState, WISHING_LANTERN_POOL, WishBlessingKind, WishingLanternLive,
    eval_lantern_boat_deck_mm,
};
pub use gastronomy::{
    CULINARY_VENUE_COUNT, CULINARY_VENUE_NAMES, CookedCreation, CulinaryCategory, CulinaryGrade,
    CulinaryMethod, CulinarySocialEvent, DishThermalProfile, GastronomyState, INGREDIENT_SPECS,
    IngredientSpec, KnifeTechnique, PreservationKind, SONG_DISH_COUNT, SONG_INGREDIENT_COUNT,
    SONG_MENU, SongDishSpec, SongIngredientId, SongVessel, pick_contextual_dish_id,
};
pub use hyper_scale::{BYTES_PER_EMPIRE_RESIDENT, CompactSongEmpireSoa, HyperTickSummary};
pub use kernels::{
    DT_60HZ_Q16, KernelBackend, active_backend, apply_damping_q14, filter_within_radius_sq,
    integrate_positions_q16, lut64_remap_u8, lut64_remap_u8_scalar, mlp64_int8_score,
    mlp64_int8_score_scalar, sum_kinetic_energy,
};
pub use life_sim::{
    AmbientWeather, CarriedPropKind, HOUSEHOLD_NAMES, LIVING_RESIDENT_COUNT, LiveActivityGoal,
    LivingResident, LivingWorldRoutineState, RegionalCitizenLive, SONG_HOUSEHOLD_COUNT,
    SongHousehold, TownVenue, VenueSlotRing, turn_towards_u16,
};
pub use lisp_rules::{
    CompiledMaskRule, SONG_HARD_AXIOMS, SONG_SOFT_BYTECODE, SONG_SOFT_CLAUSES, SongRuleContext,
    eval_song_hard_axioms_aot, eval_song_soft_batch_aot, eval_song_soft_batch_vm,
    eval_song_soft_score_aot,
};
pub use living_campaign::{
    ACOUSTIC_REF_DIST_MM, ACOUSTIC_SOURCE_COUNT, ALL_8_CHAPTERS_MASK, ALL_31_REGIONS_MASK,
    AcousticListenerMm, AcousticOcclusionRouter, AcousticRejectReason, AcousticSourceMm,
    AcousticSourceOutput, AcousticWallPanelMm, ApprovedSocialIntent, BiopicCampaignState,
    CAMPAIGN_CHAPTER_COUNT, CAMPAIGN_CHAPTERS, CRISIS_PRICE_BASE_BPS,
    CRISIS_PROPAGATION_THRESHOLD_BPS, CampaignAction, CampaignActionReceipt, CampaignChapter,
    CampaignRejectReason, ChapterObjectiveSpec, ChapterProgress, ChapterRewardSpec,
    CircuitCrisisNode, CircuitCrisisSimReport, CircuitCrisisState, CircuitReliefContract,
    ConservationSnapshot, CrisisKind, CrisisRejectReason, CrisisReliefAction, CrisisReliefReceipt,
    M105NegativeControlSummary, MAX_ABS_MOOD_DELTA_BPS, MAX_ABS_TENSION_DELTA_BPS,
    MAX_ACOUSTIC_DIST_MM, MAX_DIFFRACTION_OCCLUSION_CB, MAX_PANEL_OCCLUSION_CB,
    MAX_SLM_COPPER_OFFER_WEN, MAX_SOCIAL_UTTERANCE_BYTES, MAX_TOTAL_ATTEN_CB, MIN_OCCLUDED_LPF_HZ,
    OPEN_AIR_LPF_HZ, ObjectiveKind, SONG_CIRCUIT_TOTAL, SONG_REGION_TOTAL, SlmSocialProposal,
    SocialDirectorFirewall, SocialFirewallProbeSummary, SocialFirewallRule,
    SocialFirewallRuleProbe, SocialIntent, SocialWitnessLedger, SocialWitnessRecord,
    SocialWorldContext, SongAcousticMaterial, WitnessEventKind, apply_campaign_action,
    canonical_32_song_sources, chapter_owning_region, circuit_neighbors,
    compute_crisis_supply_shock, deterministic_song_fallback, inverse_square_atten_cb,
    run_canonical_23_circuit_crisis_sim, run_canonical_biopic_playthrough,
    run_m105_negative_controls, run_social_firewall_probe,
};
pub use maritime_voyage::{ActiveVoyage, MaritimeRouteId, MaritimeVoyageState, VoyageStepOutcome};
pub use mountain_ordeal::{MountainOrdealState, SacredMountainKind};
pub use mountain_trials::{
    MOUNTAIN_BOSS_CASTER_BASE, MountainBossKind, MountainBossLive, MountainTrialState,
};
pub use narrative_exam::{
    EXAM_INVARIANT_COUNT, NarrativeExamCheck, NarrativeLifeExamReport, run_m49_narrative_life_exam,
};
pub use npc_nav::{
    LiveCarrierAgent, MAX_BLOCKED_NAV_EDGES, MAX_NPC_WAYPOINTS, NpcNavSystem, NpcPath3d,
    NpcWaypoint3d, SiteNodeOccupancy,
};
pub use ontology_supply::{OntologySupplyState, TransitShipment};
pub use open_road::{
    CoachCargoManifest, CoachState, OpenRoadWorldState, OpenWorldPoi, RoadRole, SimRoadTraveler,
    SimTradeCoach, TravelSurvivalState,
};
pub use playtester::{
    AutonomousPlayerBot, AutonomousPlaytestSuiteReport, DefectOracleKind, DefectReproCapsule,
    IntentReplayStep, PersonaPlaytestReport, PlaytestPersona, run_m50_autonomous_playtest_suite,
    run_persona_playtest,
};
pub use qinggong_climb::{
    AIR_DASH_QI_COST_X10, AIR_DASH_SPEED_MM_S, AIR_DASH_TICKS, CLIMB_LEAP_QI_COST_X10,
    FEATHER_ROLL_MIN_DROP_MM, FEATHER_ROLL_TICKS, FREE_CLIMB_LATERAL_SPEED_MM_S,
    FREE_CLIMB_VERT_SPEED_MM_S, LEDGE_MANTLE_REACH_MM, LEDGE_MANTLE_TICKS, QinggongActorMut,
    QinggongClimbMode, QinggongClimbState, QinggongStepInput, QinggongStepOutcome,
    QinggongVfxPulseKind, ROOFTOP_GLIDE_MAX_FALL_MM_S, ROOFTOP_GLIDE_SPEED_MM_S,
    WALL_RUN_MAX_GAIN_MM, WALL_RUN_SPEED_MM_S, WATER_SKIM_CLEARANCE_MM, WATER_SKIM_SPEED_MM_S,
    step_qinggong_climb_pre_motion,
};
pub use secret_dungeons_sim::{
    SecretActionTone, SecretDungeonActionOutcome, SecretDungeonIntent, SecretDungeonSnapshot,
    SecretDungeonsSaveSnapshot, SecretDungeonsSimState, SecretRealmProgress,
};
pub use sim::{
    ActiveBossInfo, ActiveTombState, BossTelegraphShape, CombatLogEntry, DamagePopupKind,
    DebrisChunk, DecalKind, FOOT_MAX_ACCEL_DV_TICK_MM_S, FOOT_MAX_DECEL_DV_TICK_MM_S,
    FOOT_PIVOT_BRAKE_DV_TICK_MM_S, FOOT_SPEED_INDOOR_CAP_MM_S, FOOT_SPEED_JOG_MM_S,
    FOOT_SPEED_SPRINT_MM_S, FOOT_SPEED_STROLL_MM_S, FOOT_SPEED_WALK_MM_S, FloorDecal,
    FootSurfaceKind, LocomotionIntentState, LocomotionPaceGear, PlayerIntent, PlayerState,
    Projectile, ProjectileKind, RAGE_MAX_BPS, SimAudioEvent, SimAudioKind, SimBoat,
    SimBossTelegraph, SimClipAuditCounters, SimDamagePopup, SimHorseMount, SimMetrics,
    SimSkillField, SimSubstancePool, SimTombLootDrop, SimVfxEvent, SimVfxKind, SimWorld,
    SkillFieldKind, SubstancePoolKind, TOMB_BOSS_CASTER_ID, TombBossLiveState, TombGuardLive,
};
pub use sku_fx::{
    SKU_FX_RING_CAP, SkuFxActorKind, SkuFxEventsSince, SkuInteractionFxEvent, SkuInteractionFxRing,
    commodity_ontology_sku_id, resolve_civic_sku_fx, resolve_commodity_sku_fx, resolve_dish_sku_fx,
    resolve_finished_sku_fx, resolve_recipe_sku_fx,
};
pub use society::{
    CohortAnomalyEvent, CohortAnomalyKind, CohortResidentSummary, CommonsenseAuditReport,
    LifeStage, MultiCohortTrackReport, RoutinePhase, SocialInteractionRecord, SongCitizen,
    SongOccupation, SongSocietyState, SupplyChainLedger, audit_lifetime_commonsense,
    audit_multi_cohort_lifetime_tracks,
};
pub use supply_chain::{
    BAMBOO_PAPER_CLEANLINESS_BONUS_BPS, BathhouseResourceLedger, CarrierKind, CarrierOrder,
    CarrierOrderStatus, CarrierPropKind, HERBAL_BATH_FATIGUE_BONUS_BPS,
    HERBAL_BATH_HYGIENE_BONUS_BPS, HOUSEHOLD_PANTRY_COUNT, HouseholdPantryLedger,
    HouseholdPantrySlot, LogisticsJobBoard, MAX_CARRIER_ORDERS, SECTOR_BOM_RECIPE_COUNT,
    SECTOR_COUNT, SUPPLY_COMMODITY_COUNT, SUPPLY_VENUE_COUNT, SanitationCycleLedger,
    SectorBomRecipe, SectorKind, SectorTreasuries, SupplyChainState, SupplyCommodity,
    SupplyVenueId, VenueStockLedger,
};
pub use survey_calibration::{SurveyCalibrationReport, SurveyPillarCheck, SurveyRuntimeState};
pub use timing_wheel::{DEFAULT_WHEEL_SLOTS, HashedTimingWheel};
pub use trade_supply::{
    COMMODITY_COUNT, CorridorShipmentState, EmpireTradeSupplyState, ItemSupplyChainTrace,
    MacroCommodity, REGIONAL_SPECIALTY_SPEC_COUNT, REGIONAL_SPECIALTY_SPECS, RegionalSpecialtySpec,
    TRADE_CORRIDOR_COUNT, TradeCorridor, regional_specialty_for,
};
pub use weather::{SongSeason, WeatherRegime, WeatherSeasonState};
pub use wuxia_boss_gauntlet::{
    ActCombatState, BossDuelTelemetry, LEGEND_BOSS_CASTER_BASE, LEGEND_BOSS_COUNT,
    LegendBossHitOutcome, LegendBossStepOutcome, M80CombatCriticReport, PerilousKind,
    WuxiaBossGauntletState, WuxiaLegendBossId, WuxiaLegendBossLive, WuxiaLineage,
    evaluate_m80_boss_gauntlet_critic,
};
