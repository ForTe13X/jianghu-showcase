//! Wave-22 (`W22-2`) — Deterministic Hidden Dungeons, Procedural Mazes, Underground Cities,
//! Ancient Ruins & Multi-Step Secret Entrance Discovery Reducer (`jianghu_sim`).
//!
//! 100% pure integer / fixed-point simulation module:
//! - ZERO `f32`/`f64`, ZERO `.sqrt()`, ZERO production `HashMap`/`HashSet`
//! - ZERO bytes added to the 100k `AgentStore` SoA arrays
//! - Strict non-spoiler progression per realm: `Hidden -> Clued -> Revealed -> Unsealed`
//! - Enforces exact multi-step puzzle ordering (`BaguaTrigramDial`, `WuXingBrazierSequence`,
//!   `HarmonicBellChimes`, `WeightedStelePlates`), resetting progress + emitting trap feedback on
//!   wrong inputs, and blocking premature entry until `Unsealed`
//! - Full deterministic `StateHash` + `serde` save/load round-trip parity!

use jianghu_core::hash::StateHasher;
use jianghu_world::{
    DiscoveryStage, SECRET_REALM_COUNT, SecretEntranceKind, SecretPuzzleKind, SecretRealmArchetype,
    SecretRealmId, SecretRealmLayout, WorldRegionId,
};
use serde::{Deserialize, Serialize};

/// Deterministic reducer intents routed strictly through `SimWorld::step(PlayerIntent)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SecretDungeonIntent {
    /// Inspect subtle environmental clue `clue_idx` (`0` or `1`) near hidden realm `realm` (`0..12`).
    /// Advances `Hidden -> Clued` (1st clue) and `Clued -> Revealed` (2nd clue).
    InspectSecretClue { realm: u8, clue_idx: u8 },
    /// Trigger one step of the multi-step puzzle mechanism gating concealed realm `realm` (`0..12`).
    /// Requires `DiscoveryStage::Revealed`; wrong step resets sequence & triggers minor trap feedback.
    TriggerSecretPuzzleStep { realm: u8, step_code: u8 },
    /// Enter an `Unsealed` secret realm (`0..12`), spawning inside `EntryVestibule`.
    EnterSecretRealm(u8),
    /// Traverse to an adjacent walkable chamber `room_idx` inside the active secret realm
    /// (strictly respects locked vs lever-unlocked shortcut corridors).
    StepSecretRealmRoom(u8),
    /// Pull shortcut lever `lever_idx` inside the active secret realm, opening the loop back to Entry.
    PullMazeShortcutLever(u8),
    /// Loot hidden treasure alcove `alcove_idx` inside the active secret realm (once per run).
    LootSecretAlcove(u8),
    /// Exit the currently active secret realm back to the saved overworld entrance location.
    ExitSecretRealm,
    /// Increment `run_index += 1` on an unsealed realm (while outside) to regenerate its PCG layout.
    ResetSecretRealmRun(u8),
}

/// Pure-integer UI/log tone tag returned by the reducer (zero floats in `secret_dungeons_sim.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretActionTone {
    Clue,
    Revealed,
    PuzzleStep,
    Unsealed,
    TrapWarning,
    Refused,
    Exploration,
    Loot,
}

/// Structured reducer result consumed by `SimWorld` to apply player pose, trap HP & loot rewards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretDungeonActionOutcome {
    pub accepted: bool,
    pub tone: SecretActionTone,
    pub log_zh: String,
    pub trap_damage_hp: i32,
    pub award_epic_loot: bool,
    pub award_copper_wen: u32,
    pub spawn_pose_mm: Option<(i32, i32, i32, u8, &'static str)>,
    pub exit_pose_mm: Option<(WorldRegionId, i32, i32, i32)>,
}

impl SecretDungeonActionOutcome {
    fn refused(msg: impl Into<String>) -> Self {
        Self {
            accepted: false,
            tone: SecretActionTone::Refused,
            log_zh: msg.into(),
            trap_damage_hp: 0,
            award_epic_loot: false,
            award_copper_wen: 0,
            spawn_pose_mm: None,
            exit_pose_mm: None,
        }
    }
}

/// Persistent per-realm discovery, puzzle & exploration state (12 fixed slots, zero heap maps).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretRealmProgress {
    pub realm: SecretRealmId,
    pub stage: DiscoveryStage,
    pub clues_inspected_mask: u8,
    pub puzzle_steps_completed: u8,
    pub puzzle_wrong_attempts: u16,
    pub trap_feedback_count: u16,
    pub run_index: u32,
    pub shortcut_levers_mask: u8,
    pub looted_alcoves_mask: u8,
    pub visited_rooms_mask: u32,
    pub sanctum_cleared_this_run: bool,
    pub clears: u32,
}

impl SecretRealmProgress {
    pub const fn new_hidden(realm: SecretRealmId) -> Self {
        Self {
            realm,
            stage: DiscoveryStage::Hidden,
            clues_inspected_mask: 0,
            puzzle_steps_completed: 0,
            puzzle_wrong_attempts: 0,
            trap_feedback_count: 0,
            run_index: 0,
            shortcut_levers_mask: 0,
            looted_alcoves_mask: 0,
            visited_rooms_mask: 0,
            sanctum_cleared_this_run: false,
            clears: 0,
        }
    }

