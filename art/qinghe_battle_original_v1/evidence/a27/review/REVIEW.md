# A27 battle action source independent review

## Verdict

`PASS_WITH_ADMISSION_LIMITS`

Recommendation: admit the sealed A27 packet only as a closed `SOURCE_CANDIDATE` input to a later, separately owned runtime conversion/admission task. The result is not an admitted runtime asset, is not bound to the named consumer, and is not gameplay, native exact-head, distribution-clearance, or Human Acceptance evidence.

Handoff token: `A27_BATTLE_ACTION_SOURCE_REVIEW_READY_OR_BLOCKED`

## Authority and closed namespace

I read the review lease and the complete A24 contract packet, then performed a reviewer-owned filesystem, ZIP, PNG, pixel, and ledger audit without treating any producer `PASS` field as authority.

- Review lease SHA-256: `2ccea44372f63271ba3ece610fdbb2c6faca86cc8755cd7e0a8369cd3fd49214`.
- A27 source manifest SHA-256: `bbb2111080999d10172b01bff7e154653750829d1729168e2d37ee89bdf19f3b` — exact lease pin.
- A27 process release SHA-256: `77c516f168b5aec3f7aecac028e5b3eeba97ea5b498727a0d32765ebdf5b5cf3` — exact lease pin.
- A24 contract manifest SHA-256: `f9e6909f22a29f426d65d39704b0658164f003af1dde4285f84434639461547a` — exact lease pin.
- A27 art lease SHA-256: `8d655f96197d99cf80be4e87619232b173bf57e00dba2db64bf00fc311a8e09b`.
- Context baseline: commit `97e057f501a868b78f225d08ab94748bc47027f3`, tree `4316713a416ceece0b5c1f424711d162fc496cd8`.
- Named consumer: `QINGHE_REPORT_ONLY_BATTLE_VISUAL_RUNTIME_CONSUMER`.

The source manifest lists exactly 338 files. The source root contains exactly 339 regular files including `FILE_MANIFEST.json`, which is the manifest's sole intentional exclusion. Every listed path was resolved beneath the source root and independently rehashed and re-sized: zero missing, zero extra, zero traversal, zero duplicate path, zero byte mismatch, zero SHA-256 mismatch, zero non-regular payload, and zero symlink/reparse-point payload. The canonical digest of sorted `path<TAB>actual-bytes<TAB>actual-sha256<LF>` inventory rows is `8bbe1d2259cbffbe71269ba1b180495f1f20f7c06409deb83ea1f8e2c6e67efc`.

The four official actor ZIPs also pass CRC, safe-relative-name, duplicate-name, encryption, and symlink-member checks. Their member counts are A-He 69, Chen Yu final 201, Chen Yu pre-retry 197, and Shen Shuoshu 69.

## Exact selected source set and decode checks

The selected path grammar closes exactly:

- 17 actor/action groups, 68 actor/action/facing groups, and 272 actor frames;
- seven cue FX sequences and 28 FX frames;
- seven exact topology/obstacle pairs and seven obstacle images.

Every selected actor PNG decodes as native `RGBA` at `48x48`; every selected FX PNG decodes as native `RGBA` at `64x64`; every selected obstacle PNG decodes as native `RGBA` at `32x32`. All 307 selected PNGs contain both visible and fully transparent pixels and use binary alpha. Actor visible-pixel counts range from 232 to 488; FX counts range from 21 to 1,480; obstacle counts range from 294 to 946. No selected frame is empty or catastrophically damaged.

All 68 actor-facing sequences contain four distinct PNG, RGBA, and alpha-mask frames. No individual PNG or decoded RGBA frame is reused across two Chen Yu technique groups. A-He and Shen share no selected PNG, decoded RGBA, or alpha-mask hash and no provider group ID. Their visual identities are also materially distinct: A-He is a compact, dark-haired ochre-clad worker; Shen is an older, pale-haired, moustached, long-robed charcoal/deep-teal storyteller.

