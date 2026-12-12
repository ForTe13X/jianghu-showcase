# ADR-0043 — rich equipment, martial builds and independently resolved RT source

Date: 2026-10-15. Status: accepted engineering/content direction; implementation in progress.

## Why

Multi-part equipment, sets/affixes, mindlaws, meridians, techniques and editable decks are core gameplay. A richer screen must expose real ownership and executable build differences. The first sixteen positions and two authored routes are a starting roster, not product limits. Realtime ACT, controller direction/focus, ordered prepared cards and Jianghu art remain the experience authority.

## Compatibility and canonical ownership

- Envelope14 adds a v13→v14 identity step. Historical `new_game`/migration defaults, root4, InventoryV1, Town child1/2 and D01v1/v2 payloads remain readable without normalization. Loading never allocates equipment or changes a pending battle.
- Root4 gains an explicitly conditional `martial_build` child: absent with InventoryV1, required with InventoryV2. Existing worlds adopt this pair only outside a pending battle, through one reducer candidate followed by disk CAS. Fresh production `new_hex_game` now constructs the pair during initialization; Main saves the complete new world before publishing it. Historical `new_game`, defaults, loaded worlds and pending attempts retain their original variant. This is an explicit root4 child-union expansion under envelope14, not an assertion that v13 writers emitted it. The v13→v14 consumer rejects future InventoryV2/child claims in an old envelope. The coordinated live integration is under runtime and visual verification; initialization alone is not acceptance of that journey.
- Historical active attempts retain their original source, world-revision hash, RNG/checkpoint and exactly-once settlement path. Adoption follows old settlement. No new RNG stream, reseed or rewards from presentation are introduced.
- Instance ownership/equipped assignment belongs only to the loot inventory; progression/configuration/templates belong to the martial child. Persistent base player stats stay unaugmented. The integration resolver derives effects once for preview, admission and cold reconstruction. UI sends ID selections, never stats, effects, prices, deltas or learned flags.

## InventoryV2 and source catalog

`LtInventoryV2` has exactly `schema_version:2, stack_counts, seen_equipment_ids, instances, equipped, learned_skills, next_instance_seq`. Stacks contain non-equipment counts including old zero tombstones. Instances are currently owned equipment; the seen sorted set preserves equipment zero/history identities. No parallel equipment count is persisted.

An instance ID is `equip.player.i` plus nineteen zero-padded decimal digits, allocated monotonically in the owning candidate. Its exact record is `{definition_id,definition_hash,resolved_affixes,origin}`; origin is `{kind,source_id,transaction_id,ordinal}`. Definition hashes bind semantic source serialization. Each fixed affix snapshot has exactly `{id,definition_hash,stat_mods,skill_mods,value_delta}` and is rederived against the actual authored catalog. Inspection/load/battle entry do not reroll it.

Slot order is `main_hand,off_hand,armor,accessory,trinket,head,wrist,gloves,belt,feet,cloak,neck,ring_left,ring_right,talisman_left,talisman_right`. The first five retain their old meanings. Same instance cannot occupy two slots; rings/talismans use distinct instances and explicit compatible slots. No implied two-hand or costume-layer support. Unique set parts count once even with duplicate copies.

Keep `LtItemDef` schema1 and its source bytes/to_dict unchanged. Add a separate `LtRichItemDef` schema2 and `LtRichBuildCatalog` under loot_lab, with explicit common descriptor access for old and new definitions. Catalog owns new gear/manual definitions, fixed affixes, set thresholds and market offer allowlist; it does not import combat. New manual `learning` recipes identify `skill`, `mindlaw` or `meridian_graph` unlocks; old/new manuals are nonconsuming study with actual ownership proof. Only skill unlocks enter inventory.learned_skills. New martial catalogs belong to the integration/build domain.

Pure public plans are `LtInventoryLedgerV2.plan_adopt`, `plan_grant`, `plan_equip`, `plan_unequip`, `plan_replace_equipped`, `plan_take_stack`, `plan_transfer_out`, `plan_learn_skill`. Success is exactly `{ok:true,schema_version:1,changed,pre_inventory_hash,inventory_after,receipt,diagnostic:""}`; failure `{ok:false,schema_version:1,diagnostic}`. Inputs remain unchanged. `LtEquipmentResolver.resolve` returns `{ok,stat_mods,grant_status_ids,skill_mods,passive_reactions,set_rows,source_rows,diagnostic}` from all worn instances. Static skill modifiers use source skill IDs and signed `shield_amount/startup_ticks/recovery_ticks`; unknown modifiers reject.