    #[inline]
    pub const fn clues_found_count(self) -> u8 {
        (self.clues_inspected_mask & 0b11).count_ones() as u8
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.realm as u8)
            .u8(self.stage as u8)
            .u8(self.clues_inspected_mask)
            .u8(self.puzzle_steps_completed)
            .u32(u32::from(self.puzzle_wrong_attempts))
            .u32(u32::from(self.trap_feedback_count))
            .u32(self.run_index)
            .u8(self.shortcut_levers_mask)
            .u8(self.looted_alcoves_mask)
            .u32(self.visited_rooms_mask)
            .u8(u8::from(self.sanctum_cleared_this_run))
            .u32(self.clears);
    }
}

/// Read-only snapshot DTO exposed to Stage-2 `W22-6` 3D rendering & spoiler-free world map UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretDungeonSnapshot {
    pub realm: SecretRealmId,
    pub archetype: SecretRealmArchetype,
    pub entrance_kind: SecretEntranceKind,
    pub puzzle_kind: SecretPuzzleKind,
    pub region: WorldRegionId,
    pub name_zh: &'static str,
    pub subtitle_zh: &'static str,
    pub entrance_x_mm: i32,
    pub entrance_z_mm: i32,
    pub stage: DiscoveryStage,
    /// Strictly `false` while `Hidden` or `Clued`; `true` only once `Revealed` or `Unsealed`.
    pub visible_on_map: bool,
    /// `true` once at least one subtle clue has been inspected (`Clued`, `Revealed`, or `Unsealed`).
    pub clued_on_map: bool,
    pub clues_found: u8,
    pub clues_total: u8,
    pub puzzle_steps_completed: u8,
    pub puzzle_steps_total: u8,
    pub shortcut_levers_mask: u8,
    pub looted_alcoves_mask: u8,
    pub clears: u32,
    pub run_index: u32,
    pub is_active: bool,
}

/// Versioned deterministic save/load snapshot for `SecretDungeonsSimState`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretDungeonsSaveSnapshot {
    pub schema_version: u8,
    pub world_seed: u64,
    pub realms: Vec<SecretRealmProgress>,
    pub active_realm: Option<SecretRealmId>,
    pub active_room_idx: u8,
    pub active_floor_level: u8,
    pub return_region: WorldRegionId,
    pub return_x_mm: i32,
    pub return_z_mm: i32,
    pub return_elev_mm: i32,
    pub total_clues_inspected: u32,
    pub total_puzzles_solved: u32,
    pub total_wrong_puzzle_steps: u32,
    pub total_trap_triggers: u32,
    pub total_shortcuts_pulled: u32,
    pub total_alcoves_looted: u32,
    pub total_realms_cleared: u32,
    pub dirty: bool,
}

impl SecretDungeonsSaveSnapshot {
    const MAGIC: &'static [u8; 6] = b"JHSD01";