The obstacle inventory is exact:

- `topology.arena.qinghe_spatial_lane`: `market_mud`, `west_gate_post`, `east_market_cart`;
- `topology.arena.qinghe_east_teahouse_floor_1`: `tea_counter`, `teahouse_partition_upper`, `teahouse_partition_lower`, `east_tea_table`.

All seven obstacle PNG, decoded RGBA, and alpha-mask hashes are pairwise distinct.

## Independent transparent-padding replay

I replayed all 272 normalization records from the raw official ZIP members in memory. For each record I verified raw member SHA-256, native mode and dimensions, the symmetric centered `48x48` crop box, zero non-transparent pixels outside that crop, the selected output SHA-256, and exact decoded RGBA equality between the raw crop and selected PNG. Results: 272/272 exact, zero visible pixels removed, zero decoded-pixel mismatches, and no resize, resampling, interpolation, repaint, recolor, or synthesis.

Raw canvas distribution independently recomputes to:

| raw canvas | records |
| --- | ---: |
| `48x48` | 88 |
| `52x52` | 12 |
| `56x56` | 148 |
| `60x60` | 12 |
| `64x64` | 12 |

I opened original-detail raw/selected pairs from all five raw canvas sizes. Visible pixels, pixel edges, palette, and placement are unchanged; only transparent outer padding disappears.

The rejected Chen Yu `fist_thunder_pulse/north` attempt is preserved and not selected. Its four `56x56` raw frames have union alpha bbox `[3,11,52,43)` — width 49 — and the centered `[4,4,52,52)` crop would remove one visible pixel from frame 3. The selected normalization records instead name all four `a27_skill_fist_thunder_pulse_north_retry` members, and none of the rejected raw hashes is selected.

The rejected first `blade_thunder_strike` FX motion is likewise preserved and not selected. Its visible-pixel counts are `[370,312,112,0]`; the fully transparent fourth frame proves rejection was necessary. The selected retry has four visible frames, shares no PNG or decoded RGBA hash with the rejected attempt, and its final 21-pixel frame is a sparse but coherent terminal dissipation.

## Sequence distinctness

Reviewer-computed ordered sequence hashes are pairwise distinct by both alpha and RGBA. The hashes below are SHA-256 over the fixed-order per-frame decoded hashes; body order is `south,west,east,north`, frames `0..3`, and FX order is frames `0..3`.