Adoption sorts definition IDs then allocates copies deterministically, preserves stack quantities/learned order, and chooses the first compatible copy for each old worn slot. Source uncertainty/overallocated worn references refuse. Admission bounds are 4096 owned instances, 4096 stack definitions, 16 fixed affixes per instance and bounded strings/arrays; these are processing limits with explicit refusal, not content ambition caps. An old huge legal count is preserved in its old save and never truncated or expanded indefinitely.

## Martial child and templates

`martial_build` schema1 has exactly `schema_version,unlocked_mindlaws,unlocked_meridians,current,profiles,next_profile_seq,current_profile_id`.

- Unlock lists hold acquired IDs in insertion order without duplicates. Baseline four Chen Yu techniques and Tiebushan are derived explicit baseline entitlements, not fabricated learning history. Inventory learned_skills remains the sole acquired technique ledger.
- `current` is exactly `{main_mindlaw_id,sub_mindlaw_id,meridian_node_ids,deck_id,cards}`. Gear remains in inventory.equipped. Mindlaw roles cannot select the same ID twice. The first graph permits one of two exclusive branches after acquiring its graph book.
- Each card is exactly `{occurrence_id,technique_id,target_option_id,condition_option_ids}`. Technique identity is its source skill ID. Empty target option means no enemy policy (required for self support); supported attack policies/conditions map explicitly to existing deck3 vocabularies. Ordinary≤2 copies, ultimate≤1 total, 1..64 cards and first ordinary core remain enforced.
- Pure preview add-card allocates the smallest available `card_0001`… occurrence identity in the detached draft; it changes no state/RNG. Reorder/removal refer to existing IDs. Only validated resolved selections can be saved/applied.
- A profile ID is `build.player.p` plus nineteen digits. Its record is exactly `{name,selection}`; selection is the UI SelectionDTO including all sixteen equipment references and the current martial fields. A newly saved profile receives stable `rt.deck.player.p` plus the same digits. Rename preserves profile/deck/card identities. Current initial deck ID is `rt.deck.player.baseline`. Applying an unsaved draft preserves its admitted current/profile deck identity; UI cannot invent a new seed identity.
- Save stores a template without applying; Apply equips/configures without implicitly overwriting a template. A sold instance may make a saved template invalid but must not corrupt the save. Changing current gear/config clears current_profile_id unless the full template still matches. Deleting the current template clears its label and retains the applied configuration. Name: trimmed nonempty String, at most32 Unicode codepoints, no control characters. At most128 templates is an explicit admission bound.

Domain plans validate input/source, return complete child candidates and compose through GameState reducer/CAS. Workspace DTOs, intents, stale/failure retention and native World/Town/Field modal ownership follow the pinned UI interface v1 (E design review, SHA b88778e7f9d444c71d123c3c78c973d1ac9c69d29b203d1277d4c61d72d633da). No raw inventory/martial child is sent to the view. New UI implementation lives in presentation/build_workspace; Root owns existing hosts/Main integration.

## First authored executable content

Nine basics fill all eleven new positions; eight new set pieces support editable two/four-part combinations. Old24 gear definitions never gain retroactive set membership. New market offers are an explicit locality/access/price-revalidated allowlist, including actual fixed-option boots and books; no free money, blanket BUY relaxation or fictional NPC private stock. Keep old loot recipes/pending reward pins unchanged. Price budget permits a legitimate old guaranteed-item sale to fund Huqi study and at least two basics.

Tieyi head/wrist/belt/feet: two unique parts defense+5/speed−1; four Huqi shield+2/recovery+3 and a new finite on-hit shield2 reaction with one charge. Qingzhu head/gloves/feet/cloak: two speed+1/defense−5; four Huqi startup−2/shield−1. Same-definition Tieyi boots offer thick lining defense+5/speed−1 or quick stitching speed+1/defense−5, fixed at acquisition. Numbers are provisional author tunings.