    /// Pure deterministic little-endian binary encoding for save/load round-trip parity.
    pub fn to_save_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(64 + self.realms.len() * 24);
        out.extend_from_slice(Self::MAGIC);
        out.push(self.schema_version);
        out.extend_from_slice(&self.world_seed.to_le_bytes());
        out.push(self.active_realm.map_or(255, |r| r as u8));
        out.push(self.active_room_idx);
        out.push(self.active_floor_level);
        out.push(self.return_region as u8);
        out.extend_from_slice(&self.return_x_mm.to_le_bytes());
        out.extend_from_slice(&self.return_z_mm.to_le_bytes());
        out.extend_from_slice(&self.return_elev_mm.to_le_bytes());
        out.extend_from_slice(&self.total_clues_inspected.to_le_bytes());
        out.extend_from_slice(&self.total_puzzles_solved.to_le_bytes());
        out.extend_from_slice(&self.total_wrong_puzzle_steps.to_le_bytes());
        out.extend_from_slice(&self.total_trap_triggers.to_le_bytes());
        out.extend_from_slice(&self.total_shortcuts_pulled.to_le_bytes());
        out.extend_from_slice(&self.total_alcoves_looted.to_le_bytes());
        out.extend_from_slice(&self.total_realms_cleared.to_le_bytes());
        out.push(u8::from(self.dirty));
        out.push(self.realms.len().min(SECRET_REALM_COUNT) as u8);
        for rp in self.realms.iter().take(SECRET_REALM_COUNT) {
            out.push(rp.realm as u8);
            out.push(rp.stage as u8);
            out.push(rp.clues_inspected_mask);
            out.push(rp.puzzle_steps_completed);
            out.extend_from_slice(&rp.puzzle_wrong_attempts.to_le_bytes());
            out.extend_from_slice(&rp.trap_feedback_count.to_le_bytes());
            out.extend_from_slice(&rp.run_index.to_le_bytes());
            out.push(rp.shortcut_levers_mask);
            out.push(rp.looted_alcoves_mask);
            out.extend_from_slice(&rp.visited_rooms_mask.to_le_bytes());
            out.push(u8::from(rp.sanctum_cleared_this_run));
            out.extend_from_slice(&rp.clears.to_le_bytes());
        }
        out
    }

    /// Decodes a snapshot produced by `to_save_bytes`, rejecting malformed or truncated buffers.
    pub fn from_save_bytes(raw: &[u8]) -> Option<Self> {
        fn take<'a>(buf: &'a [u8], pos: &mut usize, n: usize) -> Option<&'a [u8]> {
            let end = pos.checked_add(n)?;
            let slice = buf.get(*pos..end)?;
            *pos = end;
            Some(slice)
        }
        let mut cur = 0usize;
        let magic = take(raw, &mut cur, 6)?;
        if magic != Self::MAGIC {
            return None;
        }
        let read_u8 = |buf: &[u8], pos: &mut usize| -> Option<u8> { Some(take(buf, pos, 1)?[0]) };
        let read_u16 = |buf: &[u8], pos: &mut usize| -> Option<u16> {
            let s = take(buf, pos, 2)?;
            Some(u16::from_le_bytes([s[0], s[1]]))
        };
        let read_u32 = |buf: &[u8], pos: &mut usize| -> Option<u32> {
            let s = take(buf, pos, 4)?;
            Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        };
        let read_i32 = |buf: &[u8], pos: &mut usize| -> Option<i32> {
            let s = take(buf, pos, 4)?;
            Some(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        };
        let read_u64 = |buf: &[u8], pos: &mut usize| -> Option<u64> {
            let s = take(buf, pos, 8)?;
            Some(u64::from_le_bytes([
                s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
            ]))
        };

        let schema_version = read_u8(raw, &mut cur)?;
        if schema_version != 1 {
            return None;
        }
        let world_seed = read_u64(raw, &mut cur)?;
        let active_raw = read_u8(raw, &mut cur)?;
        let active_realm = if active_raw == 255 {
            None
        } else {
            Some(SecretRealmId::from_u8(active_raw)?)
        };
        let active_room_idx = read_u8(raw, &mut cur)?;
        let active_floor_level = read_u8(raw, &mut cur)?;
        let return_region = WorldRegionId::from_u8(read_u8(raw, &mut cur)?);
        let return_x_mm = read_i32(raw, &mut cur)?;
        let return_z_mm = read_i32(raw, &mut cur)?;
        let return_elev_mm = read_i32(raw, &mut cur)?;
        let total_clues_inspected = read_u32(raw, &mut cur)?;
        let total_puzzles_solved = read_u32(raw, &mut cur)?;
        let total_wrong_puzzle_steps = read_u32(raw, &mut cur)?;
        let total_trap_triggers = read_u32(raw, &mut cur)?;
        let total_shortcuts_pulled = read_u32(raw, &mut cur)?;
        let total_alcoves_looted = read_u32(raw, &mut cur)?;
        let total_realms_cleared = read_u32(raw, &mut cur)?;
        let dirty = read_u8(raw, &mut cur)? != 0;
        let count = usize::from(read_u8(raw, &mut cur)?);
        if count > SECRET_REALM_COUNT {
            return None;
        }
        let mut realms = Vec::with_capacity(count);
        for _ in 0..count {
            let realm = SecretRealmId::from_u8(read_u8(raw, &mut cur)?)?;
            let stage = DiscoveryStage::from_u8(read_u8(raw, &mut cur)?);
            let clues_inspected_mask = read_u8(raw, &mut cur)?;
            let puzzle_steps_completed = read_u8(raw, &mut cur)?;
            let puzzle_wrong_attempts = read_u16(raw, &mut cur)?;
            let trap_feedback_count = read_u16(raw, &mut cur)?;
            let run_index = read_u32(raw, &mut cur)?;
            let shortcut_levers_mask = read_u8(raw, &mut cur)?;
            let looted_alcoves_mask = read_u8(raw, &mut cur)?;
            let visited_rooms_mask = read_u32(raw, &mut cur)?;
            let sanctum_cleared_this_run = read_u8(raw, &mut cur)? != 0;
            let clears = read_u32(raw, &mut cur)?;
            realms.push(SecretRealmProgress {
                realm,
                stage,
                clues_inspected_mask,
                puzzle_steps_completed,
                puzzle_wrong_attempts,
                trap_feedback_count,
                run_index,
                shortcut_levers_mask,
                looted_alcoves_mask,
                visited_rooms_mask,
                sanctum_cleared_this_run,
                clears,
            });
        }
        if cur != raw.len() {
            return None;
        }
        Some(Self {
            schema_version,
            world_seed,
            realms,
            active_realm,
            active_room_idx,
            active_floor_level,
            return_region,
            return_x_mm,
            return_z_mm,
            return_elev_mm,
            total_clues_inspected,
            total_puzzles_solved,
            total_wrong_puzzle_steps,
            total_trap_triggers,
            total_shortcuts_pulled,
            total_alcoves_looted,
            total_realms_cleared,
            dirty,
        })
    }
}

