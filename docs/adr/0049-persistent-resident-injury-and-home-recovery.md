# ADR-0049: Persistent Qinghe resident injury and physical home recovery

Status: accepted for the current implementation under the owner's living-civilization continuation,2026-10-18. Supersedes authored-full-resource reentry only for the new explicitly adopted seven-resident injury variant. Lu's accepted companion resource/recovery policy and all historical sources remain separate.

## Player outcome

Hurting a registered resident changes the same person's later resources and daily life. Exact drained terminalHP/Qi persist through saving, reentry and subsequent conflict. Wounded residents stop ordinary work, use real door/stair/home routes, rest at their authored home anchor and return to routine. The current roster is seven non-Lu residents plus Lu through his existing sole resource owner; decorative crowds are not silently promoted to people.

## Authored nonlethal recovery policy

These are new provisional simulation tunings, not inferred legacy facts. A terminalHP0 resident is unconscious at the actual returned endpoint for60game minutes. No walking, job motion, teleport or menu/reentry healing occurs during that hold. The60th canonical minute wakes the resident to1HP; movement home may begin on a later minute. PositiveHP injured residents go home immediately along legal occupied routes. Only actual rest at the authored home anchor earns recovery: each complete60minutes restores at most10HP, capped by the pinned source. Arrival, blockage, movement and menus grant no recovery. Current admitted seven profiles have0Qi caps; preserve their exactQi and refuse changed source caps/profiles instead of adding an unapproved regeneration rule. FullHP releases the injury hold and rebuilds the ordinary routine.

Life holds and recovery counters remain deterministic game-time facts. The resource child storesHP/Qi; Life stores episode/phase/counter and physical goals, with one owning World reducer composing them. Unconscious residents remain physical occupants and cannot start a live combat role. Awake injured residents may defend themselves with their real remaining resources. A messenger/officer job held by an injured person pauses without deleting its crime/job; injury controls that person's route until release.

## Authority and compatibility

Add optional resident_resourcesV1 for exactly seven non-Lu source profiles, and explicit Town7/Life5 recovery facts. A public unified resource reader delegates Lu to companions; no duplicate Lu row. Catalog/profession hashes and actual source caps are verified independently. World can adopt only a valid nonpending source through an explicit plan; loading never initializes this child or rewrites an old pending hash. Fresh factory initialization may use the same source-backed initializer.

Adoption requires actual InventoryV2 and owned martial_build, matching the admitted realtime source. Main leaves historical InventoryV1 consumers on their existing Town writer; the public adoption plan and claimed resource child enforce the same requirement. Adoption does not grant a rich build or convert a legacy consumer.

Use new SourceV6 / active13 / receipt12 and Save22 identity migration. Retain active6–12, receipts5–11 and their original setup reconstruction and settlement semantics. Actual terminal endpoints, per-victim law, player costs, resident resource transitions, Life continuation, receipt/reward and clear-active commit atomically through existing Main replay/CAS. No new RNG stream, reseed, animation writer, replay reward or view-authorized injury.

## Presentation and proof

The whole-screen reference at E:/Jianghu/design_review/resident_injury_20261018_v1/whole_screen_reference_v1.png precedes implementation. Show concise contextual HP and unconscious/return-home/rest status, preserving the existing source art and explicit animation fallback. Concept portraits/poses/geometry are not runtime assets.

Verify interrupted real work, injury through cold save/reentry, real occupied home route,0HP hold/wake boundary, home-only recovery, menu pause and jump/fine-step equality, subsequent actual-resource combat, repeated settlement/recovery rejection, and old pending recovery. Shared World/Life/save changes require affected tests plus full regression before promotion. Godot-native screenshots and complete Mandarin EdgeTTS/subtitled walkthrough remain separate from human controller/balance/art acceptance.