Primary Tiebushan retains shield40/3 qualifying hits; secondary has a distinct shield40/1 new mapping. Shouxi gives Huqi shield+2/startup+2; Xingxi startup−3/shield−2. Meridian graph `meridian.qinghe.xingqi` unlocks exclusive `meridian.qinghe.guizang` (shield+2/recovery+2) or `meridian.qinghe.tongxing` (startup−2/shield−1). No new currency/permanent training history. Static modifiers have no reaction budget. Source speed scales action cycles, not ordinary walking.

## RT versions and effect lifecycle

Use ruleset14 (`support_policy` none/self_shield_v1 and `passive_reaction_policy` single_v1/ordered_sources_v1), skill8 `support_profile`, scenario17 typed `passive_reactions`, observation15 and conditional new auto-policy version. Historical serializers/observations/policy pins remain exact. State/checkpoint/bundle1, command3/deck3 and RNG protocol stay unchanged; new fields require actual loaded new-policy content.

Huqishi `skill.support.huqishi` → `rt.skill.huqishi`: ordinary self support,6Qi,12/1/18 startup/active/recovery, shield8, no attack/damage/poise/control/accuracy/counter. `support_profile={kind:"self_shield",amount:8}`. Accepted head-card action spends/enters flight once. P1 release sets shield=max(current,resolved), emitted=true once; no shield during startup. Pre-release hard control/downing cancels with spent cost/no shield; later interruption does not revoke shield. Same-tick later hits can absorb it. Existing shield absorption never implies poise/control immunity or world settlement. All lifecycle paths return the in-flight card exactly once. Session X/button payloads explicitly target self; Y cycles the prepared queue. Support emits a distinct event and is not assault.

New actor support pins are `action_support_kind,action_support_amount,action_skill_id` plus the existing shield ledger. Old actors gain none. New reaction wrapper `{schema_version:1,entries:[...]}` has exact entry identity/source/order/trigger/effect/amount/charges_per_battle, conditional trigger_param. IDs sort by `(order,reaction_id)`; independent `passive_charges_by_reaction` replace the old single budget only for new actors. Use existing slash-escaped scalar paths. Typed mindlaw/set/affix/meridian sources require the actual build resolver's ownership proof. Initial ordered triggers are shield on accepted hit and repeated nonlethal strict-below-HP, retaining old timing/guard semantics. Misses consume none. Potential shield budget is bounded. Support max refresh and reaction additive grants are distinct.

## Admission, restoration and settlement

New `d01_mass_grave_source_v3` / mapping3 independently reconstructs resolved skill8/deck3/scenario17 definitions and provenance from actual persistent build/catalogs. It uses a new materialized content identity; never reuse v2 content hash or a demo actor. Registry, Main, codec/replay/outcome/settlement must dispatch explicitly. Oldv1/v2 remain independently available.

Loaded-content guards compare immutable rules/skills/decks/reaction profiles and support pins; self-hashed embedded future content cannot opt in. Exact host replay from the saved base proves budget/history, beyond structural bounds. New reward receipts include assigned instance IDs and are committed with resources/counters/clear-active/RNG once. Durable duplicate lookup precedes source loading/RNG/allocation. Failed save leaves the entire live state, RNG and ID sequences unchanged.

Legacy consumers either receive a complete lossless projection or refuse with specific unsupported effects before battle/RNG allocation. Counts projection is display-only authority. Never silently drop new slots, custom cards, mindlaw/meridian/set effects or replace the selected build with a preset. B01's independent manual timing/poise hold remains.

## Evidence and remaining work

Before schema edits, actual retained v13 source10 generated three synthetic compatibility fixtures via its real SaveManager and Main: settled Town2/Inventory1, fresh active4 Town2/Inventory1, and historical active4 Town1/Inventory1 identity. All readbacks/source resume checks passed; source unchanged, exits0, zero diagnostics. They are compatibility-writer evidence, not new ordinary gameplay. See E validation/deep_build_protocol_20261015/v13_compat_writer_v1/supervisor_report.json.

Completion requires real acquisition→same-name comparison→set thresholds→mindlaw/meridian→named save/cancel/apply→cold Continue→distinct actual D01 effects→checkpoint replay→exactly-once settlement, plus truthful640/1280 native evidence and captioned Mandarin film. Preserve failures/NOT_RUN. Concept pixels stay references; independent production art/provenance and UI readability are part of this slice. Physical-controller feel, human listening and sustained balance are separate evidence.