/// Standalone compact `SimWorld` state managing all 12 hidden realms (`0` bytes on `AgentStore`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretDungeonsSimState {
    pub world_seed: u64,
    pub realms: [SecretRealmProgress; SECRET_REALM_COUNT],
    pub active_realm: Option<SecretRealmId>,
    pub active_room_idx: u8,
    pub active_floor_level: u8,
    pub return_region: WorldRegionId,
    pub return_x_mm: i32,
    pub return_z_mm: i32,
    pub return_elev_mm: i32,
    pub total_clues_inspected: u32,
    pub total_puzzles_solved: u32,
    pub total_wrong_puzzle_steps: u32,
    pub total_trap_triggers: u32,
    pub total_shortcuts_pulled: u32,
    pub total_alcoves_looted: u32,
    pub total_realms_cleared: u32,
    active_layout: Option<SecretRealmLayout>,
    dirty: bool,
}

impl SecretDungeonsSimState {
    pub fn new(world_seed: u64) -> Self {
        let realms =
            std::array::from_fn(|idx| SecretRealmProgress::new_hidden(SecretRealmId::ALL[idx]));
        Self {
            world_seed,
            realms,
            active_realm: None,
            active_room_idx: 0,
            active_floor_level: 0,
            return_region: WorldRegionId::QingheTown,
            return_x_mm: 0,
            return_z_mm: 0,
            return_elev_mm: 0,
            total_clues_inspected: 0,
            total_puzzles_solved: 0,
            total_wrong_puzzle_steps: 0,
            total_trap_triggers: 0,
            total_shortcuts_pulled: 0,
            total_alcoves_looted: 0,
            total_realms_cleared: 0,
            active_layout: None,
            dirty: false,
        }
    }

    #[inline]
    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    #[inline]
    pub const fn is_inside(&self) -> bool {
        self.active_realm.is_some()
    }

    #[inline]
    pub fn progress(&self, realm: SecretRealmId) -> &SecretRealmProgress {
        &self.realms[realm.index()]
    }

    /// Strict non-spoiler world-map visibility gate:
    /// `Hidden` and `Clued` realms are NEVER revealed on the main world map;
    /// returns `true` only once all environmental clues expose the entrance (`Revealed`/`Unsealed`).
    #[inline]
    pub fn is_realm_visible_on_map(&self, realm: SecretRealmId) -> bool {
        matches!(
            self.realms[realm.index()].stage,
            DiscoveryStage::Revealed | DiscoveryStage::Unsealed
        )
    }

    /// Returns `true` once at least 1 subtle environmental clue has been inspected (`Clued`+).
    #[inline]
    pub fn is_realm_clued_on_map(&self, realm: SecretRealmId) -> bool {
        self.realms[realm.index()].stage >= DiscoveryStage::Clued
    }

    /// Read-only cached layout for the currently active secret realm (ready for 3D rendering).
    #[inline]
    pub fn active_layout(&self) -> Option<&SecretRealmLayout> {
        self.active_layout.as_ref()
    }

    /// Exports read-only snapshot cards for all 12 hidden realms.
    pub fn snapshots(&self) -> [SecretDungeonSnapshot; SECRET_REALM_COUNT] {
        std::array::from_fn(|i| {
            let p = self.realms[i];
            let spec = p.realm.spec();
            SecretDungeonSnapshot {
                realm: p.realm,
                archetype: spec.archetype,
                entrance_kind: spec.entrance_kind,
                puzzle_kind: spec.puzzle_kind,
                region: spec.region,
                name_zh: spec.name_zh,
                subtitle_zh: spec.subtitle_zh,
                entrance_x_mm: spec.entrance_x_mm,
                entrance_z_mm: spec.entrance_z_mm,
                stage: p.stage,
                visible_on_map: self.is_realm_visible_on_map(p.realm),
                clued_on_map: self.is_realm_clued_on_map(p.realm),
                clues_found: p.clues_found_count(),
                clues_total: 2,
                puzzle_steps_completed: p.puzzle_steps_completed,
                puzzle_steps_total: spec.puzzle_step_count,
                shortcut_levers_mask: p.shortcut_levers_mask,
                looted_alcoves_mask: p.looted_alcoves_mask,
                clears: p.clears,
                run_index: p.run_index,
                is_active: self.active_realm == Some(p.realm),
            }
        })
    }

    /// Clears active subterranean state cleanly when fast-traveling to another overworld region.
    pub fn leave_active_realm_on_travel(&mut self) {
        if self.active_realm.is_some() {
            self.active_realm = None;
            self.active_room_idx = 0;
            self.active_floor_level = 0;
            self.active_layout = None;
            self.dirty = true;
        }
    }

    /// Updates live active room & visited bitmask when the player physically walks inside a realm.
    pub fn sync_walk_room(&mut self, room_idx: u8, floor_level: u8) {
        if let Some(realm) = self.active_realm {
            self.active_room_idx = room_idx;
            self.active_floor_level = floor_level;
            let p = &mut self.realms[realm.index()];
            p.visited_rooms_mask |= 1u32 << u32::from(room_idx.min(31));
            self.dirty = true;
        }
    }

