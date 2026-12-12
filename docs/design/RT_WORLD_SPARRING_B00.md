# B00: Qinghe sparring consumer and realtime boundary

Source audited: `6882a263ba2de664cfe9c3abc8631a857d9df279` in the `godot/` project. This is a consumer map and a decision record for the next implementation, not evidence that the realtime world route exists. The proposed bundle diagrams OP-B01 and OP-T01 are design references, not runtime assets.

## Actual player entry

The Qinghe Town control **与校场对手切磋** calls `qinghe_town.gd::_on_rival`, which emits a payload-free `rival_requested` only while the live outdoor rival is within 58 logical pixels. `SkeletonMain._on_rival_requested` rechecks the active Town instance, canonical tile and state, local context, and `can_act` before calling `_enter_world_battle(MENU_ENCOUNTER, BATTLE_ROLE_RIVAL)`. That path assembles the current player and equipment once, but `battle_context` immediately calls legacy `BattleSim.resolve`; `_commit_rival_battle` saves the resulting HP, record, and next seed before showing the legacy report. It grants no spoils. This is a real voluntary sparring consumer, but it is not an incremental realtime battle.

The distinct **disturb** control emits `disturb_requested`. `SkeletonMain._on_qinghe_disturb_requested` rebuilds and commits the authored `crime.assault` transaction. Resident assault and pursuit also have separate routes. The new realtime sparring adapter may take over only the voluntary `rival_requested` route. Renaming or intercepting the violent action would change crime semantics.

| Area | Exists | Gap or unverified fact |
|---|---|---|
| World identity and equipment | `SkeletonGameState.player`, inventory, build unlock checks, and `SkeletonWorldEncounter.assemble` supply current HP/loadout and one equipment projection. | RT has no reviewed mapping for every world martial art, passive, status, or speed/evasion field. No world build is yet certified as an RT build. |
| World persistence | `SaveManager` writes a strict three-key version-7 envelope and `SkeletonMain` owns the save slot and RNG cursor snapshot. | `SkeletonGameState` has no pending battle, attempt, checkpoint, or settlement receipt fields. The old rival path pre-resolves and saves a future result. |
| RT rules and restart | `RtBattleFactory.begin`, `RtBattleStep.step`, and typed `RtSnapshotCodec` `rtcp1:` checkpoint capture/restore exist. | No world caller invokes `RtBattleSession.configure_pending_entry`, `export_checkpoint`, or `present_settlement_receipt`; no same-save cold-resume route is verified. The session forces `rt.scenario.qinghe_sparring` for pending entry and identifies the hero only in manual mode. |
| Terminal boundary | `RtBattleStep.step` can drain already released projectiles after terminal is set. | `RtBattleSession._physics_process` stops immediately when `terminal_result` is nonempty. The world outcome must wait for a defined stable boundary; this is not currently reconciled. |
| Existing rival result | The legacy voluntary route records HP and battle result, no loot or crime. | Generic `record.defeated` also gates the separate disturb action. A consensual win can therefore affect that violent option; RT sparring needs its own record meaning. Save failure, duplicate callback, and changed-world revision need RT transaction tests. |

## Decisions for the new voluntary route

- **D-01, consequence:** A sparring down is a battle loss, never a world death, robbery, or assault. Preserve actual HP loss and any existing injury/scar rule only when disclosed on the confirmation screen; there is no new loot reward. A surrender ends and settles the current attempt under the same rule. Record sparring wins/losses separately from the death-sensitive `record.defeated` meaning, so consensual practice does not silently close the disturb route. The exact injury projection needs a focused B05 test before activation.
- **D-02, build support:** Start with an explicit, validated subset of real unlocked martial arts and equipped items. Show current HP/Qi and every unsupported item before confirmation; reject unsupported configurations. Never substitute the Causeway or `loader_smoke` deck. A canonical setup snapshot and `mapping_version` get a separate `setup_hash`; the static loader `content_hash` remains unchanged.
- **D-03, recovery:** `SkeletonMain` remains the sole world/save writer. Publish world plus pending attempt in one save before mounting RT, keep checkpoint updates on legal boundaries, and cold-resume the same battle identity and RNG state. A failed save keeps the prior valid image and the scene in a recoverable paused state. Terminal world delta, RNG cursors, receipt, and pending clear publish as one image; repeated matching callbacks return the same receipt.

## Minimal adapter seam for B01–B03

Input is a validated read-only world snapshot, live voluntary Town context, current inventory/item definitions, validated RT content, and requested control mode. Preparation either returns structured reasons that block confirmation or a detached setup containing mapped participant identity, current resources, equipment projection, legal deck/scenario references, static content pins, mapping version, and setup hash. It never writes the world or allocates a new attempt. `SkeletonMain` allocates a stable attempt and seed when the player confirms, saves pending through `SaveManager`, then injects that frozen setup and checkpoint sink into one hosted `RtBattleSession`. RT emits checkpoints and a stable terminal outcome; Main alone commits and returns a receipt. These names describe responsibilities, not implemented public methods.

Next implementation card: B01 must establish and test at least two *actual* supported world builds before B02 can enable the button. The current RT fixture does not supply those mappings. B02 then adds the versioned pending shape and start transaction; B03 hosts the scene. AC-06 is source-traced here; AC-07 is a source map. Neither is yet an ordinary-input integration pass.

## Reference observations for the later playable route

The supplied EXE6 clip shows three useful combat reads in the sampled frames: chip selection with a visible player grid at 00:20, opposing grids with an active attack telegraph at 00:45, and a projectile/damage exchange at 01:15. Its early clip could be sampled; later frames failed H.264 decoding, so no conclusion is drawn about the rest of the match. The map references show wooded trails with canopy/fog-of-war layers in Tales of Kathay (00:40–01:10), village paths and frontage in Wandering Sword (00:10–01:10), and constrained night visibility in Stoneshard (01:00). These are presentation cues to evaluate against the Jianghu maps, not assets to copy.

The One Page Design Philosophy video samples show system relationships and a compact concept sheet around 32:00–47:00. Keep the sparring one-page focused on ownership, persistence, and choice; it should not be mistaken for executable code or runtime evidence.
