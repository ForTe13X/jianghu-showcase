# ADR-0037: Source low-HP attack and D01 ordinary admission

Status: accepted; focused source and adjacent compatibility validation passed on 2026-10-13.

## Why

Mass Grave's ordinary loot table guarantees an old iron sword. It grants attack+8, speed−1 and `status.beishui`; D01 previously mapped numeric equipment stats while silently losing that low-HP effect. The ordinary farm/equip/rechallenge route needs complete source mapping before its durable world transaction can be connected.

## Arithmetic, timing and compatibility

Ruleset13 permits `source_low_hp_attack`. Scenario16 permits immutable actor `source_low_hp_attack_profile={source_status_id,source_attack,source_ramp_cap,damage_scale_divisor}`. Current status support is Beishui. JSON integral numbers normalize to bounded integers; restored profile fields must be typed integers. The source status must be present, and base RT attack equals integer `source_attack/divisor`.

Source bonus is `floor(cap*clamp(hp_max−hp,0,hp_max)/hp_max)`. Effective RT attack is `floor((source_attack+source_bonus)/divisor)`. Sword source attack32 at111/120 HP has bonus4 and mapped attack7; separately flooring the bonus would incorrectly give6. Cap60/divisor5 preserve the selected fixed damage mapping without claiming equality with legacy random damage distributions.

Melee/basic contacts sample current canonical HP from the existing frozen pre-damage hit batch. Simultaneous incoming damage cannot feed back into another candidate in that batch. Future contacts respond to HP changes. Base stats stay immutable; this arithmetic consumes no RNG.

A profiled actor's released projectile stores **skill base plus effective source attack sampled at release** in the existing damage field. At its impact, HitRules omits the live attack term for that profiled owner. Later damage, healing or downing cannot rewrite the released shot. Existing unprofiled projectiles retain their bytes and impact arithmetic. Legacy has no equivalent flight interval, so release sampling is an explicit RT interpretation. Ruleset13/content identity and immutable profile gate it; record/envelope/RNG protocols are unchanged. Loader and dynamic factory reject profile/deck combinations whose maximum folded ranged damage exceeds the existing1,000,000 projectile bound.

Scenario16 allows flat source scenarios without importing stairs/lightness into D01's approved3×6 board. Elevation and lightness fields follow the explicit movement policies. Schemas1–15 retain previous required keys and serialized shapes. Old rulesets reject the effect; old scenario schemas reject its profile. Checkpoint envelope/state versions remain unchanged.

The real legacy status ID `status.beishui` has two segments, while the existing RT status namespace validator requires three. Scenario16 permits exactly that source ID only with ruleset13's source-attack effect and a present profile, which is then fully parsed and validated. Unprofiled actors, schemas1–15, duplicate IDs and other malformed status IDs retain the existing refusal. The global namespace grammar and legacy source IDs are unchanged.

## Source authority

`D01WorldEncounterSourceAdmission.plan_start(world)` uses the existing world/equipment assembler, independently rebuilding Mass Grave's actual source. It pins source template/definitions/profiles, geometry B, every participant identity, current HP/Qi and one-time equipment expansion. Source template, skill/loadout/passive/status definitions and mountable production bundle are code-pinned. The supported subset has no doctrine or role-tagged actors; changed semantics, unknown statuses and alternate loadouts are explicitly refused. Baseline Chen Yu supports numeric equipment and the actual guaranteed sword's permanent single Beishui. Equipment-expanded stats never become persistent base stats.

`content_for_setup(world,frozen_setup)` independently rebuilds that source and requires exact setup equality before projecting a detached dynamic scenario over the static bundle. Pending-session, checkpoint and replay consumers must use this returned content. A caller-selected profile, static template or self-hashed actor cannot authorize changed live equipment facts.

Before this new bundle's first commit, its four JSON files are pinned to authored LF bytes by narrow Git attributes. Its production hash is `b8c51bf6e338eb1cb6833119748d59549a5c068d28c075b88a6a2d30d354eeed`. Earlier isolated development runs used CRLF hash `c3705483e548fbfeb119c38cb99b8913e0a225f2d648cc91d1657b688412cfab`; those artifacts remain historical evidence and are superseded by fresh validation. No live D01 pending/save consumer exists yet. This unreleased correction does not change the existing B01 admitted LF bytes/hash, old serialized contracts or checkpoint protocols.

For this opt-in, content-backed restore pins all immutable actor/stat/source fields, initial roster, NPC modes, objective and skill/deck definitions. Live HP/Qi/poise remain bounded by source caps. `verify_checkpoint_submission` additionally reruns the complete segment from the **host's committed saved checkpoint**, then compares the proposed checkpoint state exactly. Typed decode cannot reconstruct historical release HP behind a folded shot; reducer replay lineage remains mandatory. The host owns the base checkpoint's provenance and may not accept a caller substitute.

## Current boundary and evidence

This packet connects no Main Start/Resume, allocates no seed, writes no save, settles no outcome and grants no world loot. The ordinary1v2 active/receipt variant and atomic outcome/loot transaction remain the next consumer. B01's separate human timing/balance hold remains scoped to B01.

Tests cover source rounding against the actual legacy helper, basic/skill contacts, real release followed by HP/downing/healing changes, same-batch snapshots, guard/shield, malformed profiles, immutable restore forgeries, actual guaranteed loot/equip assembly, independently derived dynamic restore, real prepared-card release and exact replay submission. Root-owned supervised validation under `E:/Jianghu/validation/d01_source_attack_ramp_20261013` passed focused17/17 tests with2754 assertions (`focus_run_07`), plus import and12 direct compiles with numeric0/hard0. Twelve adjacent suites passed75/75 tests with3638 assertions (`adjacent_run_02`), including unchanged B01 source admission5/74. Earlier failures and the failed checkout proof remain retained; fresh LF checkout proof02 preserves both production bundle hashes. This is kernel/source compatibility evidence; Main ordinary routing, world settlement/loot and human/controller acceptance remain unimplemented or untested.