    /// Applies one deterministic `SecretDungeonIntent` reducer action.
    pub fn apply_intent(
        &mut self,
        intent: SecretDungeonIntent,
        cur_region: WorldRegionId,
        player_x_mm: i32,
        player_z_mm: i32,
        player_elev_mm: i32,
    ) -> SecretDungeonActionOutcome {
        match intent {
            SecretDungeonIntent::InspectSecretClue { realm, clue_idx } => {
                let Some(rid) = SecretRealmId::from_u8(realm) else {
                    return SecretDungeonActionOutcome::refused("【秘境线索】未知秘境编号。");
                };
                if clue_idx >= 2 {
                    return SecretDungeonActionOutcome::refused("【秘境线索】无效线索编号。");
                }
                let spec = rid.spec();
                let bit = 1u8 << clue_idx;
                let p = &mut self.realms[rid.index()];
                if (p.clues_inspected_mask & bit) != 0 {
                    return SecretDungeonActionOutcome {
                        accepted: true,
                        tone: SecretActionTone::Clue,
                        log_zh: format!(
                            "【已勘线索 · {}】{}",
                            spec.clues[usize::from(clue_idx)].label_zh,
                            spec.clues[usize::from(clue_idx)].clue_text_zh
                        ),
                        trap_damage_hp: 0,
                        award_epic_loot: false,
                        award_copper_wen: 0,
                        spawn_pose_mm: None,
                        exit_pose_mm: None,
                    };
                }
                p.clues_inspected_mask |= bit;
                let count = p.clues_found_count();
                let prev_stage = p.stage;
                if count >= 2 && p.stage < DiscoveryStage::Revealed {
                    p.stage = DiscoveryStage::Revealed;
                } else if count >= 1 && p.stage < DiscoveryStage::Clued {
                    p.stage = DiscoveryStage::Clued;
                }
                let new_stage = p.stage;
                self.total_clues_inspected = self.total_clues_inspected.saturating_add(1);
                self.dirty = true;
                let clue = spec.clues[usize::from(clue_idx)];
                let (tone, msg) = if new_stage == DiscoveryStage::Revealed
                    && prev_stage < DiscoveryStage::Revealed
                {
                    (
                        SecretActionTone::Revealed,
                        format!(
                            "【秘境机关显露 · {}】勘破「{}」({}/2)——{} 入口暗锁已显，须解「{}」方可开启！",
                            spec.name_zh,
                            clue.label_zh,
                            count,
                            spec.entrance_kind.label_zh(),
                            spec.puzzle_kind.label_zh()
                        ),
                    )
                } else {
                    (
                        SecretActionTone::Clue,
                        format!(
                            "【初得异象 · {}】({}/2) {}",
                            clue.label_zh, count, clue.clue_text_zh
                        ),
                    )
                };
                SecretDungeonActionOutcome {
                    accepted: true,
                    tone,
                    log_zh: msg,
                    trap_damage_hp: 0,
                    award_epic_loot: false,
                    award_copper_wen: 0,
                    spawn_pose_mm: None,
                    exit_pose_mm: None,
                }
            }
            SecretDungeonIntent::TriggerSecretPuzzleStep { realm, step_code } => {
                let Some(rid) = SecretRealmId::from_u8(realm) else {
                    return SecretDungeonActionOutcome::refused("【秘门机关】未知秘境编号。");
                };
                let spec = rid.spec();
                let p = &mut self.realms[rid.index()];
                if p.stage < DiscoveryStage::Revealed {
                    return SecretDungeonActionOutcome::refused(format!(
                        "【秘门未显】{} 尚隐于暗处，须先查探四周两处环境线索。",
                        spec.entrance_kind.label_zh()
                    ));
                }
                if p.stage == DiscoveryStage::Unsealed {
                    return SecretDungeonActionOutcome {
                        accepted: true,
                        tone: SecretActionTone::Unsealed,
                        log_zh: format!(
                            "【秘门已启】{} 入口已经洞开，随时可以潜入！",
                            spec.name_zh
                        ),
                        trap_damage_hp: 0,
                        award_epic_loot: false,
                        award_copper_wen: 0,
                        spawn_pose_mm: None,
                        exit_pose_mm: None,
                    };
                }
                self.dirty = true;
                let expected = spec.expected_puzzle_step(p.puzzle_steps_completed);
                if expected == Some(step_code) {
                    p.puzzle_steps_completed = p.puzzle_steps_completed.saturating_add(1);
                    let done = p.puzzle_steps_completed;
                    let total = spec.puzzle_step_count;
                    if done >= total {
                        p.stage = DiscoveryStage::Unsealed;
                        self.total_puzzles_solved = self.total_puzzles_solved.saturating_add(1);
                        SecretDungeonActionOutcome {
                            accepted: true,
                            tone: SecretActionTone::Unsealed,
                            log_zh: format!(
                                "【秘境洞开 · {}】「{}」{}/{} 步机括齐鸣，{} 轰然开启！",
                                spec.name_zh,
                                spec.puzzle_kind.label_zh(),
                                done,
                                total,
                                spec.entrance_kind.label_zh()
                            ),
                            trap_damage_hp: 0,
                            award_epic_loot: false,
                            award_copper_wen: 120,
                            spawn_pose_mm: None,
                            exit_pose_mm: None,
                        }
                    } else {
                        SecretDungeonActionOutcome {
                            accepted: true,
                            tone: SecretActionTone::PuzzleStep,
                            log_zh: format!(
                                "【机关合拍 · {}】「{}」步进 {}/{}（{} 应声入榫）",
                                spec.puzzle_kind.label_zh(),
                                spec.name_zh,
                                done,
                                total,
                                spec.puzzle_kind.step_label_zh(step_code)
                            ),
                            trap_damage_hp: 0,
                            award_epic_loot: false,
                            award_copper_wen: 0,
                            spawn_pose_mm: None,
                            exit_pose_mm: None,
                        }
                    }
                } else {
                    p.puzzle_steps_completed = 0;
                    p.puzzle_wrong_attempts = p.puzzle_wrong_attempts.saturating_add(1);
                    p.trap_feedback_count = p.trap_feedback_count.saturating_add(1);
                    self.total_wrong_puzzle_steps = self.total_wrong_puzzle_steps.saturating_add(1);
                    self.total_trap_triggers = self.total_trap_triggers.saturating_add(1);
                    SecretDungeonActionOutcome {
                        accepted: false,
                        tone: SecretActionTone::TrapWarning,
                        log_zh: format!(
                            "【机关错序 · 暗器反噬】{}「{}」次序有误（误触 {}），机括复位并喷出暗劲！",
                            spec.name_zh,
                            spec.puzzle_kind.label_zh(),
                            spec.puzzle_kind.step_label_zh(step_code)
                        ),
                        trap_damage_hp: 18,
                        award_epic_loot: false,
                        award_copper_wen: 0,
                        spawn_pose_mm: None,
                        exit_pose_mm: None,
                    }
                }
            }
            SecretDungeonIntent::EnterSecretRealm(realm) => {
                let Some(rid) = SecretRealmId::from_u8(realm) else {
                    return SecretDungeonActionOutcome::refused("【潜入秘境】未知秘境编号。");
                };
                let spec = rid.spec();
                let run_index = {
                    let p = &self.realms[rid.index()];
                    if p.stage != DiscoveryStage::Unsealed {
                        return SecretDungeonActionOutcome::refused(format!(
                            "【秘门尚封】{} 当前进度「{}」，须先勘破线索并解开「{}」！",
                            spec.name_zh,
                            p.stage.label_zh(),
                            spec.puzzle_kind.label_zh()
                        ));
                    }
                    p.run_index
                };
                let layout = SecretRealmLayout::generate(self.world_seed, rid, run_index);
                let entry_idx = layout.entry_room_idx;
                let entry_room = layout.rooms[usize::from(entry_idx)];
                let (sx, sy, sz) = entry_room.center_mm();
                self.return_region = cur_region;
                self.return_x_mm = player_x_mm;
                self.return_z_mm = player_z_mm;
                self.return_elev_mm = player_elev_mm;
                self.active_realm = Some(rid);
                self.active_room_idx = entry_idx;
                self.active_floor_level = entry_room.floor_level;
                self.realms[rid.index()].visited_rooms_mask |= 1u32 << u32::from(entry_idx.min(31));
                let room_count = layout.rooms.len();
                self.active_layout = Some(layout);
                self.dirty = true;
                SecretDungeonActionOutcome {
                    accepted: true,
                    tone: SecretActionTone::Exploration,
                    log_zh: format!(
                        "【踏入{}】{}（{} · 共 {} 间秘室 · 第 {} 轮）",
                        spec.archetype.label_zh(),
                        spec.name_zh,
                        spec.subtitle_zh,
                        room_count,
                        run_index + 1
                    ),
                    trap_damage_hp: 0,
                    award_epic_loot: false,
                    award_copper_wen: 0,
                    spawn_pose_mm: Some((
                        sx,
                        sy,
                        sz,
                        entry_room.floor_level,
                        entry_room.role.label_zh(),
                    )),
                    exit_pose_mm: None,
                }
            }
            SecretDungeonIntent::StepSecretRealmRoom(target_room_idx) => {
                let Some(rid) = self.active_realm else {
                    return SecretDungeonActionOutcome::refused(
                        "【秘境探索】当前未身处隐秘地宫之内。",
                    );
                };
                let Some(layout) = self.active_layout.as_ref() else {
                    return SecretDungeonActionOutcome::refused("【秘境探索】秘境布局未初始化。");
                };
                let mask = self.realms[rid.index()].shortcut_levers_mask;
                let adj = layout.adjacent_rooms(self.active_room_idx, mask);
                if !adj.contains(&target_room_idx) {
                    return SecretDungeonActionOutcome::refused(
                        "【通路受阻】目标秘室未与当前房间直接相连，或须先拉动捷径铁掣！",
                    );
                }
                let Some(target_room) = layout.rooms.get(usize::from(target_room_idx)).copied()
                else {
                    return SecretDungeonActionOutcome::refused("【秘境探索】无效秘室编号。");
                };
                let is_sanctum = target_room_idx == layout.boss_sanctum_idx;
                let (rx, ry, rz) = target_room.center_mm();
                self.active_room_idx = target_room_idx;
                self.active_floor_level = target_room.floor_level;
                let p = &mut self.realms[rid.index()];
                p.visited_rooms_mask |= 1u32 << u32::from(target_room_idx.min(31));
                let mut newly_cleared = false;
                if is_sanctum && !p.sanctum_cleared_this_run {
                    p.sanctum_cleared_this_run = true;
                    p.clears = p.clears.saturating_add(1);
                    self.total_realms_cleared = self.total_realms_cleared.saturating_add(1);
                    newly_cleared = true;
                }
                self.dirty = true;
                let spec = rid.spec();
                SecretDungeonActionOutcome {
                    accepted: true,
                    tone: if newly_cleared {
                        SecretActionTone::Loot
                    } else {
                        SecretActionTone::Exploration
                    },
                    log_zh: if newly_cleared {
                        format!(
                            "【破阵登殿 · {}】闯入深处秘殿，击败「{}」夺得秘境勋赏！",
                            spec.name_zh, spec.sanctum_guardian_zh
                        )
                    } else {
                        format!(
                            "【秘境深入】步入 #{} 室 · {}（B{}层）",
                            target_room_idx,
                            target_room.role.label_zh(),
                            target_room.floor_level + 1
                        )
                    },
                    trap_damage_hp: 0,
                    award_epic_loot: newly_cleared,
                    award_copper_wen: if newly_cleared { 480 } else { 0 },
                    spawn_pose_mm: Some((
                        rx,
                        ry,
                        rz,
                        target_room.floor_level,
                        target_room.role.label_zh(),
                    )),
                    exit_pose_mm: None,
                }
            }
            SecretDungeonIntent::PullMazeShortcutLever(lever_idx) => {
                let Some(rid) = self.active_realm else {
                    return SecretDungeonActionOutcome::refused("【捷径机括】当前未在秘境之中。");
                };
                let Some(lever) = self
                    .active_layout
                    .as_ref()
                    .and_then(|l| l.shortcut_levers.get(usize::from(lever_idx)).copied())
                else {
                    return SecretDungeonActionOutcome::refused("【捷径机括】未发现对应铁掣。");
                };
                let bit = 1u8 << (lever_idx & 7);
                let p = &mut self.realms[rid.index()];
                if (p.shortcut_levers_mask & bit) != 0 {
                    return SecretDungeonActionOutcome {
                        accepted: true,
                        tone: SecretActionTone::Exploration,
                        log_zh: format!("【捷径已通】「{}」暗门已经大开。", lever.label_zh),
                        trap_damage_hp: 0,
                        award_epic_loot: false,
                        award_copper_wen: 0,
                        spawn_pose_mm: None,
                        exit_pose_mm: None,
                    };
                }
                p.shortcut_levers_mask |= bit;
                self.total_shortcuts_pulled = self.total_shortcuts_pulled.saturating_add(1);
                self.dirty = true;
                SecretDungeonActionOutcome {
                    accepted: true,
                    tone: SecretActionTone::Unsealed,
                    log_zh: format!(
                        "【捷径贯通】拉动「{}」，直通秘门玄关的暗门轰然升起！",
                        lever.label_zh
                    ),
                    trap_damage_hp: 0,
                    award_epic_loot: false,
                    award_copper_wen: 0,
                    spawn_pose_mm: None,
                    exit_pose_mm: None,
                }
            }
            SecretDungeonIntent::LootSecretAlcove(alcove_idx) => {
                let Some(rid) = self.active_realm else {
                    return SecretDungeonActionOutcome::refused("【秘境藏珍】当前未在秘境之中。");
                };
                let Some(alcove) = self
                    .active_layout
                    .as_ref()
                    .and_then(|l| l.alcoves.get(usize::from(alcove_idx)).copied())
                else {
                    return SecretDungeonActionOutcome::refused("【秘境藏珍】未找到对应藏珍窟。");
                };
                let bit = 1u8 << (alcove_idx & 7);
                let p = &mut self.realms[rid.index()];
                if (p.looted_alcoves_mask & bit) != 0 {
                    return SecretDungeonActionOutcome::refused(format!(
                        "【秘匣已空】「{}」本轮已被取空。",
                        alcove.label_zh
                    ));
                }
                p.looted_alcoves_mask |= bit;
                self.total_alcoves_looted = self.total_alcoves_looted.saturating_add(1);
                self.dirty = true;
                let spec = rid.spec();
                let wen = if alcove.is_epic_reliquary { 360 } else { 180 };
                SecretDungeonActionOutcome {
                    accepted: true,
                    tone: SecretActionTone::Loot,
                    log_zh: format!(
                        "【秘窟得宝】开启「{}」，获 {} 纹铜及遗珍「{}」！",
                        alcove.label_zh, wen, spec.relic_name_zh
                    ),
                    trap_damage_hp: 0,
                    award_epic_loot: alcove.is_epic_reliquary,
                    award_copper_wen: wen,
                    spawn_pose_mm: None,
                    exit_pose_mm: None,
                }
            }
            SecretDungeonIntent::ExitSecretRealm => {
                let Some(rid) = self.active_realm.take() else {
                    return SecretDungeonActionOutcome::refused("【重返地面】当前未身处秘境之中。");
                };
                self.active_layout = None;
                self.active_room_idx = 0;
                self.active_floor_level = 0;
                self.dirty = true;
                let spec = rid.spec();
                SecretDungeonActionOutcome {
                    accepted: true,
                    tone: SecretActionTone::Exploration,
                    log_zh: format!(
                        "【重返人间】沿「{}」暗道离开 {}。",
                        spec.entrance_kind.label_zh(),
                        spec.name_zh
                    ),
                    trap_damage_hp: 0,
                    award_epic_loot: false,
                    award_copper_wen: 0,
                    spawn_pose_mm: None,
                    exit_pose_mm: Some((
                        self.return_region,
                        self.return_x_mm,
                        self.return_z_mm,
                        self.return_elev_mm,
                    )),
                }
            }
            SecretDungeonIntent::ResetSecretRealmRun(realm) => {
                let Some(rid) = SecretRealmId::from_u8(realm) else {
                    return SecretDungeonActionOutcome::refused("【重置秘境】未知秘境编号。");
                };
                if self.active_realm == Some(rid) {
                    return SecretDungeonActionOutcome::refused(
                        "【重置秘境】请先退出秘境再重置地宫迷阵。",
                    );
                }
                let p = &mut self.realms[rid.index()];
                if p.stage != DiscoveryStage::Unsealed {
                    return SecretDungeonActionOutcome::refused("【重置秘境】该秘境尚未解封。");
                }
                p.run_index = p.run_index.saturating_add(1);
                p.shortcut_levers_mask = 0;
                p.looted_alcoves_mask = 0;
                p.visited_rooms_mask = 0;
                p.sanctum_cleared_this_run = false;
                let next_run = p.run_index + 1;
                self.dirty = true;
                SecretDungeonActionOutcome {
                    accepted: true,
                    tone: SecretActionTone::Exploration,
                    log_zh: format!(
                        "【秘境重构】{} 奇门阵法已重排至第 {} 轮！",
                        rid.spec().name_zh,
                        next_run
                    ),
                    trap_damage_hp: 0,
                    award_epic_loot: false,
                    award_copper_wen: 0,
                    spawn_pose_mm: None,
                    exit_pose_mm: None,
                }
            }
        }
    }