| cue | body RGBA | body alpha | FX RGBA | FX alpha |
| --- | --- | --- | --- | --- |
| `fist_sweeping_arc` | `c8b13b3251b6509f30c159e121519f2495226eec5ac8e6e1fbebebadeeb7d43b` | `3fbc98cac8218c5f47504d7e7a34ea1c40b611c74a6287a08463065418b2b942` | `0d16a15ce630fb8c28b663db40d62433c20059391b0c5b3fe3bcaf558adc8ca5` | `3715c2fc5e81bc971f068c0fff83d96c67d32337d422d1a9ff66c05349796695` |
| `palm_cold_wave` | `be21d392b3d49cd0cab74053fed328903ca3a24018aadd7aeca228d4cca14f4c` | `809e91d7777b6aa73a004c58689bddaaf8ffc4636040cfb3d1136d0d887a5cfc` | `910c8985e666f406b20cf1abc4248b2b3b90e26239454950a01b64b5b7b9468a` | `9da487cda7b2a01a8506b5c5a3be99471e151e940b5e680d18e9ef2c4b472d33` |
| `hidden_knife_flight` | `ce90596b600cbf6c6514f2649e0a0d126560a2dd78dea7a00ca1840d1c75eea0` | `829ea4732acc146de843eb68b2e949e29995bf94c7e1a8224c5fb9b8a8b3166d` | `67dda03868cb7bfea770717a0ca4ae24065aed1d7239d1e4d767bc442141f442` | `5c160d6a6e563f4cd856d20c0d92e7e3fb407579bfb59da3ae748f6fc09df108` |
| `blade_wind_cleave` | `110907f7dae32d108eeb76f03e0fa5f856b44e1a8472004619b1a0cdfc47470d` | `17e9a6cd7a4c1097151957f339366eff4f6f9dd04305210f5cc736bd9f2496ba` | `b3b6e6bdfb385b3b9744f2dece29b70772cae2dc3388cf719d8862557a34cc69` | `b589e266f4ac471c1b711568bc8da1b30701d6b6ed735754572b5fb2379eced3` |
| `blade_pudao_chop` | `e4506a0a72327fd7426011ae891245e65298941d37c0b5425866897e8f60a9b5` | `ddddb692deb9caef16dd874f02ead1a41d262e00b61895421101894db4778f49` | `93eec8c5b25bc1cfcc2b668f8bb9de2e01406c84458b87fc1939a598620d9030` | `0dcd496ca7fa231f6ab873f24a1e2d541f12ea982ea02b5d4f159cebdc9db92c` |
| `fist_thunder_pulse` | `bd26ca472e7a407d5e1dbaa3fcac4117f7c53ba9fe2640d45b9dbdf5cbbc0045` | `b7ff2aa93baaca8de64a64aa7056d8d6d21c8c4568f67361dc629e85def6ca42` | `c9c405837bf2445058713623797f3b3daeed82465045924f8111338195aff20f` | `1b1dd19456e5a62d2f0972b12bc7b70a7ff176f4a87a4c82b44a57d2d3aa77f4` |
| `blade_thunder_strike` | `a8699010eb9c08bf7bd9060981242b589e44116f7d3c74cc2cd704f5701b81a4` | `a551d578556ffead5bcc5730287651535ffa8722a8f101569176c04b7e96e876` | `26f269a633b267d1d3aac0fa937904eabe14fd7bf187b6d5d072a656e10b2a37` | `15a49deb32eeb1d44cab28c319b9a9c5f5cdf2cf2f94096e1857ff431449e59c` |

The same seven-way uniqueness also holds independently within each cardinal facing, and every FX sequence contains four distinct RGBA and alpha frames.

## Original-detail art judgment and recorded artifacts

I opened both sealed contact sheets at original detail: actor sheet `1806x2196`, SHA-256 `9494a63bd5fc198c44632b3a06c7912dbf052c8eeea52d0be07f633152a19554`; FX/obstacle sheet `1048x2096`, SHA-256 `d81177610b8c32b00ae82bb268eddf125ae57f7088375b3ff6a820ef7019fe10`.

The 17 actor rows expose all 68 facing sequences. South/front, west/profile, east/profile, and north/back reads are genuine. Chen Yu's identity remains stable; his idle, basic attack, hit, down, and seven techniques are distinguishable by stance, limb/weapon silhouette, and timing. A-He and Shen remain coherent within their own attack/hit/down sets and unmistakable from each other. No selected actor frame contains scenery, text, logo, identity collapse, unreadable silhouette, or catastrophic corruption.

The seven FX read as separate cues: warm sweep, cyan paired wave, silver projectile flight, jade wind form, amber-red downward impact, violet radial pulse, and gold-pink diagonal lightning. The seven obstacles are individually readable and distinct: mud, gate post, cart, counter, two different partition segments, and tea table. The artwork alone assigns no traversal, collision, cost, navigation, cover, chokepoint, use-cell, or report authority.

The following non-blocking artifacts are material admission limits and must not be silently ignored:

