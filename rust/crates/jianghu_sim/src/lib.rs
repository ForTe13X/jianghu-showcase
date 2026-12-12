//! Deterministic 60 Hz real-time simulation supporting 100,000+ characters via 3-tier SoA LOD,
//! targeted x86_64 AVX2 + inline `asm!` numeric kernels, Soul Sacrifice offering deck combos,
//! seamless indoor/outdoor action combat, destructible props, and Six Doors crime escalation.

pub mod agents;
pub mod deck;
pub mod kernels;
pub mod sim;

pub use agents::{
    AI_ATTACK, AI_CHASE, AI_DEAD, AI_FLEE, AI_GUARD, AI_IDLE, AI_PATROL, AI_STUNNED, ANIM_ATTACK,
    ANIM_DASH, ANIM_DEAD, ANIM_GUARD, ANIM_IDLE, ANIM_RUN, ANIM_WALK, AgentStore,
    DEFAULT_POPULATION, MacroEvent, MacroEventKind, SimTier,
};
pub use deck::{
    DECK_SIZE, OFFERINGS_PER_PAGE, OfferingDeck, OfferingSkill, PAGE_COUNT, PAGE_TITLES,
};
pub use kernels::{
    DT_60HZ_Q16, KernelBackend, active_backend, apply_damping_q14, filter_within_radius_sq,
    integrate_positions_q16, sum_kinetic_energy,
};
pub use sim::{
    ActiveBossInfo, BossTelegraphShape, CombatLogEntry, DamagePopupKind, DebrisChunk, DecalKind,
    FloorDecal, PlayerIntent, PlayerState, Projectile, ProjectileKind, RAGE_MAX_BPS, SimAudioEvent,
    SimAudioKind, SimBoat, SimBossTelegraph, SimDamagePopup, SimMetrics, SimSkillField,
    SimVfxEvent, SimVfxKind, SimWorld, SkillFieldKind,
};