    /// Exports a versioned deterministic snapshot suitable for JSON/binary save files.
    pub fn to_save_snapshot(&self) -> SecretDungeonsSaveSnapshot {
        SecretDungeonsSaveSnapshot {
            schema_version: 1,
            world_seed: self.world_seed,
            realms: self.realms.to_vec(),
            active_realm: self.active_realm,
            active_room_idx: self.active_room_idx,
            active_floor_level: self.active_floor_level,
            return_region: self.return_region,
            return_x_mm: self.return_x_mm,
            return_z_mm: self.return_z_mm,
            return_elev_mm: self.return_elev_mm,
            total_clues_inspected: self.total_clues_inspected,
            total_puzzles_solved: self.total_puzzles_solved,
            total_wrong_puzzle_steps: self.total_wrong_puzzle_steps,
            total_trap_triggers: self.total_trap_triggers,
            total_shortcuts_pulled: self.total_shortcuts_pulled,
            total_alcoves_looted: self.total_alcoves_looted,
            total_realms_cleared: self.total_realms_cleared,
            dirty: self.dirty,
        }
    }

    /// Restores full state from a saved snapshot and deterministically rebuilds `active_layout`.
    pub fn from_save_snapshot(snap: &SecretDungeonsSaveSnapshot) -> Self {
        let mut st = Self::new(snap.world_seed);
        for rp in &snap.realms {
            st.realms[rp.realm.index()] = *rp;
        }
        st.active_realm = snap.active_realm;
        st.active_room_idx = snap.active_room_idx;
        st.active_floor_level = snap.active_floor_level;
        st.return_region = snap.return_region;
        st.return_x_mm = snap.return_x_mm;
        st.return_z_mm = snap.return_z_mm;
        st.return_elev_mm = snap.return_elev_mm;
        st.total_clues_inspected = snap.total_clues_inspected;
        st.total_puzzles_solved = snap.total_puzzles_solved;
        st.total_wrong_puzzle_steps = snap.total_wrong_puzzle_steps;
        st.total_trap_triggers = snap.total_trap_triggers;
        st.total_shortcuts_pulled = snap.total_shortcuts_pulled;
        st.total_alcoves_looted = snap.total_alcoves_looted;
        st.total_realms_cleared = snap.total_realms_cleared;
        st.dirty = snap.dirty;
        if let Some(rid) = st.active_realm {
            let run_idx = st.realms[rid.index()].run_index;
            st.active_layout = Some(SecretRealmLayout::generate(st.world_seed, rid, run_idx));
        }
        st
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.bytes(b"jianghu.w22.secret_dungeons.v1")
            .u64(self.world_seed)
            .u8(self.active_realm.map_or(255, |r| r as u8))
            .u8(self.active_room_idx)
            .u8(self.active_floor_level)
            .u8(self.return_region as u8)
            .i32(self.return_x_mm)
            .i32(self.return_z_mm)
            .i32(self.return_elev_mm)
            .u32(self.total_clues_inspected)
            .u32(self.total_puzzles_solved)
            .u32(self.total_wrong_puzzle_steps)
            .u32(self.total_trap_triggers)
            .u32(self.total_shortcuts_pulled)
            .u32(self.total_alcoves_looted)
            .u32(self.total_realms_cleared);
        for rp in &self.realms {
            rp.hash_into(h);
        }
    }
}