1. Several Chen Yu body-only technique frames contain conspicuous baked cue accents or projectile-like pixels, especially `hidden_knife_flight` east frame 3 and north frame 1, multiple `blade_wind_cleave` frames, `blade_pudao_chop` north frame 3, `fist_thunder_pulse` east frame 3, and side-facing `blade_thunder_strike`. Some dao/pudao geometry also changes length, angle, or attachment across frames. These remain cue-consistent source pixels, but separately compositing the authored FX could double the visual effect. A future admission owner must explicitly keep, mask, replace, or reject them after runtime-context review; this review does not authorize repainting.
2. All four `blade_pudao_chop` FX frames touch the top canvas edge, producing a visibly cut-off vertical wedge. It is coherent as an incoming strike but needs atlas gutter, clipping, pivot, and in-context scale review.
3. `palm_cold_wave` and especially `blade_wind_cleave` have subtle frame-to-frame motion; the latter can read as a jade flame or loop at still scale. Exact hashes prove difference, not cadence or semantic clarity at 12 FPS.
4. The selected `blade_thunder_strike` final frame has only 21 visible pixels. It is a coherent terminal spark frame, not empty, but runtime timing must avoid making it look like a dropped frame.
5. `teahouse_partition_lower` touches the tile boundary. That can be intentional for a continuing partition region, but import padding/bleed and adjacency are unresolved. The two partition pieces are distinct; seamless assembly was not demonstrated.
6. `market_mud` is readable but nearly circular rather than strongly irregular. This is a stylistic limitation, not tactical evidence or a source blocker.

None of these artifacts reaches the lease's hard-failure threshold of wrong cue/identity/facing/name, duplicate cue sequence, unreadable silhouette, rejected attempt selected, empty selected frame, or catastrophic damage. They do prevent automatic runtime admission.

## Provider ledger, provenance, and terms boundary

The sealed provider arithmetic reconciles independently:

- actor calls: 69 included generations;
- FX calls: 15 included generations;
- obstacle calls: 7 included generations;
- total: 91, exactly matching remaining `4341 -> 4250` and used `659 -> 750`;
- hard cap: 96; headroom: 5;
- USD credits: `$0.00` before and after; no Pro, purchase, upgrade, paid fallback, provider switch, or subjective reroll is recorded;
- final sealed observation `2026-09-03T20:27:36Z`: zero active jobs.

The call-level charges also sum to 91. The one failed fist-sweep job was uncharged; the Chen Yu north fist retry and blade-thunder FX retry were each one-time, one-generation technical remediations. All actor calls record `mode=v3`. This verifies the closed evidence and arithmetic, not the provider account's current remote state; I made no provider call.

Provenance pins the authenticated PixelLab subscription, three existing character/state identities, exact prompts, fixed FX/obstacle seeds, official actor exports, selected and rejected attempts, and transformation history. I also read the current [PixelLab Terms of Service](https://www.pixellab.ai/termsofservice), marked last updated 2025-11-23. It states that creators retain their generated content and may use, modify, and distribute outputs, while prohibiting model training without permission and leaving legal compliance and third-party rights with the user. That supports the packet's narrow internal-source-review classification; it is not a legal opinion, exclusive-ownership proof, third-party clearance, or automatic runtime/distribution approval.

## Admission limits and stop line

This A27 packet is the remaining action/FX/obstacle source set, not a complete A24 runtime pack by itself. It does not supply the independently reviewed A23/A25 idle/walk inputs, a `32x48` actor atlas, pivot `[16,44]`, clip IDs/frame arrays/FPS/loop metadata, a `64x64` FX atlas, obstacle atlas, nearest/no-mipmap/lossless import settings, runtime manifest, consumer binding, exact-head tests, or native capture. A later owner must assemble the separate reviewed source packets and independently satisfy every A24 manifest, conversion, import, consumer, replay-immutability, runtime, and evidence gate.

Evidence boundaries remain:

- runtime admission: `NOT_ADMITTED`;
- runtime binding: `NOT_BOUND`;
- native exact-head evidence: `NOT_RUN`;
- gameplay evidence: `NOT_RUN`;
- Human Acceptance: `NOT_RUN`;
- tactical authority: `NONE`;
- authoritative report field: `animation_cue`.

No source, provider, repository, Git, shared contract/doc, runtime, or image payload was modified. No asset was copied into the repository, bound at runtime, called gameplay evidence, or presented as Human Acceptance. There is no blocker to source-candidate admission with the limits above.

