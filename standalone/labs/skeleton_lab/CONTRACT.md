# skeleton_lab CONTRACT

## DISTINCT-ENCOUNTER-BIOMES-V9

Each admitted town-scale encounter declares one of six distinct biome profiles. The profile selects road placement, restrained terrain tint, authored landmark props, and a deterministic roadside population of existing PixelLab biome assets. Profiles remain presentation metadata: they do not add terrain or settlement records to the world model, consume an RNG stream, or alter atomic-tile topology.

Every template also declares a separate region-space wilderness actor set and wilderness action set outside its native landmark district. Region-space narrative actions return authored information only. Region-space scavenge actions reuse the atomic tile's single canonical resource pool and cooldown ledger. Region-space battle actions must bind a hostile wilderness actor and an encounter already declared by that atomic tile. Main rebuilds the live template, checks proximity, and applies the same existing authority path before any state change. Roaming actors, patrol phase, warning state, local coordinates, and environmental collision remain transient presentation state.

## TOWN-SCALE-ENCOUNTER-REGIONS-V8

Every admitted encounter template is a 2048×1152 transient local region. A native 688×384 PixelLab landmark district is placed at `[680,384]` without scaling; a native 64px PixelLab Wang atlas, transparent biome props, and deterministic template seed form the surrounding forest, road approach, wetlands, rocks, and farmstead fringe. Local actor, patrol, blocker, and action coordinates remain authored relative to the landmark district and are translated once by the screen. Biome prop footprints join only the transient movement collision list.

Camera, local position, prop placement, and collision remain presentation state. Leaving the site clears local position. The expansion adds no save field, tile topology, world state, resource authority, encounter authority, reducer action, or RNG stream; narrative, scavenge, and battle actions still rebuild and validate against the live atomic tile through Main. Native terrain and prop assets must retain PixelLab job provenance beside the encounter sources.

## REGIONAL-TOWNS-OUTDOOR-TOOLBOX-V9

The authored Qinghe town geometry is a reusable regional town presentation template. Its admitted world tiles are `tile.qinghe.town` (Qinghe) and `tile.qinghe.stone_buddha_cliff` (Liuxi Town at Stone Buddha Cliff). Arrival at either tile opens the town screen; the west gate returns through that tile's existing declared adjacent route. Qinghe-only services, residents, crimes and authored activity gates remain Qinghe-only unless their existing canonical rules explicitly admit the second tile. Reuse adds no local-position save field, topology edge, tile id, world state, reducer action or RNG stream.

The 16-image PixelLab outdoor toolbox is presentation-only input for atomic-cell dive maps. Selection is a pure function of the existing deterministic cell profile. The image may depict a temple, ruin, bamboo grove, swamp, village or other environmental anchor, while collision, roads, water, structures and dummy population continue to come from `WorldTileGenerator` records. World markers likewise mirror revealed authoritative nodes: metropolitan markers use a 7x7 visual skirt and other important sites a 5x5 skirt. Markers and skirts never reveal redacted identity or grant travel.

## QINGHE-LAYERED-TEAHOUSE-RUNTIME-A64

`docs/design/QINGHE_LAYERED_TEAHOUSE_RUNTIME_A64.md` is the bounded room-resource consumer contract. Only the admitted A63 floor/perimeter/four furniture/shadows may enter a separate strict in-repo namespace; original PNG bytes and old A60 body/FX/archive admission remain unchanged. Activate only for the exact supported authored teahouse geometry after existing valid report/spatial/visual admission and the settled layout await, before first beat. Explicit unscaled Field-region/50px-cell mapping, effective background transparency/z/sibling order, unit-cleanup survival, idempotent lifecycle and honest fallback are required. Existing tactical badges, actual HUD/portraits/Log/result gate/controls/routes/FX are preserved. This adds no Report/Event/arena/save schema, content IDs, gameplay simulation, RNG/reducer/crime or timing authority. A63 static HUD/cues and flattened frames are excluded from runtime resources. Contract/source readiness is separate from implementation, native evidence and Human acceptance.

The frozen implementation uses the existing TacticalMapSpec parser to normalize only the trusted expected arena before complete recursive typed equality. It retains active cell borders (alpha0.16) and original obstacle traversal borders while clearing fills that would cover the room or contact shadows. One nested RoomLayer observes inherited transforms; unsupported geometry restores exact old styles/resources. Author engineering evidence is frozen at b2fb1bd9; final code/native/independent/Git binding belongs to the A64 coordinator FINAL_ADOPTION.json. This source contract does not preapprove later visual or Human acceptance.

## QINGHE-BATTLE-LOG-PREFIX-A62

`docs/design/QINGHE_BATTLE_LOG_PREFIX_A62.md` is the current presentation contract. Normal and snapshot Log show only applied replay events; the full final formatter and seed are accessible through an explicitly opened, scrollable report detail only after the result beat. Before result the report control is disabled/guarded and detail text empty. Optional missing banner art cannot prevent final detail. Preserve current-event visibility/640x360 layout, both rosters, identity and ordinary-NPC assault provenance, existing pause/return semantics and malformed-input fail-closed behavior. This modifies no Report/Event/gameplay/save schemas, IDs, RNG/reducer authority, assets or animation timing. Immediate pre-playback loot-log expectations are replaced with pre-result secrecy plus post-result accessible loot, retaining canonical/save/negative assertions. Implementation, independent tests, actual native review and Human acceptance remain separate.

A62 implementation evidence is recorded in its design contract: six frozen source files, author full GUT2922/2922, targeted267/267, root Python379/2skips, independent1423 own checks and actual semantic mutants. The sixth path is only the authorized three-loss-recipe timing regression. Final source binding, native/transport and Human states remain separate and require coordinator exact-head receipts.

## QINGHE-ORIGINAL-BATTLE-BODY-FX-ADMISSION-A60 (schema 2)

The resource public contract is `docs/design/QINGHE_ORIGINAL_BATTLE_ASSETS_A60.md`, backed by independent CONTRACT_FILE_MANIFEST SHA256 `42beb88f639db1698353700702e93f6113c76859495ae171c48468aefbf345b0`. It advances the admission manifest and ATLAS_MAP to schema 2 in the existing runtime namespace/consumer. It admits only the exact 328 accepted original body cells and 28 FX cells; seven old obstacles retain A27 provenance. Five ordered named-evidence chains replace the old three-chain schema. Runtime closes over 12 payloads plus manifest and never reads the external source archive.

Preserve every existing frame/facing/clip binding and pivot `[24,44]`. Selected original bodies have occupied alpha bottom 45 and identity translation `[0,0]`; both old bottom44 checks are superseded, without rebasing source pixels. Exact RGBA is primary, and all 248 unused cells have zero RGBA. Obstacle PNG and all five imports remain byte-identical. Preserve report-only rendering, 120 ms normal technique behavior, snapshot semantics, A54 WeakRef/token cleanup, fallbacks and all canonical state. Public schemas for BattleReport, arena and gameplay remain unchanged. The selected project archive is a build-time source; historical author recipes are preserved but not executed by the converter. Independent contract readiness is not runtime, visual, gameplay or Human acceptance.

A60 extractor clarification: actor frame_index stays direction-local ordinal0..3 (resident idle0), as the existing consumer requires. The adopted corrected oracle is SHA2568530dd9be12615772a08f14886ac14886c62f0348eaabff866789ad12abac3be; only246 initial oracle fields were wrong, not product behavior. Archive controls are POLICY.md and SELECTION_MANIFEST.json. Immutable actor/FX import byte constants in the builder are allowed; current runtime output cannot be a reconstruction input. Protected runtime/archive bytes stay exact across Git; ordinary text newline representations and the frozen provenance terminal blank line are separately recorded in the A60 design/receipts.

## A205 clinic mapping historical applicability

A205整合原PR75七文档A90来源映射历史，并将两手册的重复历史尾段归档，共九文档；基线main08de977a8e73cd8cc8f1c262a535f7d5b136c074/tree6d9f8b673535f72009a3786986c38a2f8e7145e6。PR105已于2026-09-13T10:27:52Z采用原74，原74于10:30:05Z关闭。实际本批采用与原75处置见A205 DELIVERED.json，不预先声称合并。

A90只接受三源来源/声明式映射核对：外观与一楼为A46原始输入经A83保留，屋顶为A87精确1924字节PNG限定源；不是新源采用、整组三源或运行时准入。outside为exterior再roof，合法qinghe.huichun_clinic/floor_1只选一楼，错误site/floor拒绝是元数据规则；planned路径及.import/PLANNED_UNBOUND不是安装或运行。224×240/region[8,8,208,224]/pivot[0,0]/unit1、footprint[432,80,208,224]、south door[528,288,16,16]及doorcell[33,18]保持；仅一层、bedNONE/restFORBIDDEN/stairnull。129可达格来自旧契约，本轮未运行碰撞或游戏；独立历史1映射正例/40mutation拒绝/6route控制含4拒绝不计为A205新测试。旧Ready不续发制作租约，后继76四海比较/楼梯字段勘误另审。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史；50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR75新增或修订文字（A90，2026-09-08历史；非当前租约）

## QINGHE-CLINIC-MAP-PROGRESS-A90 — progress only, no normative amendment

Current progress: `docs/design/QINGHE_CLINIC_STATUS_A83.md`. A90已完成回春堂外观、屋顶、一楼三源的来源与声明式绑定核对，独立REFUTE通过，root仅采用映射核对结论。默认层为exterior加roof，合法回春堂floor_1状态只选一楼；这是元数据验证，没有安装或运行这些切换。外观和一楼仍是A83保留的原始输入，屋顶仍为A87限定采用的精确PNG；本轮没有新增PNG或源采用。

画布224×240、region[8,8,208,224]、pivot[0,0]、unit1、world footprint[432,80,208,224]和south door[528,288,16,16]不变；仅一楼、床NONE、休息FORBIDDEN，不新增楼梯或二楼。计划路径和.import要求不代表已安装，129格可达数来自既有契约，本轮没有重跑碰撞或实机。 完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2独立未合并、A61历史HOLD保留。

The mapping is an outputs-only verification artifact, not a new catalog schema or runtime API. Removing this A90 capsule and restoring the A88 heading reproduces the entire baseline CONTRACT exactly. No geometry, collision, canonical state, IDs, reducer/RNG/save/crime or Human authority changed.

## Historical QINGHE-CLINIC-SOURCE-PROGRESS-A88 — progress only, no normative amendment


## A204 clinic limited roof source adoption history applicability

A204独立整合原PR74自身七文档/一提交；输入main acfc20322c60c8a0996ebee2fe3b1554e3880225 / tree 2afdad91ff0a94d3a32f55ffb6877e79f48d378c。PR104已于2026-09-13T09:32:43Z采用原73，原73于09:38:20Z关闭。保留A87/A88原65行及原74全部新增修订文字，main已采用的完整A203入口及当前两手册/A165限制不回退。实际本轮采用及原74处置见A204 DELIVERED.json，不预先声称合并。

A87历史限定采用单张回春堂屋顶源输入，精确PNG1924字节SHA 074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c、RGBA SHA 881d131489c59fb9e2e94248bf578c754bcfb449d755a1a3335fbe19a56c69f7；不扩为三源整组、完整权利、运行时或当前视觉采用。明确授权的RGB材质裁剪在两次原代码回放后使用，55原操作几何/顺序和18项RGB范围保持，6010允许像素RGB改变，47750固定像素/全部alpha/透明RGBA/84药盘周边保护背景保持；未读取原PNG或oracle像素作为制作输入。历史作者1颜色方案、6屋顶+2配套回放、13控制含11拒绝、6次查看；独立27最终控制含25拒绝、实际19屋顶回放包括编码器及反例工具重试；独立5原图+3最终查看及root4查看均是A87旧证据，不是A204新渲染/视觉审查。默认叠合只露窄立面，不证明入口、碰撞、屋顶切换或治疗玩法。A88只同步文档，旧Ready三源核对不续发生产租约；后继75独有绑定工作另审。224×240/region[8,8,208,224]、footprint[432,80,208,224]、南门[528,288,16,16]、单层、床NONE/休息FORBIDDEN/无楼梯无二楼保持。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR74新增或修订文字（A87/A88，2026-09-08历史；非当前租约）

## QINGHE-CLINIC-SOURCE-PROGRESS-A88 — progress only, no normative amendment

Current progress: `docs/design/QINGHE_CLINIC_STATUS_A83.md`. A87已制作并限定采用一张回春堂屋顶RGB材质候选：重复横纹对比减弱，原屋面明暗与药盘苔点保持；独立技术及原尺寸视觉审查通过。仅6010个允许像素改变RGB，47750固定像素、全部alpha和84个药盘周边保护背景保持。 精确PNG SHA `074069af224503c1b2716c440fb447a0a1e25d7d0c1f298bf437b598e082a66c`，1924字节；仅作为A17 Town回春堂屋顶后续源输入，不授予三源整组或运行时准入。

原55个绘制操作的几何和顺序、18个瓦纹操作的RGB范围保持；A87在两次原代码回放后使用明确授权的材质RGB裁剪，制作未读取原始PNG或oracleRGBA像素。药盘旁微小固定短亮段仍贴近物件，原尺寸视觉未见干扰性光晕或矩形补丁；默认叠合仅露出窄立面，不能证明入口交互、碰撞或屋顶切换。 下一有限任务是回春堂三源来源与绑定核对包：既有外观、一楼输入，加A87精确屋顶；核对canonical ID、路径、224×240画布、region[8,8,208,224]及单层语义。root先核对新基线和输入，再授予独立outputs-only租约；不重做已采用屋顶，不新增源像素，不从绑定清单推导整包准入。

Clinic canvas224×240, region[8,8,208,224], world footprint[432,80,208,224], south door[528,288,16,16] and single floor remain. Bed NONE/rest FORBIDDEN, no stairs or floor2. Source composites do not establish healing, rest or entry gameplay.

完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2独立未合并、A61历史HOLD保留。 A87作者1次颜色方案、6次屋顶及2次配套回放、13项控制（11项预期拒绝）、6次实际原尺寸查看；独立技术27项最终控制（25项预期拒绝）符合预期，实际19次屋顶回放含已记录的编码器和反例工具重试。独立视觉5次原图加3次最终图查看，root共4次查看。这些是A87历史证据，A88仅同步文档，没有重跑源制作、视觉、动画或游戏。

Removing only this A88 capsule and restoring the A86 heading reproduces the entire baseline CONTRACT exactly. No geometry/collision, ID/tag/Report/Event, reducer/RNG/save/crime or Human authority changed; this capsule grants no source-family or runtime lease.

## Historical QINGHE-CLINIC-MASK-PROGRESS-A86 — progress only, no normative amendment


## A203 clinic mask and production feasibility history applicability

A203独立整合原PR73自身七文档/一提交；输入main 28fe837c7452a4488865fd61aced22970a6e053f / tree 2fec2298ffce779a36144f0c4b606a66093919eb。PR103已于2026-09-13T08:33:19Z采用原72，原72于08:35:30Z关闭。保留A85/A86原42行及原73全部新增修订文字，main已采用的A83/A84和当前两手册/A165限制不回退。实际本轮采用及原73处置见A203 DELIVERED.json，不预先声称合并。

A85仅限定采用精确RGB范围规划，6010可改/47750固定，6094最终可见瓦纹扣除84保护背景，55原绘制操作中18个参与；mask53760字节0/255逐行编码SHA b3cf6787fea8fffc10eabaae7e0deaf7ea977abaa1d8589dda7362d812422d99，bbox[33,44,191,207]右下不含。统一改变操作20/21/22会侵入22/36/26个保护背景，完整药盘包围区[57,168,32,20]/[124,174,36,22]及苔点、几何、原绘制顺序、全alpha/透明RGBA/范围外RGBA保持。范围PASS不证明制作策略可行或视觉通过；受影响赋色必须保持，或先由root另审材质RGB裁剪机制，禁止隐式额外恢复primitive/放宽mask/全局调色/以原PNG替代重放来源。A85作者4次原RGBA复演17自检、独立6次屋顶复演76控制含52预期拒绝是历史；资格补充18控制只改内存字节未渲染，不计新复演。PREP错误序列化lease SHA f2726151aa3e0e4e24cb4874826cf3d216ed62e988409e61bea7d85dbfa8d6ac与最终纠正600b78551368089d80562b113aa10f571f32b8e0b7016f38fcb5807eb6e7d9c9并列保留，原断言正确不改写旧封包。A86只同步历史，无新PNG/屋顶源采用/运行时安装；旧Ready不续发生产租约，后继74独有工作另审。224×240/region[8,8,208,224]、单层低屋面、床NONE/休息FORBIDDEN保持；制药台/药盘不证明治疗或休息玩法。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR73新增或修订文字（A85/A86，2026-09-08历史；非当前租约）

## QINGHE-CLINIC-MASK-PROGRESS-A86 — progress only, no normative amendment

Current progress: `docs/design/QINGHE_CLINIC_STATUS_A83.md`. A85已完成并限定采用回春堂屋顶精确RGB修改范围：6010个可改像素、47750个固定像素，原55个绘制操作中18个瓦纹操作参与范围推导。没有新PNG、屋顶源采用或运行时安装。

直接统一改变瓦纹操作20/21/22的颜色会触及22/36/26个保护背景像素，共84个。必须保护两个完整药盘包围区[57,168,32,20]和[124,174,36,22]（xywh），以及苔点、几何、绘制顺序、全部alpha、透明RGBA和范围外RGBA。mask通过不证明统一改色可行，也不证明视觉通过；新租约须明确并验证仅RGB的范围裁剪，不能静默新增绘制操作或放宽范围。 下一有限任务是制作一张回春堂屋顶候选。root先核对最新基线与来源，再建立单独制作租约，明确保护背景的材质裁剪机制；完成独立技术及roof/default原尺寸视觉审查后，才能决定精确PNG源采用。不要重复已完成的范围规划。

Clinic canvas224×240 and region[8,8,208,224] remain. Bed NONE, rest FORBIDDEN, no stairs or floor2. Medicine preparation and drying trays do not establish healing or rest gameplay.

完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2独立未合并、A61历史HOLD保留。 A85作者4次原始RGBA内存复演、17项自检；独立REFUTE实际6次屋顶复演、76项控制（52项预期拒绝）均符合预期。这些是A85既有证据，A86只同步七份文档，没有重跑源图、视觉、动画或游戏验收。PREP误记lease SHA已由最终纠错说明更正，采用最终封包及资格说明。A82布庄R1屋顶和此前角色/有限源动画的限定采用保持。

Removing only this A86 capsule and restoring the A84 heading reproduces the entire baseline CONTRACT exactly. No geometry/collision, ID/tag/Report/Event, reducer/RNG/save/crime or Human authority changed; this progress capsule grants no production lease.

## Historical QINGHE-CLINIC-PROGRESS-A84 — progress only, no normative amendment


## A202 clinic source comparison history applicability

A202独立整合原PR72自身七文档/一提交；输入main 2b34be5ba1cdf1ffdab5124db0a53e2ec09573f4 / tree 01bfc9cb2c0d15846fb5717ac2357e13c3c305f3。PR102已于2026-09-13T07:43:25Z采用原71，原71于07:45:42Z关闭。保留A83/A84原23行及原72全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原72处置见A202 DELIVERED.json，不预先声称合并。

A83回春堂三张既有源只完成比较，外观/一楼保留后续输入，屋顶九组横向亮暗边过强需独立推导修改范围；没有新PNG、源像素修改或回春堂源采用。A84只同步上一轮证据，作者七次/七原图、独立视觉七次/七原图、root三次原图查看及技术30反例均为历史，不重跑或新增审图。技术七源/六authority/三条A42→A46字节来源/七处HTML原尺寸引用不是renderer重放、板内贴图或图像查看；HTML未浏览器展示。茶棚256×256与其余224×240原尺寸不缩放统一。九组primitive行y44/60/76/92及128/146/164/184/202、中央[40,102,144,14]仅为覆盖前诊断，不是最终可见像素或许可mask。保留全几何、轮廓、alpha、透明RGBA、苔点、晾药盘、单层低屋面和224×240/region[8,8,208,224]；床NONE、休息FORBIDDEN，制药台/晾药盘不是治疗或休息玩法。旧Ready不续发mask/源制作租约，后继73独有范围须单独审查；A82单张布庄R1有限采用不扩为全图组。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR72新增或修订文字（A83/A84，2026-09-08历史；非当前租约）

## QINGHE-CLINIC-PROGRESS-A84 — progress only, no normative amendment

Current progress: `docs/design/QINGHE_CLINIC_STATUS_A83.md`. A83回春堂外观、屋顶、一楼三源比较已完成，独立技术与原尺寸视觉复核通过；root仅采用比较结论：外观和一楼保留为后续原始输入，屋顶重复横向亮暗边过强，需另行规划有限RGB材质修订。没有新PNG、源像素修改或回春堂源采用。

下一有限任务由root在新鲜基线与输入核对后另立outputs-only租约，推导并独立审查回春堂屋顶精确RGB修改范围；范围未冻结或未审查前不制作新屋顶。保护全部几何、轮廓、alpha、透明RGBA、苔点和晾药盘。九组primitive行坐标仅为诊断，不是修改掩码。 Clinic canvas224×240 and region[8,8,208,224] remain; A42 bed NONE/rest implication FORBIDDEN, no stairs or floor2. Medicine preparation surface and drying-herb tray motifs are declarations, not healing/gameplay proof. Future mask review and future source production are distinct gates.

完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现；身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、runtime/Human NOT_RUN。A38.2独立未合并、A61历史HOLD保留。 A82限定采用的单张布庄R1屋顶和此前角色/有限源动画结果保持；不重做已完成素材。A83作者7次/7原图、独立视觉7次/7原图、root3次原图查看及技术30次实际反例均为上一轮证据，A84只同步文档，没有重跑源审查或游戏。

Removing only this A84 progress capsule and restoring the following A82 heading reproduces the entire baseline CONTRACT exactly. No geometry/collision, ID/tag/Report/Event, reducer/RNG/save/crime or Human authority changed. No successor dispatched by this capsule.

## Historical QINGHE-CLOTH-ROOF-R1-PROGRESS-A82 — progress only, no normative amendment


## A201 roof R1 and later limited visual adoption history applicability

A201独立整合原PR71自身七文档/一提交；输入main e14fa6f575f5a62d1214358885d31294eb9e73a8 / tree 979da411ca7950e9f89722a9cc41c27c9c801c2d。PR101已于2026-09-13T06:48:13Z采用原70，原70于06:50:33Z关闭。保留A82原33行及原71全部新增修订文字，当前两手册与A165限制不回退。实际本轮采用及原71处置见A201 DELIVERED.json，不预先声称合并。

A80视觉FAIL/source_adoption=false、A81制作/技术PASS但专门视觉NOT_RUN/root六次查看、A82后来独立原尺寸视觉PASS和精确R1屋顶PNG有限源采用是不同历史阶段；后者不改写旧封包、不授予全四图/全50PNG57bindings/运行时/Human通过。R1 PNG ddc29ee6b17698c7ad5661b9f4aedff3749ea78ee92adfb680d3bd7f0d588d1d / RGBA d53cfb902d294e6d5d72ad1dc3ebf3add9cad8933c3e340cfbf662c0a5c7688b，224×240/region[8,8,208,224]；原32,672像素RGB范围和相对失败A80的y≥147下部9,664像素约束仅为历史，不续发租约。60原等色边界38保持相等、22许可侧差异是诊断，不是全部RGB不变要求或扩大mask；全alpha/透明RGBA、完整雨篷3520像素含890背景、三配套输入及161几何记录保持。A82的遮蔽解读仅属当时有限视觉结论，不是物理光照或当前新审图。下一回春堂Ready为历史，后继72全部独有工作须单独审查；本轮只核对文档与证据完整性，不新制作、重跑封存代码或新增视觉通过。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR71新增或修订文字（A82，2026-09-08历史；非当前租约）

## QINGHE-CLOTH-ROOF-R1-PROGRESS-A82 — progress only, no normative amendment

Current progress is `docs/design/QINGHE_CLOTH_ROOF_STATUS_A82.md`. A81已制作一张布庄屋顶R1并通过独立技术/来源复核；A82新增专门原尺寸视觉审查通过，root现仅采用精确R1屋顶PNG作为后续A17限定源输入。下半坡亮带和明暗反转已消除，左雨棚暗部与既有横梁/悬布形成可读遮蔽；这不授予全四图、全50/57、运行时或Human通过。

下一有限工作是回春堂外观/屋顶/一楼三张既有224×240源的原尺寸材质、光向和来源比较；root在下一次精确基线/输入/所有者核对后另立fresh outputs-only租约。布庄三配套原图保持已比较的后续输入，完整四图/目录准入仍未授予；不重做本轮已采用的屋顶或已完成角色来源/动画。 本轮审查同一A81屋顶R1，没有重制素材、运行时安装、新GUT、动画、玩家闭环或Human验收。A81技术复演与负例是已完成的源证据，不计为A82新执行。 Original224x240 canvas, region[8,8,208,224], qinghe.yunshang_cloth binding, all geometry/alpha/hiddenRGBA and complete awning remain unchanged. A81 versus A46 obeys original32672 RGB mask; versus rejectedA80 obeys lower9664 mask. The60 original equal boundary pairs are a continuity diagnostic, not blanket immutability of permitted exterior-side RGB. Original awning pixels remain fixed; actual1x visual coherence is a distinct gate.

完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、Human NOT_RUN；A38.2独立未合并，历史A61 HOLD保留。 Three companion inputs remain exact prior inputs. No implicit whole-family/full-catalog/runtime adoption follows a roof-only decision. Historical actor/native source evidence and prior rejection records remain valid within their original scopes.

This capsule records progress only. Removing it and restoring the immediately following A80 heading reproduces the entire baseline CONTRACT exactly. No normative permission, geometry, collision, nine-actor/eight-state, ID/tag/Report/Event, reducer/RNG, crime/save or Human gate changes. This status capsule dispatches no writer or successor.

## Historical QINGHE-CLOTH-ROOF-PROGRESS-A80 — progress only, no normative amendment


## A200 cloth comparison and rejected roof history applicability

A200独立整合原PR70自身七文档/一提交；输入main f3b1d0f4bebc53146578f33a4303f898e5060f71 / tree cff282748289db8cadb6d7a228efec707751a0fb。PR100已于2026-09-13T05:53:15Z采用原69，原69于05:55:13Z关闭。保留A80原50行、原70全部新增修订文字及A79/A80对照、失败候选、复看和修订pin；当前两手册与A165限制不回退。实际本轮采用及原70处置见A200 DELIVERED.json，不预先声称合并。

A79仅有限比较采用，A80屋顶机械/来源PASS与原尺寸视觉FAIL/source_adoption=false分别保留，root初看与复看更正不相互覆盖。下层横向亮带和连续屋面光向反转的历史拒绝不被样本数字、94色或hash一致改判；上部留作候选不等于局部源采用。原A46导出32,672像素RGB许可及相对失败A80的y≥147下部9,664像素约束仅属历史后继范围，不续发制作租约；雨篷[68,174,88,40]、890背景像素、60对等色边界、全alpha/透明RGBA、224×240/region[8,8,208,224]和三配套源保持，y180以下不改不是原租约要求。旧修订Ready不重开作者，后继71结果须单独审查；本轮仅文档/证据完整性，不新看图改判、不重跑封存代码或生产像素。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR70新增或修订文字（A80，2026-09-08历史；非当前租约）

## QINGHE-CLOTH-ROOF-PROGRESS-A80 — progress only, no normative amendment

Current progress is `docs/design/QINGHE_CLOTH_ROOF_STATUS_A80.md`. A79已完成云裳布庄四张224×240既有输入的材质、光向和来源对照，独立技术与原尺寸视觉审查通过；root仅采用比较结论：外观/一楼/二楼保留为后续原始输入，屋顶需要有限RGB修订。A79没有产出新屋顶或授予四图完整源准入。 A80已实际生成并封存一张屋顶候选；独立技术/来源机械检查通过，独立原始尺度视觉审查FAIL。root据下层亮带及同一屋面内的光向反转拒绝采用此图，原始源和失败封包保持。 The A79 comparison decision and any actual A80 source disposition have separate exact pins; neither is runtime installation, full-package admission or Human Acceptance.

下一有限源任务为另立fresh outputs-only租约修正下层屋面：保持已改善的上部候选供后续对照，使用原许可范围内的下部RGB解决横向亮带与无结构依据的光向反转；独立技术/原尺寸视觉再审后才可能采用。y180以下不改只是失败候选的做法，并非原租约要求；雨篷、alpha、原掩码和几何不放宽。 Preserve original224x240 canvas, region[8,8,208,224], canonical qinghe.yunshang_cloth binding and complete alpha. Roof RGB scope is computed from the exact old input, excludes the entire awning[68,174,88,40] and its890 roof-background pixels; actual1x roof/default-composite continuity remains mandatory. Nominal stairs[184,40,16,16] and historical art[186,42,16,16] are distinct and unchanged; onlyfloor1/exterior have the clear south door, floor2 retains its solid boundary.

完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、Human NOT_RUN；A38.2独立未合并，历史A61 HOLD保留。 后续继续当前消费者的具体剩余建筑/居民来源与材质核定；不重复A79对照、A77三角色图或A78原生源动画审查。战斗HUD/新头像与茶棚跨场景材质矩阵是独立消费者，不计入Town50/57。 Existing A78 actor source adoption and native source animation are historical completed evidence, not a new runtime test in A80.

This capsule records progress only. Removing this capsule and restoring the immediately following A78 heading reproduces the entire A78 CONTRACT exactly. No normative source permissions, full-pack order, geometry, collision, nine actors/eight states, ID/tag/Report/Event, reducer/RNG, crime, save or Human gate changes. The status capsule itself does not authorize pixel production, runtime implementation or successor dispatch.

## Historical QINGHE-ACTOR-CANDIDATE-PROGRESS-A78 — progress only, no normative amendment


## A199 actor and native animation history applicability

A199独立整合原PR69自身七文档/一提交；输入main c393d428f2cdd51086e1ceb539019b655cd9bd70 / tree a33b672658b78b8843fff6f969ad172428de9442。PR99已于2026-09-13T05:03:56Z采用原68，原68于05:06:05Z关闭。完整保留A78原59行、原69全部新增修订文字及A77/A78来源和审查pin；当前两手册与A165限制不回退。本轮实际采用及原69处置见A199 DELIVERED.json，不预先声称合并。

A77三张派生PNG的技术/静态证据及A78 source-viewer原生动画限定采用均为2026-09-07/08历史；不重发制作或当前权利/视觉/运行时批准。A77原0时序观察/DEFERRED与A78后续限定采用分别保留；1000×720 source-viewer三秒153帧/26采集调度掉帧/3672配对与03→00观察，不等于真实游戏旅程、640×360 PNG普通多帧、每帧物理120ms、长期性能或Human通过。三张PNG/21源22uses/12零cell及[8,0,32,48]/dy0/完整RGBA不改；旧云裳四图Ready不启动新作者。本轮仅文档与证据完整性复核，无新截图/播放/制作/实机。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，旧未合并仅属历史，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、完整场景可读性/整体美术/Human未验收；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR69新增或修订文字（A78，2026-09-08历史；非当前租约）

## QINGHE-ACTOR-CANDIDATE-PROGRESS-A78 — progress only, no normative amendment

Current evidence is `docs/design/QINGHE_ACTOR_CANDIDATE_STATUS_A78.md`. A77已实际产出陈羽/阿禾两张32×48静态与一张128×384陈羽动作图，独立技术和静态视觉通过；A78新增真实Godot窗口的原尺寸多帧动画审查通过。root现限定采用这三张派生来源；完整50/57来源目录、运行时和Human仍未通过。 The exact three derivatives are now adopted only as bounded source inputs after completed independent review; no runtime, full-pack rights or Human gate is waived. A76's exact21 raw-source eligibility remains the sole current authorization for their bounded production. The A76 section below records its publication-time NOT_PRODUCED state and does not restart production.

The actual derivation retains source window[8,0,32,48], translation[-8,0], pivot[16,44], allRGBA/props/shadows,21uniqueinputs/22celluses and12zeroidle cells. A77 technical/static PASS is supplemented by A78 actual native source animation evidence; controlled-clock JavaScript remains technical evidence only. 三图制作及限定技术/静态/原生动画审查已完成，不再派发同一制作或重复验收。下一有限源工作为云裳布庄四张既有224×240输入的原尺寸材质/光向与来源对照，明确逐项保留或修订依据；另立fresh outputs-only租约，保持当前几何与权限。

This paragraph changes progress only. All normative text below the historical progress capsules, including nine actors, eight states, A76 source-choice clauses, canonical site/floor/cell, full-pack ordering, geometry, current permissions, reducer/RNG/Report/crime/save and old A16 receipts, is unchanged from A76. 完整50PNG/57bindings的source/rights/catalog仍OPEN，production pin为空，A1 loader未实现。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、Human NOT_RUN；A38.2独立未合并，历史A61 HOLD保留。

已定位的17个旧建筑和7个其余居民输入仍待当前材质/身份/完整权利核定；可另立不依赖动画工具的有限源审查。战斗HUD/新头像和茶棚材质对照是独立消费者，不计入Town50/57。 Scope-specific source production, full-source adoption and runtime implementation still need their own exact consumer and lease. No capture, source pixel, portrait, ID/tag or gameplay mutation is authorized by this status update.

## Historical QINGHE-SOURCE-ELIGIBILITY-A76 — selected raw inputs for later candidate production


## A198 selected source eligibility history applicability

A198独立整合原PR68自身七文档/一提交；输入main `a0913236c0d30a5da632445c59b0a8cf7b490cc6` / tree `608918b5318ed867a9af86e3c5e4ee3e48aac50e`。PR98已于2026-09-13T04:10:21Z采用原67，原67于04:12:28Z关闭。保留A76原76行、全部新增或修订文字及A75/A76来源pin；当前两手册和A165限制不回退。实际本轮采用与原68处置见A198 DELIVERED.json，不预先声称合并。

A75的52帧fit规划与A76的21个A56原始输入eligibility仅为2026-09-07限定历史决定，不自动续发当前制作授权：21源/22次cell使用、两张32×48静态和一张128×384 sheet规划分别标注；52不是新PNG数或328战斗帧。历史lossless窗口[8,0,32,48]、dst(x,y)=src(x+8,y)、dy=0、完整RGBA/12零cell/方向时序与越窗非零即停保留，历史NOT_PRODUCED按当时状态解释，后继派生证据须单独采用。本轮只整合文档，不制作/安装像素、不复跑封存代码、不新判法律权利或视觉。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。Town/Journal/battle身份HOLD/MISMATCH、阿禾头像MISSING，旧来源eligible不等于runtime admitted；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR68新增或修订文字（A76，2026-09-07历史；非当前租约）

## QINGHE-SOURCE-ELIGIBILITY-A76 — selected raw inputs for later candidate production

Read `docs/design/QINGHE_SOURCE_ELIGIBILITY_A76.md` for exact21 raw PNG pins, standalone SVG/generator lineage evidence, A75 fit findings and the bounded root eligibility decision. A75来源选择与52帧适配规划已完成，独立技术REFUTE和原始尺度视觉审查通过；52/52完整RGBA适合[8,0,32,48]源窗，y不变。 A76根据独立来源证据限定选择21个A56原始输入（陈羽20帧、阿禾south idle 1帧），仅eligible用于后续Town候选制作；不采用任何未生成派生PNG。

Only the Chen/A He source-selection clauses in the nine-actor table and player source paragraph below are amended. A16 NPC/player/static choices are unselected for this modern family but their historical receipts and single-idle scope remain unchanged. Other seven residents, nine ordered roles/sites, eight ordered player states, binding schema, 32x48/pivot[16,44] geometry and all full-package gates remain unchanged. Eligibility is not derived-source acceptance or runtime admission; no new canonical occupation/prop identity is inferred.

Future transform is exclusively source window xywh[8,0,32,48], x minus8, dy0, pivot[24,44] to[16,44]; preserve all RGBA/shadow/prop pixels, no resample/recolor/repaint/new mirror. Chen20 frames plus A He1 yield21 unique source inputs and22 cell uses in3 PNGs, all NOT_PRODUCED here. Twelve unused idle cells in the future128x384sheet remain zero RGBA. 下一有限任务是另立outputs-only租约制作三张PNG：陈羽/阿禾32×48静态与陈羽128×384动作sheet；随后独立派生像素和实际1×动画审查。须先消费A76最终handoff/READY_SOURCE_BATON，核对exact HEAD/tree、所有者和新输出目录；本文不启动作者。

完整50PNG/57bindings的source/rights/catalog仍未闭合，A17 production pin为空、A1 loader未实现。A38.2分离22/100与未来72/157仍独立；局部源选择不释放运行时。人物身份HOLD/MISMATCH、阿禾头像MISSING、整体美术NOT_ESTABLISHED、Human NOT_RUN。 Actual animation/runtime/gameplay are NOT_RUN; no input, camera, collision, Report/Event, ID/tag, reducer/RNG, crime, save or Human change. A69/A71/A72/A73 bounded sources and A74 identity-comparison evidence remain complete; historical instructions below are context and cannot reissue those tasks.

## Historical QINGHE-ART-IDENTITY-PROGRESS-A74 — current evidence, unchanged admission

| 0 | npc.qinghe.chen_yu | player | chen_yu_silhouette.png | live accepted player coordinate | A76 selects A56 frames/chen_yu/idle_south_00.png for the later static candidate; exact pin and20-frame player selection in docs/design/QINGHE_SOURCE_ELIGIBILITY_A76.md. A16C NPC and player idle remain historically eligible but unselected; no tenth actor or derived/runtime admission. |

| 3 | npc.qinghe.a_he | resident | a_he.png | qinghe.east_teahouse/floor_1/[49,10] | A76 selects only A56 frames/a_he/idle_south_00.png for a later static candidate; exact pin in docs/design/QINGHE_SOURCE_ELIGIBILITY_A76.md. A16C static remains historically eligible but unselected; no A He animation binding or derived/runtime admission. |


A76 selects the independently reviewed A56 modern raw20-frame option, with exact PNG pins and source evidence in `docs/design/QINGHE_SOURCE_ELIGIBILITY_A76.md`: south/west/east/north map to down/left/right/up, one idle_00 at0ms plus walk_00..03 at120ms per direction. The other12 Chen idle alternatives are preserved but unused. The future128x384sheet uses four columns/eight rows with12 zero-RGBA unused idle cells; source window[8,0,32,48], x-8/dy0 and pivot[16,44]. The three-PNG candidate and actual animation review are NOT_PRODUCED/NOT_RUN at A76; only raw-input eligibility for a separate production lease is granted. This does not extend the historical A16 receipt described next.


## A197 HUD and identity evidence applicability

A197独立整合原PR67自身七文档/一提交；输入main `8c0e37e1e70ab08e7ad149bf517b8136c7f7cae5` / tree `3edff4637e7a9cf5f39ff35834b5aa4582299b89`。PR97已于2026-09-13T03:15:19Z采用原66，原66于03:17:29Z关闭。保留A74原45行、HUD源与身份对照pin及原67全部新段落；当前两手册和A165限制不回退。实际采用与原67处置以A197 DELIVERED.json为准，不预先声称合并。

历史HUD源采用和身份对照通过不代表身份统一：HOLD/MISMATCH/MISSING、26输入/12代表图/四板的观察范围保留，不扩成20/328全帧。Town32×48、Journal旧图、计划A16C、战斗48×48与头像须分别标注；旧52帧来源选择Ready不发新制作/裁切/缩放租约。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。本轮纯文档，不安装源像素或新增视觉/Godot/原生/Human结果；PR51原640×360 PNG普通多帧/视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR67新增或修订文字（A74，2026-09-07历史；非当前租约）

## QINGHE-ART-IDENTITY-PROGRESS-A74 — current evidence, unchanged admission

Read `docs/design/QINGHE_ART_DELIVERY_STATUS_A74.md` for current source and identity-comparison status. A73六态HUD源（normal/focus/pressed/disabled/danger/success）已限定采用，独立源与原始尺度视觉审查通过；作者及审查已STOP。40×40RGBA画布、24×24区域[8,8,24,24]，四边8px九宫格边距相对于裁出的区域。 A69 teahouse, A71 terrain and A72 life icons remain adopted as bounded sources. The A73 nine-patch margins apply to the cropped24x24region, not the padded40x40canvas; no runtime control or layout admission is implied.

A74陈羽/阿禾身份对照已完成，独立源索引/单元与原始尺度视觉审查通过；root仅采用比较/规划证据。人物跨场景身份仍HOLD/MISMATCH，陈羽主色/发式/比例、阿禾绿衣与棕布差异及已知头像MISSING保留。 The identity matrix documents actual Town dense32x48, separate legacy Journal, planned A17 inputs, admitted A60 battle48x48 and legacy/missing portraits. Representative native cells and their evidence do not approve identity continuity, canon, rights or all animation frames; no silent crop/rescale/rebase is permitted. 下一有限任务是陈羽/阿禾来源选择与32×48适配方案：核对52个既有待机/行走源帧的来源、边界和枢轴，显式处置旧A16候选；裁切、重画和新头像须另立租约。

完整50PNG/57bindings的source/rights/catalog仍未闭合，A17 production pin为空、A1 loader未实现。A38.2分离22/100与未来72/157仍独立；局部源采用不释放运行时。整体美术NOT_ESTABLISHED，Human NOT_RUN。 BattleHUD layout/new portraits and teahouse material comparisons are separate pending consumers. Existing A17 order, canvas/region, public bindings and complete-admission body below are unchanged. Historical progress is contract-time context; completed steps must not be reissued. No API, runtime, pixel, topology, collision, reducer, RNG, save or Human gate changes.

## Historical QINGHE-SOURCE-PROGRESS-A72 — bounded source status, unchanged admission


## A196 source progress applicability

A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。

A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原PR66新增或修订文字（A72，2026-09-07历史；非当前租约）

## QINGHE-SOURCE-PROGRESS-A72 — bounded source status, unchanged admission

Read `docs/design/QINGHE_ART_DELIVERY_STATUS_A72.md` for current source evidence and dispatch state. A71 R1 completed six native terrain-category sources under the existing A17 geometry; independent source and native visual reviews passed, including the finite road contrast repair. The original A69 teahouse derivation is also complete. These are source-only inputs, not a full A14 candidate, source-rights catalog or runtime installation.

A72 八个原生生活图标及独立 source REFUTE、原始尺度视觉复核已完成源限定采用；该批作者和源审查租约 STOP。 下一有限源任务为六个现行40×40 HUD状态（normal/focus/pressed/disabled/danger/success），24×24内容与既定nine-patch边距不变；旧96×32面板不能直接替代。 Existing A17 category order, canvas/region geometry and public binding schema below remain unchanged. Native life icon content may include transparent holes inside its region; literal zero RGBA outside the region is the selected source-authoring requirement. A buff icon does not implement buff gameplay. Older A16S64x64 icons and96x32 HUD panels remain direction/source references subject to explicit native production or reviewed derivation, never silent resize or transferred rights.

完整50PNG/57bindings的source/rights/catalog仍未闭合，A17 production pin为空、A1 loader未实现。A38.2分离22/100与未来72/157仍独立；局部源采用不释放运行时。整体美术NOT_ESTABLISHED，Human NOT_RUN。 Separate battleHUD/portraits and identity/material comparisons remain pending. Historical A70/A68 source instructions below are retained as contract-time context; completed steps are not fresh leases. No API, runtime, geometry, topology, collision, reducer, save, catalog pin or Human gate is changed by this progress entry.

## Historical QINGHE-ART-PROGRESS-ENTRY-A70 — source status at A70


## A195 art entry applicability

A195完整采用原PR65十路径的历史美术入口与参考内容；输入main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。A194已实际合并PR95并关闭原64。两手册同步既有PR87 `69ceefbfbb6c9591723312e84be0a2b74ceb4583` 的后续标准及A165 HOLD/sourcefalse；原A70被修订段落另存历史，原方向PNG/prompt逐字节保留。本范围已由PR96实际采用，独立审查与交付详情见当前EXEC_PLAN及A195 DELIVERED.json。

两手册此前未在main，本轮只选择87的这两个文档路径；历史A64/A60采用描述属于当时候选谱系，不能推断其运行时由本批进入main。当前layout ledger、精确消费者、完整source/rights/catalog、空production pin与A1停止线保持。A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不可混同；旧六地形Ready、A69源限定采用和输出目录不激活新租约。原生640×360 PNG普通多帧、视觉/Human仍NOT_RUN；本轮无Godot/像素生产或运行时改动。

## A70 original contract addition (historical; no current lease)

## QINGHE-ART-PROGRESS-ENTRY-A70 — current source status and art manual entry

Read `docs/design/QINGHE_ART_DELIVERY_STATUS_A70.md` together with the versioned four-game direction/execution manuals. A69 has completed A68 section4: three exact derived source rasters, six unchanged masters, independent source REFUTE and native-size visual equivalence adopted as source only. The A68/A65 sections below retain their contract-time instructions; their completed source steps are not new leases.

Current Ready is the six native32x32 terrain-category sources in the existing complete A14/A17v2 50PNG/57binding consumer, after A70's exact slot inventory identified incompatible older extension atlases. This is a bounded source lease only, using existing geometry and separate source/visual review; no arbitrary crop/rescale of A47/A48 is granted. The new teahouse supplies only three prospective architectural inputs; old family existence and technical geometry do not establish current art/rights approval. Battle HUD/portraits and cross-scene identity/material comparisons are distinct pending prototype deliveries, never Town-pack coverage. A70 registers existing concept bytes as reference only, adds no runtime pixels, API/schema, production pin or loader authority, and does not change the A68 full-pack stop line or separate A38.2 extension. Whole-art NOT_ESTABLISHED; Human NOT_RUN.



## QINGHE-TOWN-RUNTIME-ADMISSION-A68 — source derivation before complete admission

`docs/design/QINGHE_TOWN_RUNTIME_ADMISSION_A68.md` records the historical A66 teahouse source specification with the existing A14/A17 v2 complete50PNG/57binding route. Its separately leased source consumer would derive exactly three source-only building rasters from six pinned original components: exterior plus exterior door, roof plus sign, floor1 plus interior door. No partial production pack, runtime writer, new schema, production approval pin or loading branch is authorized. Main now contains frozen A38.2 detached22PNG/100binding validation; combined72/157 runtime admission remains unimplemented. Neither route can consume this embedded connector/sign family as separated extension art.

Keep exact geometry, gutters, opaque roof, unchanged pixel composition and source rights limits; reject context/HUD/labels/actors from derived pixels. Only complete source/rights closure, all existing candidate/catalog/independent-review gates and a later exact isolated implementation lease can release full Town/Journal binding. That later renderer draws embedded teahouse connectors exactly once and falls back atomically to the complete old view on failure. No input, camera, collision, Report/Event, ID/tag, reducer/RNG, battle/crime or canonical/save changes arise. A66 closes source design only; runtime/gameplay/Human remain separate.

The A194 applicability section controls current status: old Ready/output proposals are historical only, with no active source or runtime lease. Fresh current layout, source/rights, historical/material references and exact consumer checks precede any future production.


## QINGHE-TOWN-TEAHOUSE-PROTOTYPE-A65 — source prototype only

`docs/design/QINGHE_TOWN_TEAHOUSE_PROTOTYPE_A65.md` records the bounded historical visual source consumer for the existing `qinghe.east_teahouse`. It freezes Town geometry, roof/default and floor transitions, original-scale proof views and the independent review envelope. This is not an admitted runtime resource schema, a partial A14/A38.2 bundle, a new map framework, or a replacement for the existing engineering Town renderer and detached A17 admission gate. Current complete-bundle validation and all A43/A46 source-only restrictions remain unchanged.

Only a separately leased outputs-only source prototype may be produced. Before any later product installation, require accepted source/provenance and a synchronized explicit consumer contract with its own isolated implementation and tests. A64 battle geometry and Town geometry remain distinct; battle textures must not be resized into the Town. No Report/Event, actor interaction, input, ID/tag, reducer/RNG, crime, canonical/save, camera or collision authority changes in this contract batch.

The A193 applicability section supersedes historical dispatch language only. Publication preserves the original geometry, source pins and falsifiable gates; no old author lease is activated and no PR62 runtime adoption is implied. Before new production, reconcile the current exact layout and historical/material reference authority under a fresh lease.


## QINGHE-TOWN-SUBMAP-1 public seam（ADR-0015）

ADR-0015 取代 ADR-0007 对 `tile.qinghe.town` 的 macro-only 选择，也取代 ADR-0013 把 Town 限定为
projection/playtest 的范围上限。`tile.qinghe.town` 仍是唯一 canonical world-tile identity，并同时标识**恰好一张**
手工、可自由步行的清河镇 sub-map；不创建第二个 local identity、通用 `LocalMapSpec`、generator、seed/delta 或第二张地图。
现有 `SkeletonQingheTownScreen`、`QingheTownLayout` 和 `location_projection` 是迁移候选，不得仅靠改名宣称 local map 已完成。

### presentation 与 canonical owner

- Town screen 只拥有 input/focus/local coordinate/cutaway/animation 等 presentation state，只发 intent。Main 重新验证 intent，
  调用已声明的 authority，并把 committed receipt 或 immutable Report 投影回屏；屏不得直接 mutate GameState、resolve battle、
  commit crime 或复制 travel/law/save 算法。
- `player_tile` 是 world location authority；在镇内恒为 `tile.qinghe.town`。GameState 是 durable town/NPC/building/event/crime
  facts 的唯一 owner，所有变更必须经 validator/ledger → `WorldDelta` → `Reducer.apply`，提交后由现有 save authority 持久化。
- 本 contract packet 不新增持久字段。后续若引入 durable town shape，必须同棒更新 schema、save version/migration、
  producer/consumer CONTRACT 与 cold-reload tests。未授权前 local position 可在冷启动回到声明入口，但 durable gameplay facts
  不得随屏重建而丢失。

### Following A1：日程与阿禾茶食

- GameState schema 2 新增且只新增严格顶层 `qinghe_town={schema_version:1,a_he_tea_last_day:int}`；键集不得扩张，
  `a_he_tea_last_day` 初值为 -1 且不得晚于 `current_day`。Save envelope v7 的专用、幂等 v6→v7 状态迁移只接受
  root schema 1 或已迁移 schema 2，深拷贝并补这一子树；既有坏子树、坏 day 或未知 root version 原子拒绝。
  v1→v6 的历史补缺默认值必须排除 `qinghe_town`，不得把该迁移偷跑到更早版本步。
- canonical day 的 presence 是零 RNG 纯查询：`npc.qinghe.a_he` 与 `npc.qinghe.lin_wan` 每日出现，
  `npc.qinghe.lu_qing` 仅奇数日出现；现有另外五个 presentation-only anchor 不受日程过滤。Town 只在消费
  `QingheTownLayout.visible_npcs` 后过滤这三个 public-safe ID，不创建通用 schedule framework 或新 NPC state。
- `plan_a_he_tea(state)` 只在非终局、玩家位于 `tile.qinghe.town`、有至少 1 份既有 `commodities.grain`、温饱未满且
  当日尚未饮用时返回精确 DTO：`{pre_state_hash,current_day,grain_before,grain_after,satiety_before,satiety_after,
  last_day_before,last_day_after,deltas}`。`satiety_after=min(100,satiety_before+20)`；不推进 day、不掷 RNG。
  `deltas` 必为顺序固定的三条预计算 `set`：粮 -1、温饱 +20（封顶）、当日锚点，路径均经
  `WorldDelta.join_segments` 生成。
- Town 只发零参数 `a_he_tea_requested()`，按钮仅接受真实 bool availability。Main 仅在当前真实 Town screen 处理；其他路由直接拒绝。Main 必须从 live state 重规划，校验 plan 形状、pre hash、逐字段相等，
  恰经一次 `Reducer.apply`，再校验完整 GameState 与三项 postcondition。随后先把 candidate（含既有实例化 world RNG
  的同值 cursor snapshot）交 `SaveManager.save`；仅存盘成功才提升为 live state 并发 committed receipt。
  本交易不得调用 `_persist`。资格、形状、stale/tampered/replayed plan、终局、异地、无粮、同日重复、温饱已满及
  JSON round-trip 不保真均在写盘前拒绝，保持 live StateHash、既存存档槽字节、最后 committed receipt、
  `world_rng_cursors`、实例化 `_world_rng` 游标及当前路由不变。保存执行失败不提升 live state、不产生新 receipt。
  临时写入失败时既存槽不动，但可留下未提交 tmp；轮转开始后的 I/O 失败沿用 core 逐槽恢复协议，槽名与历史代数
  可能变化，不承诺逐槽字节回滚。既有可读 committed 档由 `load_latest` 回退恢复，不将此声明为任意断电、磁盘故障
  或外部权限变化下的持久性保证。拒绝只刷新现有 Town 的可用性，不创建或切入 Town。
- presence 仅消费 canonical day；缺失或错误类型、负 day 不产生上述三名 scheduled NPC，不能由缺失的按钮字段
  伪造 day 1。HP=0 且温饱>0 的力竭与温饱触底终局不同，不以 `can_act` 代替茶食终局守卫。

#### Following A8：Town 生活 Journal 与普通市场

- Town Journal 恰新增第五个 `生活` page。Main 独占组装只读 `living` DTO：当前气血/温饱/铜钱、可装备/可服用数量、
  既有茶食/客栈休息/西门报价、普通市场 BUY/SELL rows 与瞬态 committed receipts。Journal 不加载目录、不重算价格、
  不调用 reducer/save，也不从 sprite/tile 推断可用性；异常或缺字段 row 省略而不是猜测。
- Town 只把当前 projection-local locality 合入 DTO。普通市场必须同时满足有效 Town projection、
  `site_street/floor_exterior`、`near_kind==market` 与 authored market point 严格距离 `<58`；Main 在每次 intent 时再次查询
  live Town。Journal 只允许 `BUY`/`SELL` 加非空 item id，并用 single-flight latch 防重复；隐藏 page、错误 locality、
  非法 side/item 或重复 signal 均零 intent/零 canonical mutation。
- Main 收到市场 intent 后只信 live state 与只读 item/crime catalog：复用既有 `SkeletonMarket.plan`、完整 plan 校验与
  一次 `Reducer.apply`，不接受屏上传入 price/quantity。完整 candidate 必须含当前 world RNG 的同值 cursor snapshot，先经
  `SaveManager.save`；仅成功才提升 `_state` 与 transient market receipt。保存失败必须保持 live StateHash、
  全部 RNG cursor、旧 receipt、当前 screen 与 Town 坐标不变，并重新开放同一有效 action；同一 pre-state retry 恰提交一次。
- refresh 不替换 Town screen，因此 local position 保持。可见 Journal refresh 按稳定 semantic action key 恢复焦点；原 action
  消失时落到首个仍 enabled/visible 的 action，再无 action 才落到导航；隐藏 refresh 不抢焦点。语义 `ui_cancel`（包括
  `InputEventAction`）与 raw Tab/Escape 只关闭 Journal，不发 gameplay intent 或改变 local/canonical state。
- 原生 640×360 下 Journal panel 必须保持精确 568×304，裁切宿主并只允许 living content 纵向滚动；回执显示最近三条、
  每条最多 96 字符且去除换行，底部 log 单行最多 72 字符并 ellipsis。布局收口只影响 presentation，不可截断 canonical receipt、
  改写存档或让屏上文本成为 gameplay authority。market receipt 不持久化，cold reload 只从 durable state 重建 rows。
- 本 seam 不新增 GameState/save 字段、RNG stream、content/ID/tag、物价、buff、第二套 market/food/rest/travel authority，
  也不声称 durable housing、完整衣食住行、美术素材准入或 Human Acceptance 已完成。

#### A26：清河烧饼交易、食用与保存原子性

- A26 在后续独立 seam 新增唯一普通食物 `item.consumable.qinghe_shaobing`；A8 的“本 seam 不新增内容”
  仍是 A8 历史范围，不得拿来否认 A26。烧饼的 `hp=4`、`satiety=20`、base 15 与清河 live quote
  bid 13 / ask 17 只来自 loot item + 既有 market formula；Town/World 仍只发 `side+item_id`。
- Main 的 consume DTO 是严格十五键：既有 `id/display_name/heal/satiety/usable/count/waste/
  satiety_waste` 加 `is_food/hp_before/hp_after/hp_cap/satiety_before/satiety_after/satiety_cap`。
  Main 从 live state 与现有 `heal_deltas`/`satiety_deltas` 得出前后值、封顶与浪费；屏只选中心文案，
  不读取内容、不做夹取、不把 `food` 变成规则。
- 食用事务只收 live `item_id`，用 transient `_consume_pending` 防同一事件轮重复。Main 重新查目录与持有量，
  复用 `consume_deltas`，严格校验库存扣减后按 hp→satiety 排列的有效 legs，恰一次 `Reducer.apply`。
  candidate 在 live `_state` 与旧回执尚未提升时先经 `SaveManager.save`；只有保存成功才提升 state、补
  post hash、发布二十键瞬态回执并刷新原 Town 实例。失败必须保持 live StateHash、save bytes、RNG
  cursor、旧回执、屏和 Town 坐标不变，再 deferred 释放 latch。
- 买与吃是两次明确、串行、各自原子的玩家动作。冷读档只恢复 coin/inventory/hp/satiety 的 durable
  结果；market/consume receipt 与 latch 均不持久，不得重放动作。
- 双维全满时按钮 disabled，直接 intent 在 reducer/save 前拒绝；一维已满仍可原子扣一件并推进另一维。
  absent catalog/ownership、stale row、钱不足、terminal、坏内容、Reducer/save failure 都 fail closed。
- A26 不新增 schema/save version/RNG/stock/buff/status/timer/day advance/overnight/housing/art/animation。
  persistent/combat buff 与 durable food history 明确 `NOT_IMPLEMENTED`。

### 最小 town seam 与生活密度

- Ready seam 必须先消费一份按本 contract 的 map-lab/art admission 规则通过的 `present-map` 布局 receipt，并落实为
  skeleton-owned、清河专用的显式 world-space geometry artifact。地图边界至少一轴必须大于原生 640×360 viewport，
  相机跟随玩家，玩家可跨越至少两个连续 viewport 区域抵达不同街区；现有 `MAP_SIZE == Vector2(640, 360)`、全镇同屏的
  `QINGHE-DENSE-PROJECTION-A` 是 negative control，单纯复用既有自由移动、碰撞、六门、两层和 NPC focus 或改名不得过门。
  在新布局上还必须证明现有六栋建筑可达入口、云裳布庄与四海客栈至少两层、同层 NPC 可见/可聚焦；楼层切换必须
  在同帧同步碰撞、可见与 focus 集。缺失/非法 town context 或 `player_tile != tile.qinghe.town` 时 Town projection
  fail closed，不得用默认值假装在镇内。
- 后续 bounded living-town seam 才可把 canonical day 驱动的 NPC presence/schedule 与衣、食、住、行、娱乐各至少一个
  真实互动接入。每项必须有已声明 consumer、Report/Event、reducer/save 后果或诚实的 read-only 结果；装饰与假按钮不计。
- battle movement/contact/technique 仍是预设策略下的确定性自动结果。Main 只 resolve 一次并把同一
  `BattleReport` 给 renderer；Town、journal 与 battle screen 都不得重算或发战中命令。

### exit、return 与 exactly-once receipt

- declared town exit 只发目的明确的 exit intent。Main 必须在 commit 前确认当前 tile、exit、邻接目的地、行动权限与唯一
  `TravelOffer`；成功后完全复用 world 的 `TravelResult`、逐日 tick、resource/encounter/law、reducer 与 `_persist` 路径。
  缺失、非法或 stale offer/receipt 必须保持 StateHash、RNG cursors 与 save bytes 不变。
- return 仅在 authoritative world transaction 已提交 `player_tile == tile.qinghe.town` 后进入 Town；context 从提交后的
  canonical snapshot 重建，不得用旧 screen DTO、旧 local coordinate 或素材内容恢复 gameplay facts。
- targeted violence 只能按 `disturb intent → angry outcome → one BattleReport → one witnessed CrimeEvent` 交给 crime/law。
  receipt/event identity 必须稳定；重复 signal、replay、return 或 cold reload 不得造成第二次 canonical commit。

#### Following A5：校场定向干扰

- 室外校场对手在严格 live locality 内同时显示两个语义分离的动作：既有零参数 `rival_requested()` 仍是无罪的
  自愿切磋；新增零参数 `disturb_requested()` 明写会激怒对手。Town 不传 target/crime/witness/seed，不从素材、
  人群或日程推断见证者，也不结算战斗或罪行。动作只在 `site_street/floor_exterior`、`near_kind==rival`、
  `near_actor_id==npc.qinghe.rival` 且距离严格 `<58` 时显示；对手已被打倒、玩家不可行动或当前屏携带已提交
  receipt 时禁用干扰。自愿切磋入口不受刑事交易影响。
- Main 在任何装配前重新核对 live Town、canonical `tile.qinghe.town`、完整 GameState、非终局、`can_act`、
  上述 site/floor/kind/target/radius，以及既有 `record.defeated[npc.qinghe.rival]==0`。随后精确装配
  `encounter.qinghe.spatial_duel` / `topology.arena.qinghe_spatial_lane`，以 `qinghe_disturb` presentation role 经
  `battle_context` 恰好 resolve 一次；同一
  `BattleReport` object 同时供 BattleScreen 回放和未提升的 canonical battle candidate，屏标题必须明确“干扰后、
  对手已被激怒”。renderer 不得 resolve、settle 或 commit crime。
- 唯一内部 plan 精确绑定 `{pre_state_hash,crime_instance_id,crime_id,target_id,intent,angry,witnessed,
  victim_faction,wanted_delta,crime_def_hash,tile_id,day,encounter_id,battle_seed,setup_hash,report_hash,battle_context}`；
  `setup_hash=StateHash.of(battle_context.setup)` 在 commit 时绑定完整 setup snapshot，而不是只比较 encounter/topology。
  `crime_instance_id` 继续使用既有 `crime#NNNNNN` 并同时充当 transaction/`ClCrimeEvent` identity；不新增 ID 空间。
  `angry` 与 `witnessed` 必为 `true`，后者是本公共校场动作的 authored rule；`victim_faction=null`，故既有
  Six Doors effective default 保持权威。提供给交易的 `crime.assault` 必须与现有内容目录逐字段一致，
  `wanted_delta` 只读该 canonical `ClCrimeDef`。
- consumer 先完整复验 plan、BattleReport/context、seed/report hash 与 `witnessed==true`，再对未提升的 battle
  candidate 构造既有 `ClCrimeEvent`，恰调用一次 `ClCrimeLedger.commit`，随后恰调用一次 `Reducer.apply`。
  既有 crime/law authority 独占 wanted points/tier、bounty、镇中 law heat 与 Six Doors faction heat；Town 不创建
  wanted stars、私有追捕或第二份状态。后续西门 travel 若触发追捕／capture，仍只走既有 world authority。
- 完整候选验证后必须 `SaveManager.save` 先行；仅成功才提升 `_state`、进入 BattleScreen 并保留一份待返回 Town
  的 receipt。存盘失败保持 live StateHash、旧 receipt、当前屏、HP、battle count/seed、
  wanted/crimes/law heat、全部 named RNG cursor 不变，并释放 Town pending latch；同一 pre-state 重试必须得到同一
  report hash 与同一下一枚 `crime#`。成功回 Town 后一次性 receipt 至少显示并绑定 crime identity、提交后的
  wanted/law heat 与 report hash；冷重载只读 durable GameState，不重放交易或伪造 receipt。
- 本 seam 不引入通用 hostility/mood/schedule/violent-interaction framework、普通居民战斗模板、新角色 ID、随机
  witness/evidence、court/prison/ransom/confiscation/jail scene 或任何镇内 capture presentation。

#### Following B1：西门 caravan 接桥

- `QingheTownLayout.DECLARED_EXITS` 目前恰含一个 skeleton-private `west_gate`，其目标是既有邻接
  `tile.qinghe.bamboo_road`。它只是这张手工地图的 geometry vocabulary，不是 canonical ID、第二张地图或通用 exit schema。
- Main 投影只读 DTO `town_exit_offer={exit_id,target_id,target_name,offer,binding}`；`offer` 必须是从 live GameState 的既有
  `_travel_offers` 得到并通过 `SkeletonGameState.is_valid_travel_offer(town,target)` 的完整 `TravelOffer`。Town screen
  必须以 `binding=StateHash.of({exit_id,target_id,target_name,offer})` 将完整报价 DTO 绑定在一起；它不绑定与本报价
  无关的 RNG cursor 等 state 字段。玩家站近声明出口时，合法报价必须显示目的地、天数与温饱前后值；出口提示优先于保留的茶食收据。
  `terminal_on_arrival` 必须披露“抵达即断粮终局”并禁用出发。仅当 DTO 精确闭合、binding 匹配、`offer.allowed` 且
  `terminal_on_arrival == false` 时，按钮或界面所示 E 键才可只发一次
  `town_exit_requested(exit_id,to_tile_id,projection_binding)`；缺失／未重绑的篡改 DTO 禁用动作且不发 signal。
- `binding` 是确定性一致性 token，不是密钥或安全边界。Main 收到 intent 后不信任屏上 DTO 或 token：再次确认当前
  screen/tile、声明 exit、精确 target，并用 live state 重建完整 projection；只有 live binding 与 signal token 完全相同且
  live offer 仍 allowed 且非 terminal_on_arrival 才复用
  `_on_move_requested`。因此 day/resource/world RNG/encounter/pursuit/save 都只有既有 world authority 一份；本 seam 不加
  save 字段、RNG stream、tile/site/tag 或 reducer 写路径。
- 无遭遇地返回 `tile.qinghe.town` 后直接重建 Town context；途中战斗的 `return_screen` 由已提交目的 tile 决定。
  冷启动 Continue 按已保存 `player_tile` 路由：镇内回 Town、镇外回 World，绝不把 away state 注入 Town projection。

### map-lab / art admission

PR #30 的具体来源、原创布局、消费者及停止条件见[清河镇步行几何准入](../../../docs/design/QINGHE_TOWN_GEOMETRY_ADMISSION.md)。该记录不更改下列准入要求，也不升级美术或 Human Acceptance。

living-town map-lab 的 `present-map` 与 PixelLab 输出只可经明确 consumer admission receipt 进入：精确 source、
exact-byte SHA-256、byte_count、
provenance、license、decision question、stop line、采用/拒绝项和 runtime path 缺一即拒绝。视觉目标下限为
<https://github.com/mewamew/my_ai_town> 的整体完成度，但不得复制其资产/设定，亦不得从图像反推碰撞、入口、NPC 日程或规则。
candidate/mockup/raw capture 不是 gameplay proof；Human Acceptance 仍须独立真人审阅。

### fail-closed matrix

非法/缺失 local context、away tile 投影、非法/缺失 exit receipt、重复 battle/crime transaction、renderer resolve/mutate、
缺 provenance asset 均须原子拒绝，不消费未授权 RNG，不显示半份成功状态。当前已实现 bounded movement/building、
living state、caravan other-tile return 与上述最小 targeted disturb→witnessed assault seam；court/prison 等更宽 law
presentation 仍未实现，不得提前宣称。

## Save v6 resource migration

New games persist authored capacities. The v5→v6 state migration deep-copies, retains stock and unrelated state/RNG, adds `{}` only when an existing tile lacks capacity, removes `local_seed`, sets schema 2, and validates through `WorldTileState`. It never derives capacity from saved stock or current content; malformed world/tile shape rejects the migration.

## QINGHE-TOWN-ART-PASS-V3：清河镇美术重制（2026-09-16）

- Supersedes the DENSE-PROJECTION-A line limiting runtime art to 13 sealed PNGs. Town exterior/interior art now comes
  from `assets/qinghe_town_v3/` (PixelLab-generated, provenance + curation in its `ASSET_MANIFEST.md`) and is painted
  only by `QingheTownArt` (`screens/qinghe_town/qinghe_town_art.gd`), a stateless presentation painter. Actors use
  48x48 v3 sheets (rows down/left/right/up, columns idle/walk_1/walk_2, pivot (24,45)); `ambient` art_column 0..7
  selects innkeeper/kitchen/courier/cloth-merchant (0-3, also the named residents' art) then farmer/water-carrier/
  old-scholar/market-woman (4-7, street only), wrapping on out-of-range; the storyteller has its own `storyteller`
  art_kind.
  The legacy `dense/` atlases are no longer drawn by the Town screen.
- Exterior ground is a one-time cached bake. The 16px grass/dirt Wang transition remains the base; the admitted
  `ground_details_64.png` atlas adds four transparent 32px material decals (moss grass, leaves/flowers, lichen
  stones, worn dirt/weeds). `QingheTownArt` places them sparsely from a coordinate hash in 4x4-cell blocks before
  roads and canal are painted. They are presentation only: no RngService/global random, collision, focus, site,
  item, interaction, or canonical-state effect. Grass leaf decals are deliberately rarer than moss to avoid a
  repeated-stamp cadence at the native 2x viewport scale.
- Draw order is a painter's sort on ground-contact y (scenery, building exteriors, market goods, actors); an entered
  building renders as a cutaway (floor tiles, 3/4 north wall face, wall tops, partitions, stairs, furnishings, NPCs,
  player) with the rest of town dimmed. `_visual_snapshot()` keys and semantics are unchanged.
- Collision additions are closed consts in `QingheTownLayout`: `PERIMETER_SOLIDS` (north wall, south canal rows 53-55),
  `EXTERIOR_SCENERY[].solid` (houses, stalls, street furniture, yard props, trees) and `INTERIOR_FURNISHINGS`
  (one solid cell each). Roads, doors, exits, junction, rival and all NPC/stair/rest anchors stay reachable; exact
  pinned counts: exterior solid 3197 / reachable 2179; interior reachable 108/117/113/145/145/152/135/159.
- Interior furnishing (ADR-0017 / A218-S5): each partitioned area is furnished for the room's purpose — shop floor
  and back room, dispensary and treatment room, tea floor and kitchen, common room and kitchen, counter hall and
  store room, drill side and office — rather than a few pieces scattered along the walls. Furnishings remain solid
  one-cell obstacles, so every change re-floods: door, stair, NPC and rest anchors must stay reachable and no open
  cell may be orphaned. **`sihai_inn_rest_zone()`'s centre cell (12,38) is deliberately left unfurnished**: it is
  where the player lies down, and a bed drawn there would be a solid obstacle standing exactly on the rest anchor.
  `expected_reachable` is refilled from a flood measurement, never by hand.
- Street fabric: the empty grass between the six enterable sites is built out with non-enterable
  `EXTERIOR_SCENERY` houses (shop rows, a smithy, a wine shop, a school, a walled compound, narrow infill shops,
  back-lane dwellings) plus a market stall row and a ~20-figure street crowd. **A house art's pixel size is its
  footprint**: the renderer draws it into its `solid` rect at 16px per cell, so 192x176 is 12x11 cells and an art
  whose size is not a multiple of 16 would stretch. This adds no site id, no door, no interior, no focus anchor
  and no interaction: the six enterable sites and the eight named projections are unchanged.
- Region map terrain fields (ADR-0017 / A218-S3): each revealed route node is drawn on a soft field of its
  biome's colour (`MAP_TERRAIN_TINT`, a skeleton-side curated table keyed by tile id, beside `MAP_ICON_COLUMN`).
  **An unexplored node always gets one identical `MAP_FOG_TINT` haze**, never its own terrain — the node glyph is
  already forced to a question mark for that reason, and a coloured field would hand back exactly what the glyph
  withholds. An unregistered tile also resolves to the haze, so a missing registration is cosmetic and never a
  leak. The rule lives in the pure `terrain_tint(tile_id, redacted)` so it is testable rather than buried in a
  draw call. Fields are painted in the panel's own `_draw`; WORLD-MAP-PLANET-V1 supersedes the former fixed
  548x236 regional-atlas restriction with a 620x250 camera viewport.
- Region map roads (A218-S3 continuation): `route_points(a, b)` takes two projected adjacent node
  rectangles and describes the same four-point stroke regardless of endpoint order. Horizontal roads
  use the upper cell seam; vertical roads use the west seam. The renderer draws a three-pixel ink border
  and one-pixel parchment centre as boundary ink across the dense hex atlas. Only existing projected `edges`
  are drawn; this helper never discovers routes, reveals
  destinations or grants movement. Node geometry, visibility and focus remain projection-owned.
- Battle backdrop (ADR-0017 / A218-S2): the backdrop answers **where the fight is**, so the lookup order is
  place, then template, then topology. `SkeletonMain.battle_context` carries a presentation-only
  `world_encounter_id` (the `enc.*` trigger, empty for town and menu fights) and the screen consults
  `WORLD_ENCOUNTER_BACKDROP` before `ENCOUNTER_BACKDROP` and `TOPOLOGY_BACKDROP`. This is necessary because
  combat templates are reused across places — `enc.qinghe.escort_looter` runs `encounter.qinghe.duel_rival`,
  whose own backdrop is the town drill ground. `WORLD_ENCOUNTER_BACKDROP` is a skeleton-side curated table keyed
  by trigger id (same pattern as the world map's `MAP_ICON_COLUMN`; it imports nothing from world_tile_lab), and
  **every `enc.*` in every tile's `encounter_tables` must be registered there** or that tile's fights fall back to
  somewhere else's scenery. The screen uses `world_encounter_id` for nothing but this table.
- Camera (ADR-0017): `SkeletonQingheTownScreen.camera_target(point, facing_row, indoors)` is a pure static
  function of three declared inputs; `_camera_target_for` is the only thing that knows which screen fields supply
  them. It reads no canonical state, draws no randomness, and never feeds back into collision or focus. **The order
  is the contract: offset, then clamp, then round** — clamping first would let the lead push the view past the town
  edge, and rounding first would leave a pixel-art frame on a half pixel at the border. The offset table is closed:
  outdoors the view leads `CAMERA_LEAD_PX` (12) along `CAMERA_FACING_LEAD[facing_row]`, wrapping on out-of-range
  rows; indoors there is no lead at all (a room is smaller than the viewport, so leading would slide the whole room
  around on every turn) and a fixed `CAMERA_INDOOR_LIFT_PX` (12) lift instead, which brings the cutaway's north
  wall into frame. Non-finite input falls back to the exterior spawn. `zoom` is a closed set (currently 1.0);
  opening an indoor or region step requires an integer or 1/integer factor and the pinned-geometry tests updated in
  the same batch.
- Props (ADR-0017): `EXTERIOR_SCENERY` and `INTERIOR_FURNISHINGS` stay pure renderer vocabulary **unless a piece is
  explicitly registered as a named interaction anchor** in `docs/ids_and_tags.md` and admitted into the closed
  `_near_kind` set. Unregistered props remain decoration and do nothing when the interaction key is pressed; there
  is no art-driven "every crate opens". A registered prop's consequences go through the reducer only — a lootable
  crate binds an existing loot table and never mints an item in place.
- Road paving is baked once from a coordinate hash (no RngService, no global random, no canonical state). No
  Report/Event/save/ID/tag/reducer change; scenery `kind`/`art` values are renderer vocabulary, not content IDs.
- HUD frames (`assets/ui/qinghe_town/frame_panel_24.png`, `focus_corners_24.png`) are regenerated by
  `generate_frames.py` at the pinned 24x24 sizes/margins; `pixel_theme.tres` Town styles use a lacquer/ink/gold palette.

## WORLD-BATTLE-ART-PASS-V3：世界屏与战斗屏美术统一（2026-09-16）

- `pixel_theme.tres` now styles base `Button`, `Label`, `PanelContainer`, `ProgressBar` and `TooltipPanel`
  (lacquer/ink/gold) with content margins equal to Godot's defaults (Button 4, Panel 0, ProgressBar 2,
  Tooltip 8/2), so every screen's measured layout is unchanged. `MapNodeButton` is the parchment chip style.
- `WorldMapPanel` may retain `assets/ui/world/map_parchment_620x108.png` as a low-opacity material layer, while
  WORLD-MAP-PLANET-V1 owns the 620x250 primary viewport, globe limb, deterministic biome field and camera chrome.
  Backdrop/Parchment/SceneShade remain behind the panel's own draw. Projection, focus and action grants still come
  only from the caller DTO; decorative geography cannot discover an edge or authorize travel.
- Battle legacy sprite slots (`assets/sprites/*`) and `qinghe_town/rival_sheet.png` hold PixelLab pixel frames at
  the same paths (32x48; digests re-pinned in test_skeleton_battle_presentation). `encounter.qinghe.duel_rival` and
  `topology.arena.qinghe_spatial_lane` use the new `backdrops/qinghe_yard.png`. Board palette is warmed and cell
  fills are translucent so the backdrop reads; Report/replay/timing/A60/A64 consumers are untouched.
- Legacy v1 boards (`_build_legacy_topology_layout`) register grid slots for encircle, narrow_alley and standoff
  zones; unregistered zones pack left-to-right (player/neutral/enemy) instead of collapsing onto (0,0). When a
  topology grid is drawn, the formation caption `FieldHeader` and `Centerline` are hidden.
- Every combat_lab encounter identity has admitted battle art: 18 new sprite bases in `assets/sprites/`, and
  lettered/probe variants map to their family in `CHARACTER_PORTRAIT`. Unmapped identities still never borrow
  art; they get the ink-coloured neutral silhouette (`SILHOUETTE_INK`, same four-part geometry).
- Legacy boards use square cells (`floor(min(w/9, h/7))`, 36px in the 516x260 field), draw field sprites 1:1
  (no 1.35 scale, transparent marker box) and keep markers in feet-y sibling order; legacy contact lines sit
  behind fighters (z 0). Rosters are 150px side rails (`RAIL_WIDTH`) with two 12px rows; on legacy boards the
  Log docks at `LEGACY_LOG_RECT` (312x40) over the empty bottom row and grows upward on result reveal.
  Log text is 12px (`LOG_FONT_SIZE`, scroll-following); zone captions are 12px ink tags centred on each zone's
  top border (still the zone panel's child 0, z 1 over its cells).
- Header text (`EncounterHeader`, `TurnText`, `ActionText`) is 12px; `FocusStack` is an HBox so round and action
  share one line, and `FocusBar` min height 18 keeps `Field` at global y=51 (the teahouse room art crop depends on
  it). The spatial Log default rect is 312x48 at field (194,200).
- `Provenance` is hidden (text still set for tests/audit) and mirrored into `EncounterHeader.tooltip_text`; `_render()`
  prefixes the post-result report detail with the same line so keyboard/gamepad users can read it.
- `EncounterHeader` is focusable (FOCUS_ALL; neighbour of Back/Pause/Report via ui_up). While it has focus,
  `ActionText` shows provenance and replay beats only update `_last_action_text`; focus exit restores it. The focus
  ring is a zero-content-margin StyleBoxFlat so `Field` stays at y=51.

- World screen chrome now has a fixed status header and a compact top strip with four presentation tabs: Map, Build,
  Inventory and Actions. Runtime reparenting groups the existing controls into four page containers; tab changes
  neither context nor canonical state/RNG and never create a second action surface. Day/location duplicates remain
  hidden because their values are in the fixed header. Management buttons may ellipsize visually but preserve full
  tooltip and accessibility copy. When HP is spent, existing medicine and Rally controls move ahead of geography so
  reversible and permanent recovery costs remain visible together. `%RivalLabel` is an
  opaque ink chip that is now a **laid-out child of `Margin/Outer`** between `%Scroll` and `Footer` (it used to float
  in `Margin/RivalLayer` and covered the last content row): the scroll viewport yields that height instead, so the
  chip can never overlap `%Box`. It is a single trimmed line (no autowrap) because an autowrapping label in that
  VBox reports a min height that collapses `%Scroll` to zero and drops every section below the fold. `%RivalFight`
  stays in `RivalLayer` and stays invisible.

- Battle roster cards: the card picture is a head-and-shoulders window (`_bust_of`, `SPRITE_CELL` 32x48 with
  `BUST_TOP` 2 rows skipped) cut to the portrait anchor's exact size, so it is drawn 1:1 and never resampled;
  gesture swaps re-cut the same window from the new column. The board keeps the whole figure — `_portrait_textures`
  stores the uncropped frame and the two must not share a texture. Hand-painted `PORTRAIT_DIR` art is not on the
  32x48 grid and is still shown whole.

- Town vitals HUD: `Vitals` keeps its pinned (400,8) 232x44 rect; inside it the HP meter is 4px and state-coloured
  (`METER_HEALTHY`/`METER_LOW`/`METER_CRITICAL` at the 1/2 and 1/4 thresholds) and a second 4px meter shows satiety
  (`SATIETY_TINT`). The prose line remains the single source of the numbers.
- Journal role page: the portrait box is an integer multiple of its atlas region (32x48 -> 96x144) on a bordered
  plate; nearest filtering, never a fractional fit.
- Revealed map hexes carry one curated native-grid 32px PixelLab terrain relief from
  `assets/world_map/*_hex_32.png`; the id mapping is skeleton-side presentation curation. The relief is the action
  button icon beside its label, never stretched across the wide field or drawn underneath the text. The cell label is only
  its place name, or exactly `?` when redacted; visibility, travel cost and disclosure remain in route detail/
  accessibility projection. A redacted or unregistered node receives no relief, and its visible label, tooltip and
  accessibility name cannot contain more information than `?`.
- ADR-0018 adds a selected-route midpoint vignette: `WorldMapPanel` draws a 5×3 terrain slice and the
  PixelLab-sourced `assets/world_map/qinghe_caravan_32.png` only while an already reachable route is armed.
  Its source half uses the current projected terrain wash; its target half uses the target wash only when that
  node is not redacted, otherwise `MAP_FOG_TINT`. It has no local-map id, coordinate, save field, action,
  collision, RNG, quote, or `WorldDelta`; clearing/refreshing it restores the base map without an intent.
- ADR-0019 promotes that preview into an interruptible travel process. Revealed region nodes sit on faceted
  hex terrain plates over a curved world surface; these shapes remain presentation and cannot discover edges
  or grant movement. A second route activation (and a validated Town exit) opens `JourneyScreen`, a transient
  38×13 midpoint map whose left/right material comes from source and player-visible target terrain; an unknown
  target remains one fog material and the name `未探明地`. Local caravan movement, coordinate texture and campfire
  are presentation only. Entering or turning back changes no canonical state, save bytes, or RNG cursor. A plain
  `继续赶路` emits the existing `move_requested(target_id)` intent; an activity route uses the bound intent below.
  After validation, Main uses the unchanged `SkeletonGameState.move_to` transaction and existing
  encounter/pursuit/battle/arrival/persist chain in either case.
- A218-S4b adds one closed caravan activity, `caravan.activity.ambush_watch`, only when the destination is already
  disclosed and its authoritative `tile_ambush_bp` is nonzero. JourneyScreen receives a display-ready risk string
  and declares the exact existing consequence `player_tile = target_id`; it performs no probability, day, resource,
  encounter or delta arithmetic. Its `caravan_activity_requested(activity_id,target_id,binding)` intent is accepted
  only while the live screen context, full reprojected TravelOffer, activity, destination and binding all match.
  Acceptance calls the same `_on_move_requested` path above. Forged or stale inputs leave state, save bytes and every
  RNG cursor unchanged. Unknown destinations receive an empty activity projection and keep the plain travel intent,
  so the new branch cannot reveal whether fog contains an encounter table.
- A218-S4c adds `caravan.activity.reroute` when the same source has another disclosed, allowed, non-terminal live
  TravelOffer. Main orders eligible alternatives by effective ambush basis points, quoted days, then stable tile id;
  JourneyScreen receives only the chosen display name and that offer's day/satiety disclosure. Unknown alternatives
  are absent rather than redacted candidates. The declared consequence is the alternative offer's existing
  `player_tile = alternative_id` delta. On activation Main rebuilds the original journey context, matches the exact
  activity and binding, then delegates the alternative id to `_on_move_requested`; forged destinations, changed
  offers and stale bindings leave state, save bytes and RNG cursors unchanged.

## QINGHE-DENSE-PROJECTION-A：单镇手工密集投影

> **ADR-0017 修订（2026-09-17）——只改这一条，其余逐字不变。** ADR-0015 自己写明的解除条件
> （清河镇内 → 组建/恢复 caravan → 另一 world tile → 返回，含冷重载 living state 恢复）已由
> `test_skeleton_main.gd::test_town_exit_caravan_encounter_return_and_cold_reload_preserve_living_state`
> 长期为绿，故本条的 **"no registry or second Town"** 上限解除，改为：
> `QingheTownLayout` 是一张**注册表里的第一条**手工 layout；注册表是 `LocalMapId → 手工常量集` 的闭表，
> 每条声明它所属的 world tile id，**一个 world tile 至多一张 local map**。
> 注册表仍**不得**暴露 generator、seed、`LocalMapSpec`、route solver 或运行期实例化入口——
> 新增一张图 = 新增一个手写常量文件加它自己的可达性/锚点钉值测试。
> 进入哪张 local map 由 canonical `player_tile` 决定，**不由画面或输入决定**；非法/缺失的 local context
> 仍 fail closed 回宏观世界屏，不得兜底成清河。**本条修订不授权任何一张具体的第二张图**，
> 也不改动清河自身的任何一项既有验收。执行顺序见 `docs/design/REGION_AND_LOCAL_MAP_PROGRAM.md`。
>
> 同一 ADR 另开三处窄门，各自的规范文字在本文件对应段落：镜头契约（纯函数 + 整数落位 + 边界夹紧 +
> 闭集偏移）、室内分隔按房间用途重排（同棒回填 `expected_reachable`）、**道具交互只对登记过的命名锚点开放**
> （未登记的道具保持纯装饰，后果只经 reducer）。

- `QingheTownLayout` is one closed, deterministic, skeleton-local set of six building footprints, door/stair
  zones, collision rectangles and exactly eight named projection anchors. It exposes no generator, seed,
  generic map/world/site type or route solver; per the ADR-0017 amendment above it is the first entry of a
  closed authored-layout registry rather than the only authored map. Its six private site ids are
  `qinghe.yunshang_cloth`, `qinghe.huichun_clinic`, `qinghe.east_teahouse`, `qinghe.sihai_inn`,
  `qinghe.post_station` and `qinghe.six_doors`.
- Main adds only the read-only `location_projection` presentation DTO to `_town_context()`:
  `{tile_id,tile_name,site_id,site_name,floor_id,floor_name,transition}`. Canonical `player_tile` remains the
  sole world-location authority. The screen owns current site/floor/transition and local coordinates only
  for its lifetime; cold reload returns to `street/exterior/none` without adding a save key or changing a
  canonical hash.
- All six authored doors enter a real floor-1 collision/visibility plane and reverse to the street.
  `qinghe.yunshang_cloth` and `qinghe.sihai_inn` alone expose floor 2. Their up/down zones share one footprint,
  and each transition changes header, collision plane, building cutaway and visible/focusable NPC set in the
  same frame. NPC focus always filters by current site and floor; off-floor anchors cannot receive focus.
- The always-visible header projects canonical tile plus transient site/floor. Exterior is
  `清河镇 · 街巷 · 室外`; building and floor labels come only from `SkeletonBattleLog.QINGHE_TOWN_TEXT`.
  Door/stair input is projection-only and has priority over NPC action on the same edge.
- Runtime art is limited to the 13 sealed `PRODUCTION_CANDIDATE` PNGs whose manifest path begins with
  `res://`, copied byte-exactly under `assets/qinghe_town/dense/`. Generated `.import` metadata uses lossless
  compression, no mipmaps, project-wide nearest filtering and logical-size rectangles. Preview images,
  rejected PixelLab experiments, the concept study, floorplan/design JSON and reference content are absent.
- Existing Town scavenge, anonymous rival, journal/equipment, recovery and World-back routes retain their
  original signals and Main/reducer/persistence owners. This batch adds no action effect, cost, item, day
  tick, combat profile, crime, relationship, schedule, economy, RNG use, save field or canonical ID.

## QINGHE-LIVING-TOWN-PLAYTEST-1A

- `SkeletonScreen.TOWN` is a skeleton-local projection route. `SkeletonQingheTownScreen` owns only
  transient position/focus and emits intents; it never mutates GameState or resolves combat.
- Town uses one bounded hand-authored projection of `tile.qinghe.town`. Coordinates reset on cold reload;
  HP, inventory, record, loot and RNG cursors persist through existing reducer/save paths.
- Town movement accepts held arrows and physical WASD continuously. Each non-echo direction-key press also
  attempts one fixed 8px nudge through the same bounds/wall gate, and is handled before focused Buttons can
  reinterpret it as UI navigation. This is projection-local input resilience: it adds no action intent,
  GameState field, RNG consumption, save coordinate, combat command or battle intervention.
- Town custom drawing keeps a map-sized Control visibility bound with end-directed growth.
  Camera travel south/east and viewport resizing must not cull the map or shift its origin;
  the fixed HUD CanvasLayer, canonical state, collision geometry and input rules are unchanged.
- `town_scavenge_requested` reuses `scavenge_requested`; zero-argument `rival_requested` reuses the existing
  `encounter.qinghe.duel_rival` and `qinghe_rival` presentation role. Before assembly Main must revalidate the
  current screen is the live Town instance, canonical `player_tile==tile.qinghe.town`, valid GameState/can-act,
  visible, attached, non-queued Town with no journal modal; live `site_street/floor_exterior`, live `near_kind==rival`, and distance strictly `<58` (58 is rejected).
  Wrong screen/state/floor/radius, arrival without input, terminal/HP0, duplicate or forged calls, and assembly
  failure resolve no report and preserve StateHash, save bytes, HP, battle/seed/record and named RNG cursors.
  Success resolves exactly one existing BattleReport and passes that same report object to BattleScreen with
  `return_screen=qinghe_town`; the existing battle authority advances the battle seed once and persists the
  canonical HP/record consequences. The rival-only branch saves this reducer candidate before live promotion
  or BattleScreen routing. Save failure discards the computed report, keeps live state/RNG and the same Town,
  and rearms the action for retry; it does not claim no computation occurred. JSON preflight failure leaves
  all slots untouched; later I/O uses existing core rotation/recovery and may leave temporary/rotated files.
  Other world battles retain their existing commit ordering. Local position/site/floor remain transient and reset on cold reload.
- World only shows the existing rival identity/win count and guidance to walk to the town yard; its retired
  remote-fight button is hidden and disabled, and its old handler emits no rival intent. No new travel action is added.
- Continue resumes Town only when the saved canonical `player_tile` is `tile.qinghe.town`; away saves resume World.
  No new save key or local-position field is introduced.
- Public-safe NPC projections map to registered runtime IDs `npc.qinghe.a_he` (阿禾, east-gate tea-shed
  operator), `npc.qinghe.lu_qing` (陆青, junior Six Doors constable), and `npc.qinghe.lin_wan` (林晚,
  medicine-hut healer). These are projection IDs only: they do not promote hidden Lore, mutate core state,
  or add save fields. Anonymous `npc.qinghe.rival` remains a separate duel-yard projection and is never
  conflated with a named Lore person.
- All rendered Qinghe Town Chinese text is sourced from `SkeletonBattleLog.QINGHE_TOWN_TEXT` and is included
  in `all_display_text()` for font coverage; `qinghe_town.gd` contains no inline rendered Chinese literals.
- This is not a generic LocalMapSpec, procedural generator, local seed/delta subsystem, second map, or
  scene-tree dependency in core/sim. Human acceptance and polished narrated presentation remain separate.

## QINGHE-JOURNAL-OVERLAY-1：清河镇江湖册投影

- `SkeletonQingheJournal` is one Town-local overlay with five compact pages: role/attributes, equipment,
  inventory, settings and living. It owns transient page/focus/pending state and the runtime-only Master-bus mute toggle; it
  introduces no GameState/save fields, RNG consumption, content IDs, combat commands or scene-tree
  dependency in core/sim. Opening, refreshing and closing it preserves the same Town instance and transient
  local-space coordinate.
- Main remains the only assembler of the journal context. It passes a deep state snapshot plus deterministic
  presentation DTOs (`inventory_rows`, `consumables`, `equippables`, `equipped_rows`) derived from the
  canonical inventory/equipment state and registered item definitions. The overlay is read-only for
  role/attributes and never loads data or mutates those dictionaries.
- Equipment, unequipment and medicine controls emit the already public `equip_requested(item_id)`,
  `unequip_requested(slot)` and `consume_requested(item_id)` intents. Main reuses the existing
  `LootLedger/consume_deltas → Reducer.apply → SaveManager.save(candidate) → live promotion` path, then refreshes the same Town screen. Invalid,
  terminal or rejected requests fail closed and remain in Town when they originated there.
- The narrow journal dock is not a fabricated event ledger. It shows only current canonical day/record facts
  and the latest bounded living receipt supplied by Main (tea, rest or market), falling back to the scavenge receipt. Settings copy explicitly marks audio mute as
  runtime-only; cold reload restores the project default because no persistence contract was added.
- Battle copy is declarative and truthful: movement, contact and techniques remain automatic consequences of
  the preconfigured strategy and deterministic BattleReport. The journal adds no manual battle action and the
  renderer still only replays the already resolved report.

## QINGHE-TOWN-RECOVERY-1：清河镇显式恢复投影

- Town consumes the existing Main `consumables` DTO (`id`, display name, count, heal, waste, usable and
  related authored effects). When wounded it gives a compact waypoint hint to Lin Wan; medicine controls
  appear only after ordinary movement reaches `npc.qinghe.lin_wan` and the player explicitly talks/interacts.
  With one or more valid usable rows, the first enabled medicine receives focus and no route control is
  rendered. Duplicate IDs are ignored after the first valid row in the already sorted Main DTO, so no
  duplicate control is rendered; the player must explicitly choose a visible button and no item is
  auto-selected.
- If the opened Lin Wan surface has no valid enabled medicine control (empty, malformed-only or
  disabled-only rows), Town renders exactly one registered, focusable route to `SkeletonScreen.WORLD`.
  Activating it emits the existing `navigate_requested(WORLD)` intent once; it does not consume, rally,
  recommend, heal, alter Town-local coordinates, mutate GameState/save, or consume RNG. World remains the
  authoritative projection for its existing Rally, recovery, market and truthful dead-end states.
- Full HP, terminal, not-near-healer and closed-panel states keep the recovery surface hidden and emit no
  recovery intent. Refreshing a context clears the one-shot pending guard and rebuilds controls without
  duplicate callbacks.
- Medicine controls emit only the inherited `consume_requested(item_id)` intent; the no-enabled-medicine
  fallback emits only the already public `navigate_requested(WORLD)` intent described above. Main reuses
  the existing `consume_deltas` → `Reducer.apply` → `_persist` path after a medicine choice, then refreshes
  the same Town screen/context so transient local coordinates are preserved. No Town position is added to
  GameState or the save schema.
- Recovery copy is registered in `SkeletonBattleLog.QINGHE_TOWN_TEXT` and remains projection-only. Canonical
  HP, inventory, persistence and cold reload continue to come from existing reducer/save contracts.

## QINGHE-TOWN-RIVAL-1：清河镇自愿切磋（私有 skeleton projection）

- `world_context.rival` 仅在 `player_tile == tile.qinghe.town` 时存在，形状为
  `{enc_id, display_name, wins, here, enabled}`；`wins` 只读既有
  `record.defeated["npc.qinghe.rival"]`，不新增状态字段或存档键。
- `SkeletonWorldScreen.rival_requested()` 是无参数、skeleton-local 的玩家意图。屏只在
  清河镇显示该入口并提供两次激活确认；屏不装配遭遇、不计算结果、不写状态。
- Main 收到该意图后复用既有 `menu_battle_setup`（固定模板
  `encounter.qinghe.duel_rival`）与 `battle_context` 单次 `BattleSim.resolve`，再走同一
  `advance_after_battle` / `_persist` 路径；`return_screen` 固定为 World。
- HP、战斗记录、`record.defeated` 与 `next_seed` 均由现有 reducer/save 路径提交；切磋不可在
  清河镇外或 `can_act == false` 时启动。该入口不改变 Continue-vs-World 菜单语义。

> 当前 schema_version：2。QINGHE-FOLLOWING-A 只新增严格 `qinghe_town` 子树；W0-c 后场景路由、GameState 与消费入口均按**冻结契约**处理；公共面的破坏性变更须同棒更新双方 CONTRACT 与回归测试，**只有改变持久化形状时**才 bump save version 并登记迁移。

> **ADR-0012 首个 survival runtime spike（2026-08-11）**：canonical GameState v5 新增必填顶层
> `coin:int>=0`、`satiety:int in [0,100]`、`morale:int in [0,100]` 与
> `commodities:{non_empty_string:int>=0}`；新游戏播种 `0/100/100/{}`，v4→v5 由
> `SAVE_STATE_MIGRATION_STEPS=[1,2,3,4]` 的状态层迁移补缺且不覆写进度。`SkeletonSurvivalTick.day_tick`
> 是纯 RefCounted、零 RNG 的第三个逐日 sibling，只产 floored `satiety` delta；任何失败与 world/law tick
> 一起原子回滚。`consume_effects` 可含 `hp` 与 `satiety`，`consume_deltas` 把库存扣减和所有可推进的效果
> delta 放进同一次 `Reducer.apply`；只有**全部**效果维都已满时才 fail-loud 拒绝。世界屏 consumable DTO
> 现为 `{id,display_name,heal,satiety,usable,count,waste,satiety_waste}`，mixed 按钮须同时披露两维收益与浪费。
> **SE1 promotion gate（2026-08-11）**：`SkeletonGameState.is_run_terminal(state)` 是唯一派生终局查询，
> 当前严格等价于 `satiety(state) <= 0`，不新增持久字段、不改变 schema/hash 形状。`can_act`、`can_rally/rally`、
> Main 的装备/卸下/参悟/改练/服用入口与 `consume_effect_deltas` 均消费同一 total gate；触底后任何动作都必须
> 拒绝且不得改变 StateHash、库存、恢复值或 RNG 游标。HP=0 且 satiety>0 的既有服药/起身恢复语义保持不变。
> 世界屏在既有 `%DayLabel` 单行投影 `第 N 天 · 气血 h/m · 温饱 s`；终局文案优先于力竭文案，所有动作按钮
> disabled，只保留固定安全返回入口，不新增节点/context 键。`loop_sim` 每步/日终样本公开 `tile/satiety/
> satiety_stock/production_events`；run/scan 报告公开 satiety 起终值、首次触底日与 `satiety_invariant`。
> 不变量只检查同 tile、跨度至少 `FREE_CYCLE_MIN_DAYS`、且有真实 loot/spoils 生产事件的窗口，资源向量为
> `satiety + authored satiety 库存潜力`：末端储备 `>=` 起点即 `fail`，严格下降为 `pass`；无合格窗口必须
> 明报 `n_a`，触底 total gate 明报 `pass_terminal`，不得把二者冒充经验性穷尽证明。`run_policy` 的可选
> `initial_state` 只供回归 fixture 注入合法状态；CLI/seed sweep 缺省仍从 `new_game(run_seed)` 开局且零存盘副作用。
> 库存乘法、跨物品累计或 `satiety + stock` 超出 int64 时，stock/reserve 以 `-1` 表示不可证明，detector
> 必须明报 `n_a`；不得让整数回绕伪造下降储备或 `pass_terminal`。终局恢复品仍可见但统一显示
> `consume_terminal`，不得把 total gate 误报为气血/温饱“已满”。
>
> **SE2-M3 resource depletion（2026-08-11）**：搜刮来源查询统一为
> `has_scavenge_source(state,tile) := authored loot table OR scavenge_resource_total(state,tile)>0`；两条来源
> 共用既有 `can_scavenge` 冷却 lease 与 `can_act`/terminal gate，但互相独立。一次成功动作按 commodity
> 字典序从每个正数 `world.tiles.<tile>.resource_pools.<key>` 取 1，并把同量写入顶层
> `commodities.<key>`；掉物、每键 drain/deposit 与 `scavenged.<tile>` 同批 `Reducer.apply`。资源-only
> 路径不实例化/消费 loot 流；耗尽后不再产货资，但不得抹掉 independently authored 的掉表。
> `scavenge` 公开返回 `{state,items,commodities:{key:amount},committed}`；任何 `held + 1` int64 溢出在
> delta 构造前 fail-loud，并保持 StateHash/RNG 游标不变；聚合只读查询超出 int64 时饱和到 `INT64_MAX`、
> 不得回绕成负数。冷却/无来源为
> `committed=false` 全 no-op，任何失败连同 RNG 游标原子回滚。UI 复用既有节点聚合显示物品件数、货资总份数、
> 当前格余材总份数与本次货资回执；不把 raw commodity key 当玩家术语，不新增 context/state/schema/ID。

> **R10-13 败局观察面板（2026-08-06）**：`SkeletonBattleScreen` 只对正在播放且
> `report.result == "lose"` 的**同一份 report**调用一次 `CbtDefeatAnalysis.project(report)`；不接受
> context 注入的 observation，不解析事件、不重算战斗。`SkeletonBattleLog.render_defeat_observations`
> 只校验 facade 的闭集 DTO 并按原顺序把 1–3 条 code 译成固定观察句；未知 code、坏 priority/ref、
> 重复 code/ref、超过上限或投影拒绝均原子 fail-closed，绝不显示半个面板、raw token 或通用兜底。
> 固定 `%DefeatFeedbackPanel` 位于滚动 `%Log` 之后、`%Back` 之前，默认隐藏且隐藏时零布局成本；标题
> 逐字为 `败局观察 · 仅记录本场`。它不陈述根因、归责、反事实、胜率、建议或身份特判，不新增 action、
> signal、state、report/schema/save version。旧 rule-fire 频次区逐字改名为
> `出招记录 · 这些招为什么没放`：它是胜负皆可出现的行动历史，不再冒充败因。

> **R10-10 清河切片完成投影（2026-08-05）**：`SkeletonMain._boss_offer` 在既有 `boss`
> DTO 内追加布尔值 `completed`。它只在 `BOSS_ENC` 的真实敌方 roster **精确为一个非空角色 id**，且
> `record.defeated[id] > 0` 时为 `true`；空 roster、多人 roster、站到 boss 格、boss 败局、普通胜场或
> 其他角色的击败记录都 fail-closed 为 `false`。`WorldScreen` 只消费这个布尔投影，在固定、非滚动的
> `%CompletionLabel` 显示逐字 `清河切片完成 · 已放倒%s`；未完成或缺失 boss DTO 时标签隐藏且不占布局。
> 第一次和后续击败的完成文案必须字节相同；AP1 的“曾放倒 N 人次”历史仍独立计数，挑战按钮仍可重复使用。
> 本投影零 RNG、零 reducer/delta、零状态/schema/save-version、零奖励、零结局路由、零下一旅程 CTA；
> 冷启动只从既有 `record.defeated` 恢复同一结论。若 boss 内容改为零人或多人，必须先改本契约和回归门，
> 不得静默把“击败任意 roster 成员”重新定义成切片完成。

> **R10-08 build 说明窗边界（2026-08-05）**：combat_lab 新增的只读入口
> `CbtBuildPreview.project(loadout_id, combat_libs) -> Dictionary|null` 已加入
> `skeleton_lab -> combat_lab` 白名单。它只在组合根 `SkeletonMain.world_context`（以及复用同一路径的
> `shot_runner`）调用，产出 `builds[].preview` DTO；运行时与 runner 都必须注入同一份 combat libs，
> `WorldScreen` 只渲染 DTO，不认识 projector、
> `LoadoutDef` 或 combat libs。旧 R2 段落里“loadout 的静态说明完全够不着”这一结论由本条取代；
> **`LoadoutDef` 与直接读取 `libs["loadouts"]` 仍然禁止**。projector 零 RNG、零状态变更、不跑战斗，
> 只投影流派定位、招式事实、代价、属性构成与真气消耗；屏侧不得据此模拟伤害或推算可释放次数。

> **R10-09 世界地图产品边界（2026-08-05）**：`%NeighborsBox` 的固定子树现在精确为
> `%WorldMapPanel + %RouteDetail`；旧运行时竖排邻接按钮已删除，地图节点是该区唯一移动动作面。
> `WorldScreen` 从 `assemble_world_grid(state)` 得到运行时归一化对象，只向 panel 传七条精确四字段
> `{tile_id, display_name, coords 的二整数副本, visibility}`；可行动集合及 Tab 顺序只认
> `WorldGrid.neighbors` 的 E/S/W/N `neighbor_ids`，绝不由坐标、边线、节点顺序或像素邻接反推。
> panel 本地新增的公共面只有 `set_action_descriptions(Dictionary)->bool` 与
> `action_highlighted(tile_id)`；前者要求键集精确等于 reachable 集合并原子应用，后者只改一行只读详情，
> 两者都不能发移动。既有脚程/可见度/匪患/回气/战绩仍由 WorldScreen 的**同一个** route formatter
> 生成，同时喂真实 accessibility name/tooltip 与 `%RouteDetail`；unknown 可达点仍可用内部 id 发意图，
> 但所有可见、tooltip 与 accessibility 面只准恰好一个 `?`，不得泄露地名、脚程或目的地事实。
> panel `move_requested` 只选择目的地并把该节点标成「再按一次前往」；玩家重复激活同一节点时 WorldScreen 才发出原
> `move_requested(tile_id)`，Main→Reducer→
> persist→遭遇路径零变化；力竭时地图与事实仍可读，但 enabled/focusable 动作精确为零。
> 地图页的 620×250 世界图是首屏主体；详情和操作允许在同一地图页继续向下滚动，
> Back 固定底边 y=356。Map/Build/Inventory/Actions 使用顶部紧凑页签，不再为地图永久保留左侧栏；
> Build/Inventory/Actions 各占独立呈现页，长页仍由 follow-focus 滚动。

> **WORLD-MAP-PLANET-V1（2026-09-19，替代固定区域 atlas 约束）**：`WorldMapPanel` 是一个 620×250
> 的全幅世界视口。默认镜头显示椭圆星球轮廓、经纬参考线、边缘光、确定性 dummy biome 六边场与七个
> authoritative route landmarks。dummy cells 只由 `presentation_tile_kind(col,row)` 的坐标纯函数与
> PixelLab 64px 图集绘制：无 tile id、无 Button、无 focus、无 neighbor、无 state/save 字段，也不调用
> `RngService`；因此它们只建立世界尺度与视觉锚点，绝不增加可行走拓扑或已知信息。真实移动面仍只有
> caller DTO 的七个节点，`neighbor_ids` 仍是唯一授权。
>
> 镜头公共面限于 `camera_state()`、`zoom_in()`、`zoom_out()`、`pan_camera(delta)`、`reset_camera()` 与
> `handle_controller_input(event)`；
> 指针空白区左键/中键拖曳平移，滚轮以光标为锚缩放，触摸 drag 平移，缩放夹在 0.72..2.35，平移按
> zoom 夹界。镜头只把 projection-owned world rect 转成 screen rect，不能改 `_model`、节点文本、可见度、
> action grant、focus order、路线确认或 caravan 的源/目标事实。镜头变化时 route 和 caravan midpoint 必须
> 从同一对 screen rect 重算；reset 必须精确回到 `{zoom:1.0, offset:(0,0)}`。
>
> PixelLab 图集来源 job `c11f70a9-9382-466f-aa29-ccd070486a1f`，原生 64×64，共 16 枚；runtime dummy
> field 使用前 11 枚，七个 authoritative landmarks 从同一图集中各取一枚。未知 landmark 继续不加载
> biome texture，只画统一 `MAP_FOG_TINT` 与 `?`。生成来源与索引语义记录在
> `assets/world_map/planet/pixellab_source.json`。全幅改造允许更新原来钉 556px 侧栏后宽度的布局门为
> 628px Scroll / 620px 内容线；这项显式 supersede 不放宽 Back y=356、fold、redaction、focus 或 travel 门。

> **WORLD-MAP-CHINA-V2（2026-09-19，替代 WORLD-MAP-PLANET-V1 的 dummy biome 填充）**：
> 620×250 视口改用一张连续的 688×384 PixelLab 中国地理概念图作为地表；不再用独立 64px biome
> 拼成主地图。概念图必须保持 north-up、连续河网/山系/海岸与同一套色阶；77×62 小六边格逐格采样
> 这张同源底图的颜色，作为组成地图的 pixel-like 原子，不得填互不相干的独立贴图。镜头范围改为
> 1.0..3.0：reset 显示完整概念图，放大后可拖曳查看细节。
> 控制器只复用同一镜头公共面：右摇杆越过 0.35 deadzone 后平移，左右肩键缩放，按下右摇杆复位；
> `%TileDive` 打开时世界图不消费这些事件。控制器输入与鼠标/触摸一样只能改瞬态 zoom/offset，不能改
> `_model`、路线授权、world state 或存档。东南边界自动截图必须从真实 WorldScreen 经该输入面驱动，
> 证明 3× 镜头夹紧后 HUD 与地图动作仍留在 1280×720 framebuffer 内。
> 概念图、细格与 8 向旅人均为 presentation-only；仍不含 tile id、Button、focus、neighbor、state/save、
> RNG 或行动授权。真实移动面仍只有 caller DTO 的七个 landmark，未知规则与旅行确认零变化。
> 旅人原生 64×64，runtime 至少消费 south/east/north/west，并只根据已选路线的屏幕 delta 改朝向；
> 朝向不构成移动或位置状态。美术来源、生成 id 与历史参照见
> `assets/world_map/ASSET_MANIFEST.md` 和 `docs/design/WORLD_MAP_VISUAL_REFERENCE.md`。

> **WORLD-TILE-DIVE-V1（2026-09-19，显式替代“第二张 local map / generator 不在范围”限制）**：
> `SkeletonWorldTileGenerator` 为 77×62 atomic world cells 提供 deterministic presentation profile；每格
> 展开为 76×26 local visual cells，包含 biome、连续道路/水系、地貌物、dummy building cluster 与 dummy NPC role。
> `global_to_parts` 以全局 local coordinate 切分 world/local 坐标，故 dive view 平移跨过 atomic 边缘时不得
> 重置或出现接缝。世界图空白格双击进入 `%TileDive`，详图内可拖曳跨格、滚轮 6..12px 缩放、Esc/返回退出；
> 进入、观察、平移、缩放和退出均不得发 `move_requested`，不得推进天数、扣温饱、滚遭遇、写存档或改变 StateHash。
> 生成器禁用 `RngService` 与全局随机，只用 global coordinate hash；这些 building/environment/NPC 是待后续
> authored content 替换的视觉占位，不是可交互实体、世界事实或新 ID。
>
> 七个 canonical Qinghe landmarks 仍是 caller DTO 的唯一真实 tile 集，但 presentation 将它们嵌入中国底图的
> lower-Yellow-River/eastern corridor：`QINGHE_ATOMIC_CELLS` 是 skeleton-side 策展映射，只改屏幕地理位置，
> 不改 `coords`、edge、neighbor、visibility、travel quote 或 reducer authority。真实 Qinghe 按钮继续使用既有
> 两段 travel confirmation；dummy atomic cell 的 dive 与真实 travel action 必须是两条互不授权的输入面。

> **R10-NATURAL-SLICE-1 出行后果报价（2026-08-12）**：`SkeletonGameState.travel_offer(state,to_id)`
> 是 world `TravelResolver.quote` 与 survival `SkeletonSurvivalTick.preview_days` 的唯一组合根，返回 exact-key
> `{schema_version,quote,satiety_before,satiety_cost,satiety_after,terminal_on_arrival,allowed,reason}`。两份预演均
> Node-free、零 RNG、零 delta、不得修改 StateHash；`move_to` 在通过 `can_act` 后必须重取 offer，再由
> `TravelResolver.travel` 执行 offer 所引用的同源路径/天数，UI 不得另算脚程或每日温饱。`world_context`
> 新增 `travel_offers:{to_tile_id:TravelOffer}`；WorldScreen 先 exact-key/type/range 验证每个可达 offer，
> 任一坏 DTO 整张产品地图 fail closed，不得把缺字段编成可信的 0。路线第一行的 `路上 N 天` 只读
> `offer.quote.days_elapsed`，第二行只显示 `温饱 A→B`，避免第二份天数权威；若 `terminal_on_arrival` 则必须明写
> `抵达即断粮终局`。产品地图保留该路线与报价供比较，但重复激活时不发 `move_requested`，改为同源
> `不可前往：抵达即断粮；先完成此地行动`；executor 即使被直调仍重新报价并走 canonical validation。autonomous
> `action_candidates` 也必须消费同一 TravelOffer，只有当前可行动、报价合法且 `terminal_on_arrival=false` 才列
> 可执行 move；不得给 agent 一条玩家屏幕拒绝的捷径。unknown 可达点仍不得泄露目的地名称、POI、遭遇或掉落；温饱后果是玩家自身资源预算，
> 可经 accessibility description 披露。该 DTO 也是后续 tile-vignette exit hotspot 的唯一合法报价源，
> presentation 不得复制天数/温饱算术。
>
> **R10-NATURAL-SLICE-1 破庙抵达余量（2026-08-13）**：world authored `ruined_temple.travel_cost`
> 从 2 收窄为 1 后，新游戏从清河镇报价为 `3 天 / 温饱 100→40`，失败样本的 Day3 `80→20`；
> Day5 竹林 checkpoint 报价为 `1 天 / 40→20` 且 `terminal_on_arrival=false`。报价、地图第一/二行与
> `move_to` 仍只消费上述 TravelQuote/TravelOffer，不新增 UI 算术或权限例外。反向破庙→竹林仍为 2 天，
> 明确证明 cost 属于进入的目的 tile 而非无向边。旧 v5 存档已内嵌原 world tile，保持旧 2 天语义；本棒不
> bump save、不做 runtime overlay，旧失败档只作不可变反例，Autonomous Gate 必须从 production New Game 重跑。

> **DEMO-V1 `TileVignetteContext`**：`SkeletonMain.world_context` 新增 `vignette`，exact keys =
> `{schema_version,snapshot_hash,tile,avatar,actions,receipt}`。`tile` 只能是 world public
> `WorldTileDisplayFacts`；`avatar={condition_key,activity_key}` 只从 canonical state 派生，v1 activity 恒 `idle`；
> action exact keys = `{kind,target_id,enabled,reason,offer}`，只复述既有 scavenge / travel / boss 权限与
> TravelOffer，不新增 executor；receipt 只接本次已提交的瞬态 market/scavenge 回执。DTO 绑定 `StateHash`，
> scene/animation 不得回写它、不得把动画相位存档，也不得从 backdrop 反推 POI/遭遇/掉落/NPC 日程。

> **DEMO-V1 `SkeletonBattleReplay`**（skeleton-private derived projection）：
> `project(report:Dictionary, setup:EncounterSetup)->Variant` 只接受当前完整 BattleReport v2，成功 exact keys =
> `{schema_version,source,units,beats}`，失败 `push_error + null`，不得返回半份 replay。`source` 绑定
> `report_schema_version/encounter_id/topology_id/seed/final_state_hash`；`units` 的战前/战后 HP 只取
> `report.outcome` 并与 setup 身份闭合。每个 beat 固定键
> `{seq,turn,kind,actor_id,target_id,skill_id,amount,text,source_event_refs,unit_updates,position_updates}`；HP ledger 必须把
> `damage/status_dot/reflect/lifesteal` 重播到 outcome 终态，hit 必须紧邻 matching damage，move 必须携带并校验
> `from_zone/from_cell→to_zone/to_cell` 的 version-2 position update，未知 event、孤立
> damage、身份错配或终态不闭合一律拒绝。`move` 只产 `move_cue`，没有 from/to cell 时不得演成真实走位；
> gesture/贴图/飘字/横幅是瞬态 presentation cue，不是 canonical state，不进 reducer/save/RNG。
>
> **DEMO-V1 表现反馈**：tile vignette 背景、玩家标识、出行淡变、committed receipt 高亮、战斗卡/血条/
> 姿态与程序合成 UI 音效都只消费上述 immutable projection 或已提交 receipt。`SkeletonPresentationAudio`
> 仅生成确定性 PCM envelope（零 RNG、零外部采样、零存档）；Screen 可用瞬态 AudioStreamPlayer 播放，
> 不得让声音/动画完成回调成为 gameplay commit 条件。素材 provenance 与发布边界见
> `assets/AI_GENERATED_ASSETS.md` / `assets/LICENSES.md`。

> **R10-12 败局观察边界（2026-08-05）**：skeleton 可经唯一 facade
> `CbtDefeatAnalysis.project(report) -> Array|null` 读取 combat 的 max-3 观察 DTO；白名单没有因此开放
> `ActionExecutor`、`BattleView`、`LoadoutDef` 或任何内部类型。它只翻译本场结构化事件证据，`[]` 是合法的
> “没有受支持证据”，`null` 是坏/不兼容报告；不得把 code 译成根因、归责、反事实、胜率或 build/装备/
> 行动建议。R10-13 已在不扩边界的前提下把该 facade 接到 loss-only 产品面板；消费约束见上条。

## 输入（消费的类型，只准经对方契约入口）

**边界判据（W0-b 修订）**：不是"这个类在不在对方 CONTRACT 里"——combat_lab 的 CONTRACT 几乎列了它全部的类，那条判据不区分任何东西。判据是 **ADR-0005 #9：渲染 = 播放 BattleReport，不是现场模拟**。故 skeleton 只准两类入口：

- **① 跑一场**：`BattleSim.resolve(setup, seed, commands := []) -> BattleReport`（dict）。**D-10 起全 lab 只有一个调用点：`SkeletonMain.battle_context`**（屏侧零调用——见 §输出 该函数条目与结构门 `test_no_screen_holds_a_battle_resolution_entry_point`）。
- **L8 evidence exception**：only `sim/loot_sim_runner.gd` may call `BattleSim.resolve_probe` for the lossless battle-RNG cursor of its frozen five-row/two-cell matrix. The public entry point is `python tools/run_lootsim_bundle.py --godot <absolute> --out-root <existing-absolute-dir> [--bundle-id <safe-id>] --seed <n> --runs <n> --table <id>`. The stdlib wrapper reserves exactly one fresh bundle leaf with `os.mkdir`; it then supplies that leaf only as `--out-bundle-dir` to this headless runner. The runner refuses a missing, unsafe, non-directory, or nonempty bundle and writes only fixed `matrix.json` and `matrix.md`; after receipt hash/byte-count validation it file-syncs a private staging marker, then creates content-addressed `PUBLISHED.json` last by exclusive hard link. A post-open write, durability, or marker-creation failure removes only that private staging file; a cleanup failure is reported conservatively but cannot expose a consumer-acceptable `PUBLISHED.json`. The exclusive hard link is the commit point: once it succeeds, later staging cleanup or receipt/marker validation is diagnostic-only and must not return a nonzero result; this avoids falsely reporting failure for a marker consumers can validate after a transient read error. If cleanup of staging fails after successful exclusive publication, the publication remains successful and the leftover private file is reported. Consumers accept only a marker plus both matching receipts. Failed attempts remain incomplete and are never deleted, reused, repaired, or renamed over. Reparse/symlink checks are best-effort Windows same-user accident/race protection, not hostile-filesystem security. The fixture is ephemeral, crosses `LtLootLedger` then `Reducer.apply`, and its same-seed second sweep must exactly match ordered LootReports, post-reducer inventory hashes, material reports, and decimal cursor strings. It never calls `BattleSim.resolve` and cannot enter screens, runtime state, or saves.
- **② 查内容**（把 report 里的 ID 翻成人话）：`BattleAssembler.load_libs() -> {skills,loadouts,mindlaws,statuses,immobilize}` · `BattleAssembler.load_arena(topology_id) -> TacticalMapSpec` · `EncounterSetup` / `SkillDef` / `StatusDef` / `MindlawDef` / `TacticalMapSpec` 的 `from_json_string`；内容布局 `data/{encounters,skills,statuses,mindlaws,arenas}/*.json` 由对方 CONTRACT §内容存放 记载为公共面。~~**只取 `display_name`，不参与任何结算**。~~
  - **R2 订正（2026-07-31）：改成「只取**纯静态内容标量**，不参与任何结算」。** 新增的第二个字段是 **`StatusDef.resists`**（`{element: 万分比}`），由 `SkeletonGameState.load_status_resists()` 取出、只用于世界屏「身上」那一行的展示。**为什么这不是把限定放松成一句空话**：原限定要挡的是「握着整个 def 就会想在场景树侧算战斗」，它点名的三个字段（`max_stacks` / `low_hp_attack_ramp` / `dot`）**都要配上运行时状态与 `DamagePipeline` 的算术才有意义**；而 `resists` 是 loader 直接归一化出来的静态标量，原样印出来不需要任何战斗规则——与印 `LtItemDef.stat_mods` 的「防 +14」同类。**结构性防线一格没退**：`load_status_resists()` 返的仍是投影而不是 def，那三个字段在展示链上仍然够不着。⚠️ **万分比 → 伤害乘区那条规则**（`fold_factor_bp(GROUP_RESIST)` 的 `10000 − Σresist_bp`、夹取、`MIN_DAMAGE`）**在禁入名单上，skeleton 一个字都不许复述**——屏只准说「这条词条对这个属性是 ±N%」，不准说「这一下会挨双倍」。
  - **⚠️ 够不着的那一半（R2 逐条核过，写在这里免得下一棒重走）**：**「某一格的敌人打什么属性」skeleton 今天算不出来**，而这**不是**因为它是结算（它是彻头彻尾的静态内容）。断点在 `loadout`：`EncounterSetup.UNIT_KEYS` 里敌方单位只带一个 `loadout_id` **字符串**（无任何招式/属性字段），而 `loadout_id → slots[].skill_id → SkillDef.element` 那一步要 **`LoadoutDef`** —— 它不在 `WHITELIST[skeleton_lab][combat_lab]`，本 lab CLAUDE.md 也明写「不准敲」。R10-08 虽允许组合根把同一份 libs **交给 combat 自己的 `CbtBuildPreview` facade**，skeleton 仍不得直接读取 `libs["loadouts"]`；绕开类名去啃字典正是边界门文件头自承的「别名/鸭子类型」盲区，**能过门不等于没越界**。**缺的入口**：一个纯静态、无 RNG、不碰场景树的 `BattleAssembler.encounter_elements(setup, libs) -> PackedStringArray`（真相源仍只有一份）。门：`test_world_screen.test_the_other_half_of_the_element_story_is_still_out_of_reach`（三条断言任一红 = 那个前提动了，回来把「身上：…」接到目的地上）。
- **③ 投影一场已结算败局的观察证据**：只准 `CbtDefeatAnalysis.project(report)`；消费其闭集
  `{code, priority, evidence_refs}`，不准解析 prose、encounter/content 名称制造语义，也不准从 observation
  反推 causal diagnosis/recommendation。报告本身仍由 Main 的唯一 resolve 入口产生，屏不得为观察再打一场。
- **禁止（凡参与战斗结算者）**：`ActionExecutor` · `DamagePipeline` · `TargetRules` · `BattleView` · `MobModifiers` · `PassiveResolver` · `QiModel` · `EscapeModel` · `SimAnalysis`。碰其一 = 在场景树里重算战斗 = 破 ADR-0005 与不变量③（resolve 是唯一结算路径）。
  - ~~**目前只有人工纪律，无自动门**（硬约束 #5 全工程都还没 linter，见 STATUS）。~~ —— **已过期，2026-07-29 订正**（原句写于 W0-b `cc0b19a` 2026-07-16，门落地于 `f5cf958` 2026-07-19，本行漏回填了二十余棒；`skeleton_lab/CLAUDE.md` 早已划掉同一句，本文件 §输入 里 world_tile_lab / `WorldEncounterTrigger` / crime_law_lab / loot_lab **四条**也一直在说「`check_lab_boundary.py` WHITELIST 已同步」——**本文件此前自相矛盾**。另：原句尾巴的「见 STATUS」也已是悬空引用，STATUS 现在写的是「**不绕过 `check_lab_boundary.py` 的白名单**」，指向的正是反面）。
  - **现状**：`tools/check_lab_boundary.py` 就是硬约束 #5 的自动门，且是**默认拒绝**（`WHITELIST[skeleton_lab][combat_lab]` 只列上面声明过的公共类型/facade，不在集合即 FAIL）→ 上面这九个 combat 类**每一个都会被判违规**（九者均在 `combat_lab/` 非 prototype 路径下声明了 `class_name`，进得了该门的类注册表）。已并入 PostToolUse hook（改 `.gd` 自动跑，`tools/hooks/post_gd_check.py` 的 `GATES` 第二道），门自身有 `tools/tests/test_check_lab_boundary` 单测；R10-12 的门单测还钉住“只新增 `CbtDefeatAnalysis`、`LoadoutDef` 仍不在白名单”。
  - **仍只有人工纪律守着的，只剩该门自承够不到的两种绕法**（其文件头 §已知边界）：**变量别名 / `load("res://labs/combat_lab/…")` 字符串路径**，以及**鸭子类型**。那两条归 code review。
  - ⚠️ **纪律（本次订正的教训）**：**未声明的保守边界会腐烂成错误边界。** 「目前只有人工纪律」在写下的那天是**保守**的（宁可低估执行力），三天后门落地，它就变成了**错误**的——中间没有任何一环说谎，也没有任何一道门会红。凡是「引用别处当前行为」的句子，要么带上写下它的日期/commit 让人一眼看出可能已腐，要么就别写成现在时全称。
- **为什么不自己走 `data/` 目录读 def**：那是把对方的加载逻辑复制到本 lab（他们加一种内容类型就漂移一次），耦合**更重**而非更轻。`load_libs()` 是一次调用换整张表。**例外**：world_tile_lab 没有 `load_libs()` 式的一次性入口（下条），故 `SkeletonGameState._seed_world_tiles`/`shot_runner` 各自直接扫 `data/tiles/*.json`——同 world_sim_runner 自己的 `_load_tiles()` 惯例（每个消费者独立走 def 类型自己的 `from_json_string`），非例外之例外。
- **core**（W0-c 起实际消费）：`SaveManager.save/load_latest/save_exists`（`save_exists` 做存档存在性预检，多槽回退——`_peek_save` 不再用 `BASENAME`/`EXT` 拼 slot 0 路径，见下）· `StateHash.of`（canonical 断言）· `Reducer.apply` + `WorldDelta.from_dict`（GameState 推进，硬约束 #1）· **`RngService.snapshot_cursors/restore_cursors`（世界 RNG 游标持久化，见 Main）**。
- **world_tile_lab**（WT7a 起，2026-07-19 用户拍板把「世界地图/出行循环」移入 skeleton 范围）：判据类比上面的 ADR-0005 #9，但 world_tile_lab 首版**没有** combat 那种「resolve 单入口 + 一串禁入结算内核」的两层结构——`WorldTileState`/`WorldGrid`/`TravelResolver`/`WorldTick` 本身就是它对外的全部「算一步」原语（world_tile_lab CONTRACT §输出类型 逐项列出的公共面，没有更深一层 `ActionExecutor` 式内部机制需要挡在外面）。故四个全放行（`tools/check_lab_boundary.py` WHITELIST 已同步）：
  - `WorldTileState`：`from_json_string`/`from_dict`/`to_dict`（内容装配——`SkeletonGameState._seed_world_tiles` 读 `data/tiles/*.json`；`assemble_world_grid` 把 `state.world.tiles` 反归一化）。
  - `WorldGrid`：`from_tiles`/`tile_at`/`neighbors`/`all_tiles`/`promote_visibility`/`visibility_promotion_delta`（网格容器 + 可见度四档提升语义）。
  - `TravelResolver`：`travel(grid, from_id, to_id, rng)` 消费 world 命名流算出 `days_elapsed`/`path`/`events`。**WT7b 起 `events` 已被消费**：`SkeletonGameState.move_to` 取途中首个 `enc.*` 返回给 Main，Main 再解析 trigger 并路由到战斗屏；WT7a 的「真掷但丢弃」仅是历史。
  - `WorldTick`：`day_tick(state, rng)` 逐日推进世界（law_heat 衰减/资源恢复），产 `WorldDelta` 交 `Reducer.apply`。
  - **`WorldEncounterTrigger`（WT7b 追加）**：`from_json_string`/`is_wired`——`SkeletonWorldEncounter` 消费它把出行触发的 `enc.*` 解析成它 `encounter_id` 指向的 combat `encounter.*` 战斗模板。它是 world_tile_lab 的**内容 def loader**（三字段纯数据，无结算内核），与 `WorldTileState` 同类（「读一个 world 内容 def」入口，不是「跑一步 world 模拟」引擎）——`check_lab_boundary.py` WHITELIST 已同步（判据原文见其注释）。
  - **排除**：local map / micro scene 不在当前产品范围（ADR-0007；没有可引用的公共类型）与 `sim/world_sim_runner.gd`（一次性 headless 编排器，非契约类型，不是消费入口，也无 `class_name` 可被扫描器扫到）。
- **`TravelResolver.travel` 的 `events` 现被消费（WT7b）**：WT7a 刻意丢弃，WT7b 起 `SkeletonGameState.move_to` 把途中第一个触发的 `enc.*` 返回给 Main 路由到战斗屏——出行→战斗竖切的落地点。
- **crime_law_lab**（CL7a 起，2026-07-25，crime_law_lab 接入可玩游戏的地基阶段）：判据同 world_tile_lab——crime_law_lab 的 `ClWantedState`/`ClLawSim` 是玩家通缉聚合的**数据/形状类型** + 执法日 tick/追捕掷骰**求值原语**（纯 RefCounted + loader/shape gate + 只产 WorldDelta/seam dict 不 mutate，无结算内核），与 `WorldTileState`/`WorldTick`/`TravelResolver` 同类「读/校验/跑一步」入口，无更深一层需挡在外面的机制，故放行（`tools/check_lab_boundary.py` WHITELIST 已同步 `skeleton_lab → crime_law_lab → {ClWantedState, ClLawSim, ClCrimeLedger, ClCrimeEvent, ClCrimeDef}`）。
  - `ClWantedState`（CL7a）：`new_empty()`（`SkeletonGameState.new_game` 播种 GameState 顶层 `wanted` 空子树）· `is_valid(wanted)`（`SkeletonGameState.is_valid` 委托的 wanted 深校验——其类注释明写的 skeleton 对接落点，同 `world.tiles` 委托 `WorldTileState` 的分工）· **`TIERS`**（`SkeletonBattleLog.WANTED_TIER_TEXT` 的英文枚举权威，通缉面板中文档位翻译）。
  - `ClLawSim`（CL7b，犯罪接入的动态阶段）：`day_tick(state, rng) -> Array[WorldDelta]|null`（`SkeletonGameState.move_to` 逐日循环内每天跑一次，wanted.* 通缉热度衰减，零 RNG）· `roll_pursuit(state, rng) -> Variant`（`move_to` 到达后跑一次，读到达 tile law_heat + wanted_tier 掷 `crime` 流判追捕，产 `enc.*` seam 意向 dict / `{}` 无追捕 / `null` fail-loud）。**与 crime_sim_runner 每日语义有意分叉**：harness 每天一掷=调参模型；skeleton 每次移动到达一掷=游戏流。清白玩家 chance≤0 触 rng 前返回、不实例化 `crime` 流（游标不漂移）。**追捕优先**：触发则追捕 enc 覆盖本次出行遭遇。**追捕战已回写 wanted/law_heat**：`SkeletonMain._enter_world_battle` 用屏上同一份 BattleReport 的 `result` 调 `ClLawSim.resolve_pursuit` 产 delta，再经 Reducer 施加；非追捕战不回写这些字段。
  - **追捕触发器复用 `WorldEncounterTrigger` schema**：crime_law_lab 的 `data/encounter_triggers/six_doors_pursuit{,_dragnet}.json` 与 world_tile_lab 的世界遭遇触发器同 schema，`SkeletonWorldEncounter.resolve_trigger` 经多目录 fallback（`TRIGGER_DIRS` 依序试 world_tile_lab + crime_law_lab 两目录）读之，仍反序列化为 `WorldEncounterTrigger`（world_tile_lab 类），**不引入 crime_law_lab class_name**——读对方 `data/*.json` 是公共面消费（同读 combat 的 `data/encounters/*.json`），非跨 lab 类引用。
  - `ClCrimeLedger` / `ClCrimeEvent` / `ClCrimeDef`（**玩家犯案入口**，2026-07-25）：skeleton 补上「玩家在游戏内犯罪」的 UI 触发点，让可玩犯罪闭环有起点（犯案 → wanted/law_heat 升 → 移动时被六扇门追捕）。判据同上——三者均无结算内核：`ClCrimeDef`=罪行内容 def loader（`SkeletonGameState.load_crime_defs` 读 crime_law_lab `data/crimes/*.json`，同 `WorldTileState` 读 tile def）、`ClCrimeEvent`=运行时罪案记录 loader（`ClCrimeEvent.from_dict`，纯数据）、`ClCrimeLedger`=作恶结算**求值原语**（`commit(state, event, crime_defs) -> Array[WorldDelta]|null`，只产 delta 不 mutate，同 `WorldTick`/`ClLawSim`）。`SkeletonMain._on_crime_requested` 构造 `ClCrimeEvent` → `ClCrimeLedger.commit` → `Reducer.apply` 抬 `wanted.*` + 所在 tile `law_heat`（硬约束 #1，不直接写 state）；commit `null`（fail-loud：event 构造失败/边界违背/crime_id 不在 crime_defs）→ push_error 停在原状态、不崩。**犯案不推进日**（day=current_day）、**不掷 RNG**（commit 全确定性算术）。**任何 tile 可犯任何罪**（首拍简化；tile 适配罪行留后续）。**D-13 起本函数第一件事是力竭前置**（`can_act` 不成立 → push_error 停在原状态、仍回世界屏）：作恶是一次**改变世界**的行动，且放行它等于让力竭玩家零代价把 law_heat 刷上去、回血后再享受成果 —— 又一条「等下去只会更好」的免费机制。

- **loot_lab**（L9a 起，2026-07-25，「把 loot 接到玩家面前」——L1–L5 内核的第一个玩家可达出口；**L9b 起补上装备→build 桥**）：判据同 world_tile_lab/crime_law_lab——六个放行类均无结算内核，是「读/校验/跑一步/一次投影」入口（`tools/check_lab_boundary.py` WHITELIST 已同步 `skeleton_lab → loot_lab → {LtInventory, LtItemDef, LtLootTableDef, LtLootSystem, LtLootLedger, LtBuildAssembler}`；对齐 loot_lab CONTRACT「④ check_lab_boundary 预案」列的同一份清单，至此全部兑现）。
  - `LtInventory`：`new_empty()`（`SkeletonGameState.new_game` 播种 GameState 顶层 `inventory` 空子树）· `is_valid(inventory)`（`SkeletonGameState.is_valid` 委托的深校验——其类注释明写的「L9 skeleton 集成」对接落点，同 `wanted` 委托 `ClWantedState` 的分工）。
  - **D-4b（2026-07-26）/ADR-0012 M5-satiety（2026-08-11，恢复通道的 skeleton 那一半）**：消费 **`LtLootLedger.consume(state, item_def)`** 的三值语义同 `equip`/`learn`，由 `SkeletonMain.consume_deltas` 调用；`null` 包含「所有 authored 效果维都已满」这条 skeleton 侧前置。只读字段 **`LtItemDef.consume_effects` / `CONSUMABLE_TYPE`**；`_consume_choices` 直接问 `SkeletonGameState.consume_effect_deltas` 判可用，mixed 药在满血但温饱未满时仍可服。**无新增白名单类**。效果 delta 归 skeleton 产（层次纪律，硬约束 ⑤：hp/satiety 落点与上限都是本 lab 字段，loot_lab 不应知道）——库存扣减与全部可推进效果由 Main **同一批** `Reducer.apply`。
  - `LtItemDef` / `LtLootTableDef`：`from_json_string`（`SkeletonGameState.load_item_defs` / `load_loot_tables` 读 loot_lab 的 `data/items/*.json` / `data/loot/*.json`——**读对方 `data/` 是公共面消费**，同 `_seed_world_tiles` 读 world_tile_lab tiles、`load_crime_defs` 读 crime_law_lab crimes，见 §输入「为什么不自己走 data/ 目录读 def」的例外条）· 只读字段 `id`/`display_name`/`roll_count`/`entries`/`guaranteed`。**skeleton 只读 loot_lab 的 `data/`，从不写。**
  - `LtLootSystem`：`roll(table, rng) -> LootReport|null` + `STREAM_NAME`（`SkeletonGameState.scavenge` 唯一 RNG 消费点，走 `loot` 命名流）。
  - `LtLootLedger`：`grant(state, report) -> Array[WorldDelta]|null`（只产 delta 不 mutate，同 `WorldTick`/`ClCrimeLedger`）· **`equip(state, item_def, slot)` / `unequip(state, slot)`（L9b，世界屏行装面板）**——同样只产 delta，由 `SkeletonMain._commit_inventory` 经 `Reducer.apply` 施加；三值语义逐条落地（`null` = fail-loud 停在原状态 / `[]` = 合法退化「已装同物·槽已空」**不存盘** / 非空 = 落账 + `_persist`）。**`learn` 仍未消费**（功法参战递延 L11，v1 惰性台账对战斗零效果）。
  - **`LtBuildAssembler`（L9b，2026-07-25）**：`augment(character, inventory, items) -> Dictionary|null` —— 装备→build 桥，纯静态**每战一次的投影**（只造 raw Dictionary、不 mutate 入参、零 RNG、不引任何 combat class_name、无结算内核，与 `LtLootLedger` 同类）。唯一消费点 = `SkeletonWorldEncounter.assemble`（见 §输出 该类条目）。**永不回写 `GameState.player.stats`**（loot_lab 决策 #5：持久层永远存基础未装备 stats）。

## 输出（产出的类型，字段级）

- **SkeletonMain**（`main.gd`，W0-a 路由；W0-c 存档编排）：根节点 + 场景路由 + **GameState 的唯一持有者与存盘者**，是 `run/main_scene` = `res://labs/skeleton_lab/main.tscn` 的脚本。**非 autoload**（SESSION_PROTOCOL §6；路由与 state 都不需要全局可达 → 无全局状态 → 可被单测直接 `instantiate()` + `add_child`，不需要替身——这也让「跨实例持久」可以在测试里用第二个 Main 实例诚实模拟冷启动）。
  - **存档编排（W0-c）**：`DEFAULT_SAVE_DIR = "user://saves"`（可 `set_save_dir` 注入，测试用临时目录）。`has_save()`/`_peek_save()`：**先查存在再 load**（`load_latest` 对"一个档都没有"会 push_error——对它是异常、对首次启动是正常，直接探测会污染日志与测试）；**损坏/形状不符 = 无档**（否则「继续」变成按了没反应的假按钮）。**存在性查询走 `SaveManager.save_exists`（多槽回退）而非只查 slot 0**（codex 评审 finding #2）：`load_latest` 本身逐槽回退，预检只查 slot 0 会在「主槽提交前崩溃、只剩 `save.1.json` 好档」时误判无档、绕过回退恢复；skeleton 不得硬编码 core 的槽命名格式，故交 `save_exists` 判。`game_state()` 单测钩。
  - **自动战斗 = 进入即定**（ADR-0005：表达在战前，渲染只是回放）：`_enter_battle` 在**路由进战斗屏时**就 `advance_after_battle` + `SaveManager.save`（第 N 战用 seed S → 立刻记 N+1 战/S+1），**不设「战斗结束」回调**——结果在你决定打它的瞬间即已确定，battle 屏保持纯渲染。
    - **D-10 历史：菜单战斗与世界战斗完全同形**——`_enter_battle` 现在 `menu_battle_setup`（固定模板 + 当下玩家 + 装备投影）→ `battle_context(setup, seed, MENU)` 里那唯一一次 resolve → `goto` + 用**同一份** `ctx["report"].outcome` 落 hp/战绩。装配失败 → push_error 回菜单、**不推进不存盘**。现行产品菜单不再调用该 helper；「继续」读档后按已存落位进 Town/World，镇内对手是玩家可见的主动战斗入口。
    - **D-15（2026-07-26）历史：「新游戏」不再先打一场。** `_on_new_game_requested` = `new_game()` → `_world_rng = null` → **`_persist()`** → **返回清河镇**（改动前是 `_enter_battle()`；`_persist` 那一行是把原本埋在 `_enter_battle` 里的存盘搬到外面，新游戏落不落盘的行为未变）。随后「继续」也收口为读档返镇，`_enter_battle` 仅保留历史回归门。
      - **病灶是一次组合式回归**：W0-c 时**世界屏还不存在**，「新游戏 = 开一局、打一场」是当时唯一合理的语义；WT7a 长出世界屏后它该变成「开一局新的世界」，而 D-10 又让那一场**真的扣血** → 玩家按「新游戏」进世界时带着**实测 27/120** 的残血（duel_rival 首战）。**D-12 那一整套以满血 120 起算的难度数字因此描述的不是主入口**；D-13 之后更疼：27 血出门一场埋伏就到 0，而那时行囊是空的 = 直接进死局。D-10 的报告写过「『继续』变成了每按一次消耗 hp 预算的按钮」，**但没人把它连到「新游戏走同一条 `_enter_battle`」** —— 两条路径共用一个函数，报告只讨论了其中一条。
      - **为什么不是「让那一场不计 hp」**：新游戏该发生的是**开局**。一局的起点必须是那局的**基线状态**（满血 120 / `battles_fought` 0 / `next_seed` BASE_SEED / 世界播在出生 tile 第 0 天），否则「这局有多难」从第一秒起就没有分母。而「不计 hp 的战斗」是凭空多出的第二种战斗语义（仍 +1 场次、+1 种子），本阶段的教训恰恰是每条「免费的机制」最后都变成最优解（D-13 的 HP=0 吸收态、P1 的被擒优于逃脱）。
      - **现行「继续」按存档落位路由**：`_on_continue_requested` 与 `_enter_battle` 没有调用关系；已保存
        `player_tile == tile.qinghe.town` 时进入 Town，镇外则进入 World，集成门钉住路由及完整 StateHash 不变。
      - **保留的菜单演武 helper 本身仍扣血、记战绩**（`_enter_battle`），只用于历史装配/落账回归，不冒充玩家可见入口。
      - 门：`test_skeleton_main.test_new_game_starts_a_fresh_town_run_at_full_hp_without_fighting`（**变异钉**：改回 `_enter_battle()` 即红，首行红字是「按「新游戏」进清河镇时不该是残血：气血须是满的 120」）· `test_new_game_button_routes_to_town`。
  - **本局的种子（D-17a，2026-07-26）**：`_run_seed`（`-1` = 未注入）+ `set_run_seed(s)`（测试注入，同 `set_save_dir` 惯例）+ `_fresh_run_seed()`（注入过就用注入值，否则现取时钟）+ **`run_seed_from_clock() -> int`（`static`）= 全 lab 唯一的时钟读取点**。
    - **`Time.get_unix_time_from_system() * 1000.0` 取毫秒（≈1.78e12）——必须 < 2^53**：存档是 JSON，`CoreNum.coerce_int` 无量级守卫。**不准改成 usec、不准塞 int64 hash**（`2^53+1` 会当场打红信封完整性校验、让玩家回落上一份档）。门 `test_game_state.test_a_millisecond_run_seed_survives_the_save_round_trip`。
    - **两个开局入口共用它**：`_on_new_game_requested`（「新游戏」）与 `_on_world_requested` 的**无档回落那一支**（「世界」按钮）—— 只改一个 = 另一颗按钮仍走写死的剧本。**`_on_continue_requested` 不动**（读档自带 `run_seed`；老档 → `BASE_SEED` → 与今天逐位相同）。
    - **`world_rng_seed() -> int`（单测钩）返回 `_get_world_rng().world_seed()` 的真值**，**不是** Main 缓存的副本 —— 钩子与被测对象分叉正是 D3 的病灶形状（读缓存的钩子在「种子没真喂进 `RngService`」时照样绿）。
    - **`check_rng.py` 看不见时钟**（其文件头 §已知边界 明写「非 RNG 不确定源（`Time.*`/`hash()`）本门不拦」），故另有源码扫描门 `test_skeleton_main.test_only_one_place_in_main_reads_the_clock` 兜底：`main.gd` 里 `Time.` 只准出现在 `run_seed_from_clock`，且**不准出现无参 `new_game()`**（= 一个忘了传种子、会安静退回常量世界线的开局入口 —— 这种缺陷要跑满一局才看得见）。
  - **世界（WT7a；D-17a 换根种子）**：`_get_world_rng()` 惰性持有一条 `RngService`（**根种子 = `SkeletonGameState.run_seed(_state)`，D-17a 之前是编译期常量 `BASE_SEED`** —— 这是整棒唯一让 run seed 生效于**世界线**的一行），全程存活于 Main（**世界屏每次 `goto` 都是新实例，不能让屏持有**——同 TravelResolver CONTRACT「rng 由调用方持有，跨多次出行累积游标，非每次重置」）；「新游戏」会重置它（`_world_rng = null`），使新一局的世界流从确定性起点重开。**读档/按世界（`_on_continue_requested`/`_on_world_requested` 采纳读档或新开 state）同样 `_world_rng = null`**，令惰性首用时据 `_state` 的存档游标（`world_rng_cursors`）经 `RngService.restore_cursors` 重建——**读档续玩的世界流续接退出前游标**（codex 评审 finding #1）；新游戏/旧档无游标 → 空快照 restore 为 no-op、仍从 `BASE_SEED` 起（不改新游戏确定性）。`_on_world_requested`：`_state` 为空（本次启动还没按过新游戏/继续）→ 先按存档流程备好一份（有档读档、没档新开）再 `goto` 世界屏；`_state` 非空 → 直接用当前进度，不覆盖。`_on_move_requested(tile_id)`：**Main 先经 `SkeletonGameState.move_to` 算完新 state**（与战斗屏「先 goto 后推进」顺序相反——世界屏要渲染移动后的结果，必须先有新 state），**再看途中是否触发遭遇（WT7b 竖切）**：`move_to` 返回的 `encounter` 非空 → `_enter_world_battle(enc_id)`（装配 EncounterSetup 打一场，打完回世界屏）；空 → 直接 `goto` 世界屏。`_enter_world_battle`：**先过力竭前置**（D-13：`can_act` 不成立 → push_error 停在原状态、回世界屏。**世界战斗的唯一入口，故一道就盖住 boss 与出行遭遇两条路**；出行那条本来就被 `move_to` 挡在上游，实际守的是「强敌·挑战」按钮与将来任何新接的世界战斗入口）→ `SkeletonWorldEncounter.build_setup(enc_id, 玩家)` 装配（enc 未装配 encounter_id / 装配失败 → 不打、直接回世界屏）→ **若是追捕遭遇（`ClLawSim.TIER_PURSUIT_ENC.values().has(enc_id)`）则玩家改用 flee 装配**（见下条）→ `goto(BATTLE, battle_context(setup, next_seed))` → `advance_after_battle`（进入即定，battles_fought/next_seed +1）。**追捕结算回写（6215320）**：追捕遭遇还会据这一份 report 的 result → `ClLawSim.resolve_pursuit(state, result, tile_id)` → `Reducer.apply` 写回 `wanted`/`law_heat`（逃脱减 heat/wanted、被擒清 wanted 减 heat）。**D-10：全场只 resolve 一次，三个消费者共用同一个 report dict**——resolve 收进 `battle_context`，故 ① 战斗屏（随 context 下推、只播放）② 追捕回写 ③ `advance_after_battle(_state, report.outcome)`（hp 落盘 + 战绩落账）拿到的**是同一份**。演进史三步，每一步删掉的都是一次白烧的全量结算：D-2 之前**追捕分支**为拿 result 自己复算一次、用完即弃 → D-2 提成全体世界战斗共用 → **D-10 又把战斗屏那一次去掉**（在此之前每场非追捕世界战斗 resolve 两次，两份 report 实测逐位相同）。**回写不错配**因此从「靠同 setup+同 seed 的确定性推理」变成结构事实。**这是「进入即定」的直接推论**：结果在按下的那一刻就已确定，故 Main 在路由进战斗屏时就知道它、就该把后果落进 state；屏仍是纯渲染、不加「战斗结束」回调（ADR-0005 #9）。`_on_navigate_requested(WORLD)`：回世界屏带当前 `_state`（战斗屏「返回」经此回世界屏——世界状态战斗前已推进、战斗未动它）。**移动 + 世界触发的战斗都写盘（WT7c）**：抽出 `_persist()`（= 存盘前把 `_world_rng.snapshot_cursors()` 编码进 `_state[world_rng_cursors]`（finding #1，`_world_rng` 已实例化时）+ `SaveManager.save(_save_dir, _state)` + 失败 push_error）供三处「进入即定」锚点共用——内部 `_enter_battle` helper（打一场后）/ `_on_move_requested`（`move_to` 提交后**无条件**存，含未装配遭遇的 tile，故走完一步世界进度即持久）/ `_enter_world_battle`（`advance_after_battle` 后）。**存盘时机 = 「进入即定」的世界版**：世界移动是一次离散、确定、已提交的状态推进，同战斗进入一样在提交点即持久（不设「退出时存」钩子——skeleton 无退出回调；每次存盘是完整原子快照，可复算、崩溃安全）。**恢复入口**：冷启动后的「世界」与「继续」都经 `_peek_save` 读回同一持久快照；前者始终渲染世界屏，后者按已保存 `player_tile` 路由 Town/World；两者都不自动开战或改写快照。
  - **玩家犯案入口（2026-07-25）**：`_ready` 一次性加载 `_crime_defs = SkeletonGameState.load_crime_defs()`（`{crime_id: ClCrimeDef}`，**只读全程不变**）。`_goto_world()`（四处「回世界屏」锚点——`navigate(WORLD)`/世界按钮/移动无遭遇/未装配遭遇回退——共用的私有路由助手）在 context 里带 `state` + `_crime_choices()`（`[{id, display_name}]`，按 crime_id 字典序，display_name 空退回 id），使世界屏「作恶」区**屏保持无数据加载**、crime_defs 由 Main 下推。`_on_crime_requested(crime_id)`：构造 `ClCrimeEvent`（`instance_id = _next_crime_instance_id(crimes)` = **台账现有最大编号 +1**，**非 size+1**——`is_valid` 只验 `crime#NNNNNN` 格式、不验唯一/连续，size+1 对有空洞/重复的坏档会撞既有 ID；台账满[>999999] 返回 `""` → push_error 停在原状态，避免生成 7 位被格式门拒的静默失败[codex#3 finding 1，de7a9fa]；tile_id=当前所在、day=当前日）→ `ClCrimeLedger.commit(_state, event, _crime_defs)`（**结算层同时拒重复 instance_id**）→ `Reducer.apply` → `_persist()`（同 move 后存盘）→ `_goto_world()` 重建世界屏（通缉面板更新）。**不推进日、不掷 RNG**。commit/reduce 失败（`null`）→ push_error 停在原状态、不崩（最小首拍）。
  - **搜刮入口 + 存档迁移器注入（L9a；SE2-M3 扩展）**：`_ready` 加载物品/掉表目录；`_peek_save` 注入 `save_state_migrations()`。`_goto_world(loot := [], scavenged_now := false)` 的 `loot` 是已翻译的瞬态回执 parts。`_on_scavenge_requested()` 可给资源-only 格传 null table；登记了但目录缺失仍 fail-loud。调用 `scavenge` 后只在 `committed=true` 时 `_persist()` 并显示回执，避免冷却/无来源的绕过信号伪装成“一无所获”；回执由物品 display_name 与聚合 `货资 N 份` 组成，raw key 不下推。世界屏从 state 同源聚合 `行囊/货资/余材`，source gate 问 `has_scavenge_source`，不加载内容、不新增节点/context 键。
  - **行装入口 + 装备投影（L9b，2026-07-25 —— 让 loot 真的改变战斗的那一半）**：`_goto_world()` 再多带两个键 `equippables` = `_equip_choices()`（行囊里 `item_type ∈ LtItemDef.EQUIPPABLE_TYPES` 且目录里查得到 def 的物品，按 id 字典序；**已装在身上的仍列出**——再配一次是 ledger 的幂等退化，而「同槽换一件」正要靠它点得到）+ `equipped_rows` = `_equipped_rows()`（五个固定槽当前状态，按 `LtInventory.EQUIP_SLOTS` 序）。`_on_equip_requested(item_id)`：`_item_defs` 查 def（查不到 → push_error 停在原状态、仍回世界屏）→ `LtLootLedger.equip(_state, item, item.equip_slot)`（**槽位由物品自己的 `equip_slot` 决定，不由屏指定**）→ `_commit_inventory`。`_on_unequip_requested(slot)`：`LtLootLedger.unequip(_state, slot)` → `_commit_inventory`。`_commit_inventory(deltas, what)` 是两者共用的结算尾巴，把 ledger 三值逐条落地：`null` → push_error 停在原状态；`[]`（已装同物 / 槽已空）→ **不存盘**（state 一位未变）；非空 → `Reducer.apply` + `_persist()`。**三条路径都 `_goto_world()`**（按了必须有反应，哪怕反应是面板原样重绘）。**不推进日、不掷 RNG**（装备是当前日内的动作，ledger 全确定性算术）。`_item_name(item_id)` 从 `_loot_names` 抽出（搜刮回执与行装面板共用同一套「查不到退回裸 ID」兜底）。`_inventory()` 私有助手统一取 `_state.inventory`。`_enter_world_battle` 的 `build_setup` 调用**多传 `_inventory()` + `_item_defs`**——这是装备真正进战斗的那一行（投影落在 `SkeletonWorldEncounter.assemble`，见其条目；**追捕 flee 装配同样吃装备**）。
  - **战利品入口（Q-1，2026-07-31 —— 让「打赢一场仗」本身产生收益）**：`_enter_world_battle` 在 `battle_context` 之后、`goto(BATTLE)` **之前**多做一步 `_take_spoils(enc_id, report.result)`，并把翻好的中文名塞进 `ctx["spoils"]` 交战斗屏印在战报末尾。`_take_spoils(enc_id, result) -> Array`：`SkeletonGameState.battle_spoils_table_id(enc_id)` 解析出 `loot.*`（空串 = 这一场按设计不掉，**静默返回空、不 push_error** —— boss/追捕/未登记的遭遇占绝大多数，在这里报错等于每打一次 boss 就灌一条假警报）→ `_loot_tables` 查 def（**登记了却查不到 = 内容缺失，push_error**，同搜刮那侧）→ `SkeletonGameState.battle_spoils` → 把新 state 装回 `_state`，返回 `[item.*]`。**不落盘、不路由**（尾部那一次 `_persist()` 已把 state 与前进后的 `loot` 游标一并存下，同搜刮的「state 与游标必须同一时刻持久」纪律）。**三批 delta 路径两两不相交**（战利品只碰 `inventory.owned`、追捕回写碰 `wanted`/`law_heat`、战果落账碰 hp/record/+1/+1），故各自 `Reducer.apply`、顺序无关。
    - **`ctx["spoils"]` 是 Main 加的键，不在 `battle_context` 里**（它依赖 `report.result`，而 `report` 正是 `battle_context` 的产物 —— 收进去会绕成环）。战斗屏对缺键的默认是 `[]` = 少印一行，故 `shot_runner` 那条注入路径**没有**这个键也照常出图。**⚠ 这同时是本棒已知的一处分叉**：`shot_runner.after_battle` 没接战利品（接了会打红 `test_shot_runner.test_after_battle_lands_exactly_what_the_runtime_battle_path_lands`，而那份测试不在 Q-1 owns），于是 `--after-battle` 截出来的行囊比真实游戏少了那一份 —— 记在 STATUS「下次建议」第一条，**不是设计意图**。
  - **战前 build 选择 + boss 入口（S3，2026-07-25）**：`_goto_world()` 再多带两个键 `builds` = `_build_choices()`（`[{id, display_name, current}]`，**按 `SkeletonGameState.BUILD_CHOICES` 序**——候选集与顺序的权威在 GameState，Main 不另抄；`display_name` 从 `SkeletonBattleLog.BUILD_NAME` 查，缺失退回裸 id）+ `boss` = `_boss_offer()`（`{enc_id, display_name, tile_id, here, knockdowns}`；`_state` 空 → `{}` 使屏整区隐藏）。`_on_build_requested(loadout_id)`：`SkeletonGameState.set_loadout` → `_persist()` → `_goto_world()`（**不推进日、不掷 RNG**；越界 id 由 `set_loadout` fail-loud，本函数照常存盘 + 面板原样重绘）。`_on_boss_requested()`：`can_fight_boss` 不成立 → push_error 停在原状态回世界屏（按钮那侧已 disabled，这是第二道闸，同搜刮冷却的处理）；成立 → **`_enter_world_battle(BOSS_ENC)`，与出行遭遇完全同一条装配/路由/存盘路径**（玩家当下 stats + 已选 build + 装备投影 + 「进入即定」推进存盘，一条也不特殊；差别只在触发方式：出行是掷骰撞见，boss 是站对地方按按钮）。
    - **与追捕强制覆盖的关系（钉死）**：玩家选的 build 写进 `GameState.player.loadout_id`（常态 build），追捕遭遇仍走 `_pursuit_player()` 换 `PURSUIT_PLAYER_LOADOUT`——后者是**战斗装配期的临场投影、不回写 state**，故两者互不影响。门 `test_skeleton_main.test_pursuit_still_forces_breakout_loadout_over_the_players_choice`（变异钉：去掉 `_pursuit_player()` 分支即红）。
    - **`_world_named(setup, enc_id) -> EncounterSetup`**：把已装配 setup 的**展示名**换成 `SkeletonBattleLog.WORLD_ENCOUNTER_NAME[enc_id]`（表里没登记的 enc 原样返回 → 既有出行遭遇行为逐位不变）。**为什么需要**：战报抬头默认取 combat 遭遇模板的 `display_name`，而 boss 复用的是 S5 平衡测试模板（名字叫「S5 Pareto·boss 格·控制流」）——那是给矩阵报告读的开发期标识，摆到玩家眼前是错的。**只改 `display_name`，units/topology/objective/doctrine 全部原样 round-trip**，不影响任何结算；`from_dict` 万一失败则退回原 setup（宁可名字难看，也不因改个名而打不成仗）。
  - **参悟入口 + build 解锁门限（G1，2026-07-26 —— 把「刷一个地点」接到「换一套 build」上）**：`_goto_world()` 再多带两个键 `learnables`/`learned_count`（见下方 `world_context`）。**`_on_learn_requested(item_id)`**：目录里查不到该 item → push_error 停在原状态回世界屏（同 `_on_equip_requested`）；查得到 → `LtLootLedger.learn(state, item_def)` → **复用 `_commit_inventory`**（与装备/卸下同一条结算尾巴：null = fail-loud 停在原状态、`[]` = 幂等退化不存盘、非空 → `Reducer.apply` + `_persist`，三条路径都回世界屏）。**不推进日、不掷 RNG**。品类/`learn_skill_id`/已持有三条前置校验**全归 ledger**，Main 不复述内容规则。
    - `_build_choices(state, item_defs)` 的每项由 S3 的 `{id, display_name, current}` 扩成 **`{id, display_name, current, unlocked, requirement}`**：`unlocked` 权威判据 = `SkeletonGameState.is_build_unlocked`（与 `set_loadout` 的第二道闸共用同一判据）；`requirement` = 「要参悟哪本秘籍」的**秘籍中文名**，由 `_manual_name_for_skill(item_defs, skill_id)` **反查物品目录**得来（名字权威留在 loot_lab 的 data，skeleton 不复写一份 → 内容改名不漂移；查不到退回裸 `skill.*` id）。**未解锁的仍然列出**（屏把按钮 disabled）——同「强敌」按钮不藏起来的处理：玩家得先看见「有这么一套武学、要去找那本秘籍」，才谈得上为它去刷一个地点。
    - **⚠ 追捕的强制覆盖不受门限约束**：`world_battle_setup` 遇追捕遭遇仍无条件走 `_pursuit_player()` 换 `PURSUIT_PLAYER_LOADOUT` —— 那是**系统在追捕时强制换的战斗装配、不是玩家选择**，玩家一本秘籍没参悟时被追上仍必须拿到脱离 kit，否则 `5d2a84d` 修的「追捕必被擒」会以「新手最容易被追捕」的最坏形式复发。门：`test_skeleton_main.test_pursuit_override_ignores_the_unlock_gate`（变异钉：给该分支加一道 `is_build_unlocked` 判断即红）。
  - **服药入口（D-4b，2026-07-26 —— 把 D-4a 造好的恢复通道接到玩家面前；在此之前 `LtLootLedger.consume` **全仓零调用点**，而 hp 自 D-2 起跨场持久且**没有任何恢复通道** → hp 归 0 的存档每一场必败）**：`_goto_world()` 再多带一个键 `consumables`（见下方 `world_context`）。**`_on_consume_requested(item_id)`**：目录里查不到 → push_error 停在原状态回世界屏（同 `_on_equip_requested`/`_on_learn_requested`）；查得到 → `consume_deltas(_state, item)` → **复用 `_commit_inventory`**（三值语义与装备/参悟同一条尾巴）。**不推进日、不掷 RNG**。
    - **`consume_deltas(state, item_def) -> Variant`（`static`、纯）**：服一件消耗品要改的**一整批** delta = `LtLootLedger.consume` 的「`inventory.owned.<item>` op:add −1」+ `SkeletonGameState.consume_effect_deltas` 按固定 `hp→satiety` 顺序产出的效果 delta。三值原样透传（`null` fail-loud / `[]` = 无效果的消耗品，如毒药粉 / 非空正常）。
      - **⚠ 全部 delta 必须同一批**：`Reducer.apply` 的原子性是**按批**的。拆开会出现药已扣但气血/温饱只落一半的合法坏态。门 `test_skeleton_main.test_consume_and_heal_land_in_one_batch_so_a_rejected_heal_cannot_eat_the_pill` 与 `test_full_hp_can_consume_a_mixed_pill_for_satiety`。
      - **全部效果维都已满 → `null` 而非 `[]`**：单独满血不再足以拒绝；mixed 药若温饱仍有缺口必须可用。只有 `consume_effect_deltas` 为空且 authored effects 非空时才 fail-loud，避免白烧物品。
    - **`_holds(owned, item_id) -> bool`（墓碑键判据，D-4a 定案的语义在 skeleton 侧落地）**：**判「持有」一律 `count >= 1`，不是 `owned.has(id)`**。`consume` 用掉最后一个只能把计数留成 **0**（Reducer 无删键 op），于是 `owned` 里会长期躺着**计数为 0 的墓碑键**；拿 `has()` 判会让用光的东西继续列在「可配上 / 可参悟 / 可服用」里 = 按下去就被 ledger fail-loud 的假按钮。三张候选表（`_equip_choices`/`_learn_choices`/`_consume_choices`）共用本判据。门（变异钉③）`test_tombstone_keys_are_never_offered_again`。（世界屏那行「行囊 N 件」是**求和**，0 计数贡献 0，不受影响。）
  - **药的可数与可判断浪费（X3，2026-07-29 —— 「游戏没有任何地方提前告诉玩家药要紧」）**：D-4b 把恢复通道接到了玩家面前，但**服用按钮只有名字与回血量**。`reports/x2_death_triage.md` 的三策略分解实测：21 次死亡里 **16 次**只差「用药纪律」这一件事（那条脚本「不满血就吃」，把回血 30 的药灌进 1 点擦伤；换成「力竭必喝 / 重伤且不浪费才喝」就活满 60 天），而在此之前**游戏唯一提到药的地方是 D-13 那两句力竭文案** —— 它只在玩家**已经动不了**的那一屏才开口。本条**纯信息、零经济**：不新增动作/信号/WorldDelta 通道，不改遭遇率·失血·掉落·天数中的任何一个，`%Box` 直接子节点仍是 21（无结构 drift）。三处落点：
    - **服用按钮报存量**：`consume_action`/`consume_waste`/`consume_full` 三种文案统一多一格 `×%d`（`count`）。满血那一档也报——「家底有多厚」正是「要不要出这趟门」的输入。门（**变异钉①**）`test_world_screen.test_the_medicine_button_counts_the_bottles_you_actually_have`（1/3/12 瓶必须说出三句**不同**的话）+ `test_skeleton_main.test_the_pushed_stock_is_a_count_not_a_flag`（下推的是计数不是 0/1 旗标，且墓碑键不得因此复活）。
    - **服用按钮报浪费**：缺口装不下整瓶时改用 `consume_waste` 文案（`回气血 H · 浪费 W`）。**`waste` 在 Main 算、不在屏里算**（要读 hp 与上限的关系 = 持久层规则，同 `usable` 落在 Main 的理由），且**判据不自己写一遍 `mini(heal, 缺口)`，而是问 `SkeletonGameState.heal_deltas` 本人**（`_heal_waste`）——那条上界夹取是「服一瓶药到底把 hp 写成几」的唯一权威，在展示侧另抄一份就是**第二份真相源**（上限规则一改，按钮上的「浪费」立刻开始说假话且没有一环会表态；本仓已因此翻过三次车）。门（**变异钉②**）`test_world_screen.test_the_medicine_button_says_exactly_how_much_a_dose_would_waste`（差值形式：期望浪费量由 `回血量 − 缺口` **算出**；另有两格边界要求缺口 ≥ 回血量时**不挂**浪费提示，挡住「无条件挂一句」）+ `test_skeleton_main.test_the_waste_reading_equals_what_the_dose_actually_loses`（**把显示焊在结算上**：`真回上来的血 == 屏上的回血量 − 屏上的浪费量`，逐个缺口验）。
    - **⚠ 「会浪费」的按钮照常可按、绝不 `disabled`（这是判据，不是措辞）**：缺 1 血时开一瓶回 30 的药在常态下是亏，但在「只剩这一瓶、下一格匪患 30%」时可能恰恰是对的。屏的职责是让玩家**知道**代价，替他做决定是另一回事 —— 那正是 X2 里 `greedy_near` 死法的镜像（那条脚本替自己定死了「不满血就吃」）。门（**变异钉③**）`test_world_screen.test_a_wasteful_dose_stays_pressable_because_only_the_player_can_judge_it`：三条断言构成连接式（① 那颗按钮确实被判成浪费 ② 它不是 disabled ③ 满血那一档确实是 disabled），任一失败值至少踩到一条。**⚠ 只有这条直接读 `disabled` 的断言拦得住它**：`pressed.emit()` 不理会 `disabled`，故全部走信号的 e2e 用例在该变异下**逐条全绿**（实测 2100 条里只红这 1 条）——同 STATUS 记的「屏自己再 resolve 一次同一场只有源码扫描门挡得住」是同一族覆盖边界。
    - **气血那一行末尾挂伤药存量**（`vitals_cure` / `vitals_no_cure`，屏侧 `_cure_count()`）：**服用按钮住在下半段的行装区、恒在折叠线以下（D-21）**，玩家要滚动才看得到，而它回答的是「现在要不要喝」；真正致命的那个决定是「要不要出这趟门」，读的是折叠线以上的天数气血行 —— 此前那一行对「身上还有没有药」一个字都不说。**新游戏第 0 天满血那一屏就会说「无伤药」**，那是这条信息唯一还来得及起作用的时刻。**死局那一档刻意不挂**（`hp_dead_end` 里已写死「行囊无药」，再挂一次是同一句说两遍，且那一行是整屏最长的一行）。**`_has_cure()` 与 `_cure_count()` 并存不是冗余**：前者是死局分界（D-13 语义，只看 `heal`），后者是读数；分开之后「Main 忘了下推 `count`」会显示成刺眼的「伤药 0」并被测试逮住，而**不会**把一份还有药的存档静默判成死局。门 `test_world_screen.test_the_vitals_line_says_how_much_medicine_is_left`（含「数的是**瓶数**不是品类数」那一格——两种药各 3 瓶 = 6，专门造来把 `_cure_count()` 与 `_consumables.size()` 分开）+ `test_the_dead_end_line_does_not_say_no_medicine_twice`（带正反对照）。
    - **布局实测（改 UI 的收尾动作）**：内容最小高 **488px**（空行囊）/ **496px**（带一瓶药）· `%Back` 底边 y=**356** · `%Box` 直接子节点 **21** · 「可去之处」首颗按钮顶边 y=**68**（折叠线 y=332）—— **四个数与 X3 之前逐值相同**（两处新文案都塞进了既有的 Label / 既有的按钮，一个节点都没加）。最长气血行仍是死局那一行、宽 486px（可用 628px），因为死局档不挂伤药读数。
  - **败局首屏恢复面（DEMO-V1-RECOVERY-1，2026-08-14）**：普通败局返回 `hp < MIN_ACTION_HP` 且非 terminal 时，WorldScreen 对既有 `consumables` 行做 exact-key/type/range fail-close；只把 `heal > 0 && count > 0 && usable` 的真实服药按钮按 Main 原顺序临时放入 `%RecoveryPanel`，逐字复用 `_consume_text()` 并继续发原 `consume_requested(item_id)`。同一 item 不再在 `%EquipBox` 复制第二颗服药按钮；恢复后 Main 经原 reducer/persist/rebuild 路径让面板自动收起。`%RecoveryPrepare` 只把焦点送往既有行装/武学控件，零 gameplay signal、零 state/RNG/save 变化。药品与完整 Rally 永久折损价签必须同时落在 640×360 Scroll 视口；有药先聚焦药，无药才聚焦 Rally；Rally 触底仍同屏 disabled；terminal 不开放恢复面。普通可行动状态面板隐藏，`RecoveryPanel` 对既有路线/武学坐标与内容最小高零影响。门：`test_world_screen` 的 recovery 六态/顺序/去重/fail-close/几何/purity 组，及 `test_skeleton_main.test_spent_first_screen_medicine_uses_the_existing_main_consume_path`。
  - **勉强起身入口（X6，2026-07-29 —— 气血归零的最小可逆占位语义的玩家入口）**：`_on_rally_requested()` 照 `_on_build_requested` 逐行同构 —— `_state = SkeletonGameState.rally(_state)` → `_persist()` → `_goto_world()`。**不推进日、不掷 RNG**（**推进日恰恰是这层语义唯一不许碰的东西**，理由见 `SkeletonGameState` 那条的「天数 ✗」）。**两道闸都在 `rally` 里**（还站得起来 / 上限折到底 → fail-loud 返回原 state 深拷贝），故本函数照常存盘 + 回世界屏、面板原样重绘（按了必有反应）。**零新增 context 键** → `shot_runner` 一个字不改（D3 纪律：往世界屏加区 = 往 `world_context` 加键；这颗按钮的可见性/文案全从既有的 `state` 现算，同 D-2 的气血行与 D-18 的匪患披露）。门 `test_skeleton_main.test_main_wires_and_disconnects_the_rally_signal`（连了也断，否则是**幽灵起身**——而它会真的扣掉气血上限）· `test_pressing_stand_up_costs_the_cap_persists_and_the_screen_changes_its_tune`（含跨 Main 实例的落盘断言：不落盘 = 退出重进就把代价洗掉了）· `test_after_a_real_fight_knocks_the_player_out_there_is_still_a_priced_way_forward`（**X6 的目的地**，正对着 X2 那两条「能按的动作 0 个」的 seed；同时钉住「不是白送」——起身后上限严格更低）。
  - **装备变更的属性预览（Z4，2026-07-30 —— 让「装还是不装」第一次成为一个可判断的选择）**：`_equip_choices()` / `_equipped_rows()` 产出的每一条**多一个 `stat_preview` 键**（**不新增 `world_context` 顶层键** —— 它属于「这一个动作」而非「这一区」，且不加键 = `shot_runner` 零改动，D3 纪律）。形状 `{changes: [{stat, from, to}...], statuses: int}`，或 **`{}` = 算不出来**（屏据此退回原按钮文案，不编数）。
    - **病灶（Z1 §五第 3 条）**：世界屏此前只写「配上 老铁剑（主手）」，玩家看不见「攻 +8 / 速 −1」。Z1 量到那把剑值 **1.75pp**（整步落 0 血 12.75% → 11.00%，400 个 run seed 配对），并点名三个杠杆：物品数值 / 伤害公式的属性权重 / **屏不显示 stat_mods**。前两个要动平衡，第三个不用 —— 而**第三个是前两个的前提**：数值改大了而屏上仍不显示，玩家依旧在盲拍。
    - **纯信息、零经济**：不新增动作/信号/顶层 context 键，遭遇率·失血·掉落·天数一个字不改；`state` 只读，中途那次 `Reducer.apply` 产的是**用完即弃的假想副本**（绝不回写 `_state`、绝不存盘、绝不推进日、零 RNG）。
    - **算法 = 差值，且每一份权威都在别处**（X3 的 `_heal_waste` 立的「不许抄第二份真相源」逐字适用）：`_preview_of(state, item_defs, base, deltas)` 拿 `LtLootLedger.equip/unequip` 产的 delta 经 `Reducer.apply` 得一份假想 state，两侧各调一次 `_projected_character()`（= `LtBuildAssembler.augment`），**相减**。故 ① 属性怎么变的权威是 `augment`（含它的 `STAT_FLOOR`/`STAT_CAP` 与「累加后一次性夹取」的顺序）② 「配上/卸下动了 inventory 哪几位」的权威是 ledger ③ 属性键集与顺序的权威是 `LtItemDef.STAT_MOD_KEYS`。**skeleton 侧一次属性算术都不做。**
    - **`_projected_character()` 喂给 `augment` 的是 `{stats: player.stats 的副本, statuses: []}`** —— 补的是**载体形状**不是第二份算术（`GameState.player` 没有 `statuses`，直接喂必然 fail-loud 返 null，见 lab CLAUDE.md 点名的那个坑）。它与真战斗那份载体（遭遇模板玩家 `character`，`assemble` 覆盖完 stats 之后）的 `stats` 逐位相同，故**差值恒等**；这句话由差值门用**真装配路径**反着验。三条前置（player 形状 / `LtInventory.is_valid` / equipped 引用的 item 在目录里）自己先判，**不让展示路径去踩 `augment` 的 fail-loud**（每次重绘要跑几十次，push_error 会刷屏并打红无关 GUT）。
    - **为什么写成「变成什么」而不是「加多少」**：① 世界屏**任何一处都不显示玩家的攻/防/速/闪**，只报增量 = 报一个没有分母的数；② **换装是净差不是叠加** —— 主手挂着流风刀（攻 +14）时再配老铁剑（攻 +8），账面是**攻 −6**，写「+8」在这一刻是**假话**，而换装恰恰是最需要这个数的时刻。
    - ~~**词条通道只报条数不报名字**（`UI["stat_extra"]`）~~ → **V2 已补上名字，见下方独立条目**。（Z4 当时的理由是「名字要经 `BattleAssembler.load_libs()`，而那要给 `world_context` 加参数 = 动 `shot_runner`，D3 明文禁止」—— V2 判定那条禁令**只覆盖「截图工具自己另拼一份下推」**，注入一份目录不在其内，理由抄在 `world_context` 的注释里。）
    - **一颗按钮都不 disabled、也不重排**（X3 立的原则）：「属性更差」是**代价**不是**禁令**，判断留给玩家（`速 −1` 在某些局面是对的）。候选表顺序仍是 Main 按 item id 字典序给的确定性序，**不是推荐度**。
    - **中文全部在 `SkeletonBattleLog`**：新增 `STAT_TEXT`（四维译名，权威 = `LtItemDef.STAT_MOD_KEYS`，已进 `all_display_text()`）+ `UI` 的 `stat_change` / `stat_preview` / `stat_unchanged` / `stat_extra`。
    - **门（本棒新增 8 条，分母 2153 → 2161 全绿）**：`test_world_screen.test_the_equip_button_promises_exactly_what_the_fight_will_get`（**出口判据**：屏上那一串**逐字符**等于「真装上去之后 `menu_battle_setup → assemble → augment` 算出来的四维差」，两个场景 = 空槽新配上 + 同槽换一件，且两者必须说出**不同**的话；**测试里一个属性字面量都没有**）· `test_the_unequip_button_says_exactly_what_taking_it_off_costs`（对称条）· `test_a_strictly_worse_swap_stays_pressable_because_only_the_player_can_judge_it`（**X3 原则守卫**，三条断言连接式，含「同屏确有别的 disabled 按钮」这条对照）· `test_the_preview_never_hides_the_bad_half`（只报喜不报忧 → 红，红字说「代价那一半被吞了」）· `test_the_preview_admits_the_perk_channel_it_cannot_name`（带词条/不带词条双向）· `test_a_step_that_changes_nothing_says_so_instead_of_going_quiet`（幂等那一步要明说「属性不变」，**沉默会被读成「屏还没算」**）· `test_longest_equip_button_is_measured`（布局收尾：满目录最长行装按钮 **434px** < 628px 可用宽，单行 20px）· `test_battle_log.test_stat_text_covers_exactly_the_stat_keys_equipment_can_move`（`STAT_TEXT` ↔ `LtItemDef.STAT_MOD_KEYS` **双向** drift 门）。
    - **变异钉（一次性 worktree，分母 2161）**：① 展示侧把「之后」硬编码成「之前 + 8」（照抄老铁剑那张贴纸）→ **2157/2161，4 红**，红字「不等 = **屏在骗人**」（注意 `攻 24→32` 碰巧仍然正确，是 `速 14→22` 把它揪出来的 —— 差值形式的价值正在这里）；② 把「属性更差的」按钮 disabled 掉 → **2160/2161，1 红**，红字「**属性更差的装备按钮不得 disabled** —— 那是替玩家做决定（X3 立的原则）」；③ 藏掉负项 → **2157/2161，4 红**，红字「**代价那一半被吞了**」。
    - **布局零漂移**（与 HEAD `789a13c` 逐值相同）：新游戏内容最小高 **488px** · 一瓶药 **496px** · 满目录 **1098px** · `%Box` 直接子节点 **22** · 「可去之处」首按钮顶边 **y=68** · 折叠线 **y=332** · `%Back` 底边 **y=356** · 气血行两个上界 **546px / 504px**。**加的是按钮上的字，不是节点** —— 按钮仍是单行，故纵向一 px 没长。**⚠ 那个 434px 是不完整的读数，V2 已订正**：它只量了「满目录且**什么都没穿**」那一屏，而那一屏一颗「卸下」都没有、也不会出现换装那种最长形态；Z4 格式下的真上界是 **506px**（`配上 北冥玉佩（佩饰） · 攻 33→30 · 防 6→12 · 速 14→11 · 闪 3→8 · 另附词条 1`）。**门本身也有这个盲区**，V2 已把它改成穷举 23 种单穿局面。
  - **装备词条说得出名字 + 行装区按槽分组（V2，2026-07-30 —— 把字花在值钱的那条通道上，并把重复的那 4 个字收掉）**
    - **病灶（W2 实测）**：装备价值有两条下沉通道（loot_lab 通道纪律 P4）。W2 拿 400 seed × 两个互不重叠窗口，对 13 件带词条物品逐件与自己的「`stat_mods` 逐位相同、词条清空」孪生件配对对拍（`enc.qinghe.bamboo_ambush`，起手 build 满血）：**词条通道的中位值是 −13.25pp 力竭率**（12/13 件 ≥5pp，最大 −27.25pp，最小恰好 0.00pp = `status.thunder_ward` 在这一格 400/400 场终局 hp 逐位相同）；**同一台探针下 `attack +8` 只值 −0.75pp、`+16` 只值 −3.25pp**。也就是说 Z4 那一行的字**几乎全花在小一个量级的那条通道上**，而大的那条只有一个数字「1」——而「1」说不出「破釜」与「避雷罡气」的区别。
    - **`stat_preview` 的形状从 `{changes, statuses: int}` 变成 `{changes, perks_gained: [{id, display_name}], perks_lost: [同]}`**（`statuses` 键与 `UI["stat_extra"]` 一并删除）。**仍不新增 `world_context` 顶层键**，故 `test_shot_runner` 那道键集同源门不受影响。
    - **两个方向都报**：Z4 的 `statuses` 是 `after − before` 再 `maxi(…, 0)` → **卸下一件带词条的装备时它恒为 0，屏一个字都不说**。「卸下 玄铁令（随身） · 攻 32→24 · 速 11→14」看着只是属性回落，实际同时丢掉 `status.poyao`（W2 实测那条值 −9.75pp / −13.75pp）—— 那就是 Z4 自己立的变异钉 ③「只报喜不报忧」，只不过发生在词条这条通道上，而 Z4 那条整串对拍**扫不到**它（fixture 刻意不带词条）。
    - **比的是 `status_id` 的集合，不是条数、也不是层数**：① 不比条数 —— 同槽换一件、两件都带词条时条数恒为 0，而玩家实际换了一条词条；② **不比层数** —— `augment._merge_status` 对同 id 是 stacks 相加，故**两个不同槽授予同一条词条**时（`poyao_zhandao` 主手 + `xuantie_ling` 随身，都给 `status.poyao`）id 集合不变、层数 1→2。**屏对这一格刻意沉默**，因为「多一层有没有用」取决于 `StatusDef.max_stacks` 与 battle_sim 的运行时夹取 = **战斗规则**，在场景树侧判它就是现场模拟（ADR-0005 #9）。这条判断有自己的门（见下），免得下一棒把它当 bug「顺手修」成一句假话。
    - **词条名的权威在 combat，skeleton 侧零副本**：`SkeletonGameState.load_status_names() -> {status_id: display_name}` 读 combat 的 `data/statuses/*.json` + `StatusDef.from_json_string`（照 `load_item_defs`/`load_crime_defs` 读对方 `data/` 的既有惯例，CONTRACT §输入 ② 已把它登记为「只取 `display_name`，不参与任何结算」）。**刻意只返名字不返 def**：`StatusDef` 上还挂着 `max_stacks`/`dot`/`low_hp_attack_ramp`，展示链握着整个 def 就会有人想在世界屏上算「这条词条值多少」—— 手上只有一张名字表，那条路物理上走不通。查不到 → **退回裸 `status.*` id**（同 `_item_name` 的兜底哲学：漏内容要一眼可见，而不是一句沉默的谎）。
    - **`world_context` 多收第四个参数 `status_names`**（默认 `{}`）。**默认值是这里最危险的一处**：漏传不编译红、屏退回裸 ID → 运行时印「词条 背水」而截图印「词条 status.beishui」= D3 病灶的复发（留档与游戏分叉，粒度从「整区空掉」缩到「一串裸 ID」）。故 `test_world_screen` 有一条门拿 `shot_runner` 真装出来的那一屏对拍运行时那一屏。**为什么不去掉默认值让漏传编译不过**（那本来更强）：`test_shot_runner.gd` 有一处三参调用，而那个文件不在 V2 的 owns 里。
    - **行装区「配上」候选按槽分组，每组一行 Label 组标题（`UI["equip_group"]`），且「配上」按钮不再重复槽名**（`equip_action` 从 `配上 %s（%s）` 变成 `配上 %s`；**「卸下」保留槽名** —— 它一个槽只有一行、从不分组，那是它唯一的位置信息）。
      - **它凭什么不违反「屏不许替玩家排序/推荐」**（X3 立的原则）：① 槽是**结构事实**，且**已经印在每一颗按钮上了** —— 分组只是让那个已写着的事实决定相邻关系，不引入新信息、更不引入「哪件更好」；② **组内仍是纯 item id 字典序**（有自己的门，防将来借「分组」之名塞进「攻 + 2×防 降序」那种排法）；③ 组的集合与先后都来自 `LtInventory.EQUIP_SLOTS`（权威在 loot_lab，展示侧无从另定一个「推荐先看哪个槽」的次序）。**而「不排序」本来也不是现状**：改之前那一层就是排过的（item id 字典序），只不过依据是一个对玩家零意义的字母顺序。
      - **它买到了什么（实测）**：满目录 23 颗「配上」分成 5 组 = 7 / 4 / 5 / 4 / 3 颗 → **一次「这个槽该穿哪件」的决定要扫 7 行，而不是 23 行**；同时槽名从每行说一次变成每组说一次，**整屏少 23×4 = 92 个汉字、多 5 行短标题**。这是 Z4 §六.3 点名的那个问题（「25 个按钮、每个后面挂 3~4 个数，『不替他决定』正在滑向『不帮他』」）唯一能在不越 X3 那条线的前提下做的事：**减，不是加**。
    - **横向那道墙（本条目最硬的一条约束）**：V2 穷举「身上单穿某一件」的 23 种局面实测，**Z4 那个格式下最长的一颗行装按钮是 704px，而可用宽只有 628px** —— 即**同槽换一件带词条的装备时，那颗按钮上的真话装不进一行**（4 个属性区间 + 得一条词条 + 失一条词条）。而 Godot 的 `Button` **既不吃 `\n`**（实测 min size 逐位不变）**、开了 `autowrap_mode` 也不把第二行算进最小高度**（实测 min = `(8, 20)` → 第二行会被容器裁掉，比溢出更坏），故「换行」这条路不通。三处**减**合起来把上界压到 **590px**：① 「配上」去掉重复的槽名（−48px）② 得失成对时合成一截 `UI["stat_perk_swapped"]`「词条 A→B」（−66px，且与属性那几截同一个语法）③ 组标题把槽名收成每组一次。
    - **中文全部在 `SkeletonBattleLog`**：`UI` 新增 `stat_perk_gained` / `stat_perk_lost` / `stat_perk_swapped` / `equip_group`，改 `equip_action`，删 `stat_extra`。**词条名不在其中** —— 且有一道**反向** drift 门钉住「skeleton 侧任何 const 表都不许出现 `status.*` 键或某条 status 的 `display_name`」（抄一份的代价是内容改名之后屏上还印旧名字；词条名的字形覆盖由 combat 侧 `data/statuses/*.json` 负责，同 tile 名 / 物品名的既定分工）。
    - **门（本棒新增 8 条，分母 2173 → 2181 全绿；`test_world_screen` 34 → 40 条，`test_battle_log` +1，`test_game_state` +1）**：`test_world_screen.test_the_equip_button_names_exactly_the_perks_the_fight_will_grant`（**出口判据**：**逐件**扫全部 13 件带词条装备，按钮文案**整串逐字符**等于「真装上去之后 `menu_battle_setup → assemble → augment` 授予的那几条 status」；测试里一个 `status.*` 字面量、一个中文词条名都没有）· `test_taking_a_perk_item_off_says_which_perk_you_lose`（卸下那一半，含「这一步真的丢词条」的前提断言）· `test_a_second_source_of_the_same_perk_is_not_advertised_as_a_new_one`（**「照抄 `item.grant_status_ids`」的坟墓**，与 Z4 那条「换装是净差、写 +8 是假话」是同一个洞换了通道）· `test_a_swap_that_costs_you_a_perk_stays_pressable`（**X3 原则的词条版**，三条断言连接式含 disabled 对照组）· `test_the_screenshot_tool_shows_the_same_perk_names_the_game_does`（**D3 防分叉**，含「两边都退回裸 ID 也能全绿」的反向哨兵）· `test_candidates_for_the_same_slot_sit_under_one_slot_heading`（分组：每槽恰一行组标题 + 组序照 `EQUIP_SLOTS` + 最大组 < 全表）· `test_within_a_slot_the_order_carries_no_ranking`（**分组的配套刹车**）· `test_game_state.test_status_name_table_matches_what_combat_itself_loads`（拿 `BattleAssembler.load_libs()["statuses"]` 这条**独立路径**逐条对拍 `load_status_names`：目录搬走 / 字段改名 / 换成硬编码表都会红）· `test_battle_log.test_no_second_copy_of_the_perk_names_lives_in_skeleton`（**反射扫全部 const 表**的反向门）。另把 `test_longest_equip_button_is_measured` 从「量一屏」改成「量两屏」（第二屏穷举 23 种单穿局面）。
    - **变异钉（一次性 worktree `scratchpad/v2_mutwt` = HEAD `8709179` + 只有本棒 9 个文件，先确认基线复现 2173/2173，分母 2181 全套）**：见 `reports/v2_*.md` §变异钉那张表（8 条，逐条附读数与红字原文）。
    - **布局读数（变了三个，逐条说明）**：新游戏内容最小高 **488px（未变）** · 一瓶药 **496px（未变）** · `%Box` 直接子节点 **22（未变）** · 「可去之处」首按钮顶边 **y=68（未变）** · 折叠线 **y=332（未变）** · `%Back` 底边 **y=356（未变）** · 气血行两个上界 **546px / 504px（未碰）** · 最长邻接按钮 **194px（未碰）**。**变了的三个**：① 满目录内容最小高 **1098px → 1168px**（+70px = 5 行组标题；**整段在折叠线以下**，故 D-21 那条「可去之处够得到」的性质逐值不变）② 满目录最长行装按钮 **434px → 452px**（同一屏、同一量法；Z4 那个数是这一屏的读数）③ **新增的真上界读数**：穷举单穿 23 种局面 **590px**（Z4 格式在同一穷举下是 **704px**，已超宽 76px —— 也就是说这一格**本来就是坏的，只是没人量过**）。

  - **屏承认它给不出速度那一步的价钱（S1，2026-07-31 —— 一行区级注脚，零新键、零新规则）**
    - **病灶**：`攻 24→32` 与 `速 14→13` 走同一个模板（`stat_change`），于是后者读起来像「一小格代价」。**它不是**。T-1（`567bec3`）实测：`speed` 在整个 `battle_sim.gd` **只有 `_act_order` 一个消费者**，而那个消费者只做比较 —— 「玩家 +1 / 敌方 −1 / cripple −2→−1」三种毫不相干的改法产出**同一个 400 场终局 hp 指纹**，`cripple` 改 −3 的指纹**逐位等于**基线 −2。W-2 §3.1 在读数侧给了同一件事的两端（`enc.qinghe.bamboo_ambush` / 起手 build / 满血 / 400 seed 两窗口）：`speed −1` 与 `+1` 各 **400/400 场逐位无影响**，`speed −2` 一次性 **+21.70 失血 / +15.50pp 力竭**。**这两个读数是同一颗按钮上相邻的两种可能。**
    - **屏为什么说不出「会不会失去先手」（S1 核过 V-2 §二 那条判断，方向对、理由不对）**：那个判断要三样东西 —— ① 玩家装上之后的有效速度（`LtBuildAssembler.augment`，已白名单，**够得着**）；② 出门可能撞上谁的速度（`WorldTileState.encounter_tables` → `WorldEncounterTrigger` → `SkeletonWorldEncounter.load_template` → `EncounterSetup`，**全在既有白名单里，也够得着** —— V-2 当年写的「敌人是谁要出行掷骰才知道」在**枚举**这一层不成立：那一格能掷出哪几场是静态数据）；③ **把 ①② 变成「谁先出手」的那条规则** —— **没有任何公共入口**。`BattleSim.ACT_ORDER_TIE_RULE` 只是一个具名常量，`_act_order` 私有，`act_order_side_rank(state, uid)` 要一份 skeleton 造不出来的**运行时 battle state**（`BattleAssembler` 只放行 `load_libs`/`load_arena`），而「开局在场的是哪几个（`wave == 0`）」「status 的 `stat_mods` 怎么叠进有效速度（`_eff_stat`）」又各是一条结算规则。自己在屏里写一遍 = **一次抄四条 combat 规则**，正是 X3 `_heal_waste` / Z4 `augment` / V2 `status_names` 三棒轮流杀掉的形状。**缺的那个公共入口写进 `reports/s1_*.md`，不在 skeleton 侧补。**
    - **形状**：`%EquipBox` 顶部一行 Label（`UI["equip_speed_note"]`），**只在这一屏真的有某一步会改速度时出现**（判据 `SkeletonWorldScreen._any_step_changes_speed()`，只读 Main 已下推的 `stat_preview.changes`，**不新开 `world_context` 键** → `shot_runner` 一个字不改，同 D-2 气血行 / D-18 匪患披露的既定路数）。**为什么是区级一行而不是每颗按钮挂一截**：见下条行宽读数 —— 余量只有 **26px = 2 个汉字**。
    - **句式刻意是「可能……也可能……」而不是一条规则**（X5d 的教训：同一段里**声明了自己是下界**的那句活下来了，没声明边界的那句死了）：本句不声称 speed 只影响出手序，只声称**它可能改掉谁先动手** —— 将来 combat 给 speed 加第二个消费者，这句话会变得**不完整，但不会变成假话**。
    - **🔴 行宽真上界订正：590px → 602px，余量 38px → 26px。** V-2 报的 590px 是「穷举**身上单穿某一件**的 23 种局面」量到的，而第七轮评审指出那个量法的作用域只到「单穿」。S1 穷举**五槽 × (候选 ∪ 空) 的全部 4800 种在身组合**：真上界 **602px**（`配上 北冥玉佩 · 攻 33→30 · 防 10→16 · 速 14→11 · 闪 5→10 · 词条 慧眼（识破罩门）→北冥心法`）。差的 12px 全是**数字位数**：多槽在身时 `from` 那一半从一位数变成两位数，**每多一位数字 6px**（实测字宽：汉字 12px · 数字 6px · ` · ` 24px）。**这不是「V2 量错了」，是那个量法的作用域比它宣称的窄一档**（同 T-1 §2.4 订正 V-1 那个「120 场窗口的读数被当成效应量」的形状）。门已改成全组合穷举，并**断言全组合上界严格大于单穿上界** —— 退回单穿法即红。
    - **布局读数**：新游戏内容最小高 **488px（未变**，空行囊没有速度数 → 注脚不出现）· 一瓶药 **496px（未变**，同理）· `%Box` 直接子节点 **22（未变**，注脚是 `%EquipBox` 的子节点）· 「可去之处」首按钮顶边 **y=68（未变）** · 折叠线 **y=332（未变）** · `%Back` 底边 **y=356（未变）** · 气血行 **546px / 504px（未碰）** · 最长邻接按钮 **194px（未碰）** · 满目录最长行装按钮 **452px（未变）**。**变了两个**：① 满目录内容最小高 **1168px → 1182px**（+14px = 那一行注脚，整段在折叠线以下，D-21 那条性质逐值不变）② 行宽真上界 **590px → 602px**（见上，是订正不是增长 —— 本棒一个字都没往按钮上加）。
    - **门（本棒新增 3 条，干净分母 2193 → 2196 全绿）**：`test_world_screen.test_the_screen_says_it_cannot_price_the_speed_step_exactly_when_that_step_is_on_screen`（**出口判据，差值形式**：穷举 25 屏，「屏上有没有那句话」必须逐屏等于「走真实结算路径算出来的『这一区是否至少有一步会改战斗速度』」，实测 14 屏有 / 11 屏没有；测试里一个物品 id、一个速度数字面量都没有）· `test_the_speed_note_stands_in_front_of_the_numbers_it_qualifies`（它得站在它要注解的那几个数之前）· `test_the_premise_behind_the_speed_note_still_holds_in_combat`（**「等条件变了就回来重判」门**：钉 `BattleSim.ACT_ORDER_TIE_RULE` 的值 + `_act_order` 仍是私有 —— 哪天 combat 开出公共入口，这一条就红，提醒把「可能」换成真话，同 Z4 那条 `test_the_preview_admits_the_perk_channel_it_cannot_name` 在 V2 拿到词条名之后被删掉的先例）。另把 `test_longest_equip_button_is_measured` 从「单穿 23 件」升级成「全 4800 种在身组合」。
    - **🔴 顺带订正一处「看着在筛、其实没筛」的门**：`test_candidates_for_the_same_slot_sit_under_one_slot_heading` 原本用 `UI["equip_group"].split("%")[0]` 当组标题前缀，而模板是 `"%s："` → **split 出来的第一段是空串，`ends_with("")` 对任何 Label 都为真**。V2 那会儿 `%EquipBox` 里恰好只有组标题一种 Label，所以它一直是绿的。已改成按 `EQUIP_SLOT_TEXT` 生成的整串精确比对。
    - **变异钉（一次性 worktree = HEAD `1b7808c` + 只有本棒 3 个文件，先确认基线复现 **2193/2193 · 61 scripts**，分母 **2196 / 22263 asserts** 全套）**：7 条全红，逐条读数与红字原文见 `reports/s1_*.md`。其中 M5「在每颗『配上』按钮后面加一句『（会失去先手）』」红 **5** 条 —— **既有的整串对拍出口判据本来就挡着「per-button 过度声称」这条路**，本棒没有为它另立门。
    - **代价（诚实记账）**：`test_longest_equip_button_is_measured` 因为要穷举 4800 种在身组合，单条耗时约 **28s**（全量从 111s 涨到 146s，+32%）。它是 M6/M7 两个变异唯一的看门人，故留着；若将来成为负担，正确的做法是把它降级成一次性探针 + 把 602 这个数钉成常量，**不是**退回单穿法。

  - **追捕 flee 模式装配（CL5b，2026-07-25）**：`PURSUIT_PLAYER_LOADOUT = "npc.qinghe.chen_yu.breakout_focus"`（content ID 串，非跨 lab 类 import，同 `SkeletonGameState.PLAYER_LOADOUT` 惯例）。`_enter_world_battle(enc_id)` 遇追捕遭遇（`ClLawSim.TIER_PURSUIT_ENC.values().has(enc_id)`）时，玩家**保留当下 `stats`** 但改用此 breakout 脱离 loadout 装配（`_pursuit_player(player)` 助手产 `{stats, loadout_id: PURSUIT_PLAYER_LOADOUT}` → `build_setup` 的 player 参数），非常态 kill loadout（`PLAYER_LOADOUT`）——追捕遭遇是 `topology.arena.encircle` + `objective=escape`，玩家应**走脱离**而非硬拼（修复根因「运行时 kill stance 不产 flee 决策 → 不产 result=escape → 玩家必被擒」）。**上前 resolve（追捕回写）与 `goto` BATTLE 共用同一份 flee 装配的 `setup` + 同 seed**，故 Main 算的 result 与屏渲染的战斗一致（回写不错配）。非追捕世界战斗不受影响（沿用 `PLAYER_LOADOUT` kill loadout）。变异钉：`test_skeleton_main.test_pursuit_assembles_breakout_flee_loadout`。
  - **共用下推构造（D3，2026-07-26 —— 运行时与截图工具的唯一权威；D-10 扩到五个并把 resolve 收进来）**：以下五个是 **`static`、纯数据、不碰场景树**的公共面，`SkeletonMain` 与 `shot_runner.gd` **都只准经它们**下推/装配。
    - **病灶（为什么要有这一段）**：`shot_runner` 此前自己拼 context（world 分支只给 `{state}`）、自己装配世界遭遇。于是 S1/S2/S3 每往世界屏加一区，截图就少一类数据——2026-07-25 实测截出来的世界屏「作恶 / 行装 / 武学 / 强敌」四区**全是空的**（三张图因此删除不入库）；同一个病的另一面在装配侧，`--world-encounter` 用 new_game 默认 kill loadout 打追捕，复现的是 `5d2a84d` **修「追捕必被擒」之前**的行为（那支 pursuit gif 也已删除）。**留档不反映真实游戏 = 素材是误导性的**，这比截图难看严重得多。
    - **`world_context(state, crime_defs, item_defs, status_names := {}, loot := [], scavenged_now := false, status_resists := {}, loot_tables := {}, combat_libs := {}) -> Dictionary`**（**R2 起第七个参数** = `{status_id: {element: signed_bp}}`，词条抗性表，`SkeletonGameState.load_status_resists()` 的返回；理由与 `status_names` 逐字相同——共用函数不许自己 load，目录由调用方注入，`shot_runner` 也多 load 一份传进来。**它是新顶层键 `exposure` 的唯一输入**，见下方 R2 条目）（**V2 起第四个参数** = `{status_id: display_name}`，词条名表，`SkeletonGameState.load_status_names()` 的返回；理由与「那个默认值为什么危险、由哪道门守着」见上方 V2 条目）：世界屏 context 的**唯一构造点**（`_goto_world()` 退化成对它的一行委托）。产 `{state, crimes, loot, scavenged_now, equippables, equipped_rows, builds, boss, learnables, learned_count}`（**Z4 起 `equippables`/`equipped_rows` 的每一条多一个 `stat_preview`**，见上方「装备变更的属性预览」条目 —— **顶层键集未变**，故 `test_shot_runner` 那道键集同源门不受影响）（**G1 追加后两键**：`learnables` = `_learn_choices()`，行囊里**还没参悟过**的秘籍 `[{id, display_name}]`（按 item id 字典序；已参悟的剔掉——再学一次是 ledger 的幂等退化 = 假按钮）；`learned_count` = `learned_skills(state).size()`；**D-4b 追加 `consumables`** = `_consume_choices()`，行囊里**能服用的**恢复品 **`[{id, display_name, heal, usable, count, waste}]`（后两键 X3 追加）**（按 item id 字典序；跳墓碑键、跳非 consumable、**跳 `consume_effects` 为空的**——`consume` 对它返回 `[]` 不产 delta，列出来就是假按钮。`heal` = `consume_effects.hp`；`usable` = 此刻还没满血，false → 屏把按钮 disabled 但**仍摆出来**，同未解锁 build 的处理；**`count`** = 行囊里这件东西还有几件（`owned` 计数，`_holds` 已保证 ≥1）；**`waste`** = 这一口喝下去会白白浪费多少气血，见 `_heal_waste`）。**Y1/R10-08 追加两份只读注入**：`loot_tables` 只用于 `manual_trail`，`combat_libs` 只交给 `CbtBuildPreview.project`；`builds` 每行固定带 `preview`（有效投影 Dictionary，失败为 `null`），屏只消费该 DTO。
    - **R10-11 追加顶层瞬态键 `dead_end`**：值只来自 `SkeletonMain._journey_dead_end(state, item_defs)`；同一纯函数也给菜单 variant 投影，屏与菜单都不得各自重算。它不进 state/save/schema，`shot_runner` 经同一个 `world_context` 自动同源。故上面历史键集中的准确当前写法是 `{state, dead_end, ...}`。
    - **R2「身上」一行 —— 行装带来的元素抗性/罩门（2026-07-31）**：这是本 lab 第一次把 `StatusDef.resists` 这个乘区在**玩家防御侧**摆到界面上（在此之前它有内容、有名字、**没有一个数字出现在任何一屏上**；「金刚不坏（**罩门畏雷**）」这句话写在词条名里两个月）。公共面四处：
      - **`SkeletonGameState.load_status_resists() -> {status_id: {element: signed_bp}}`**：逐行同构于 `load_status_names`（同目录常量 `STATUSES_DIR` / 文件名字典序 / 单文件失败跳过 / 重复 id 不 last-write-wins），只是取 `resists` 而非 `display_name`；`resists` 为空的 status **不入表**。**仍只返投影不返 def**（`max_stacks`/`dot`/`low_hp_attack_ramp` 在展示链上仍够不着——见 §输入 ② 的 R2 订正）。看门的是世界屏那条差值门（它的期望值走 `BattleAssembler.load_libs()["statuses"]` 这条**独立路径**），不是 `test_game_state` 那道只对拍 display_name 的 drift 门。
      - **`SkeletonGameState.resist_percent(bp) -> int`**：万分比 → **带符号**百分数，**绝对值非零一律向上取整**（同 `bandit_percent` 的理由，只是这里要对两个方向都成立：截断会把 ±1..99bp 印成 `0%` = 把「很小」说成「没有」）。**它是一次单位换算，不是那条规则**——万分比 → 伤害乘区归 `DamagePipeline`，在禁入名单上。
      - **`world_context` 新顶层键 `exposure`** = `_exposure_rows()` 产的 `[{element, bp, percent, perk_id, perk_name, ward}]`：玩家**此刻穿在身上**（不是行囊里有）的词条对各属性的非零抗性，按「装备遍历序（`EQUIP_SLOTS`）× 属性键字典序」排好 = 确定性可整串断言。词条来源 = `_projected_character`（**与真进战斗那条 `assemble → augment` 是同一个投影**）；`ward` = `bp > 0`，只是符号不是评价。**顶层键集 10 → 11**，`shot_runner` 同步多传一份目录（`test_shot_runner` 那道键集同源门两侧一起变，仍绿）。
    - **P2 回顾式战绩（2026-07-31 —— 判据 ③ 的另一条路：不预测，只回顾）**
      - **由来**：R2 把「出发前说得出这一格的性质」做到一半就卡死了 —— `loadout_id → skill.element` 那一跳要 `LoadoutDef`，它不在 `check_lab_boundary` 白名单上，放开要改 `tools/`，而第八轮判据 ④ 明令禁止。**本条走的是另一条路：把「难度」从预测改成回顾。**屏不问「那边会打什么」，只答「**你放倒过那边的人几次**」—— 而那个数早就躺在 `GameState.record.defeated` 里，是 `BattleSim.resolve` 真跑完之后由 `_outcome_deltas` ③ 从 `outcome.casualties.enemy` 落进存档的。**测量而非建模**：没有任何一步推断、一个 stat 都不读，故它既不可能算错，也不需要任何新的跨 lab 入口。
      - **`world_context` 新顶层键 `tally`** = `_tile_tally(state)` 产的 `{tile_id: 放倒过的人次}`。**只收「真有敌方名册」的 tile**（`encounter_tables` 空 / 触发器未装配 → **键不存在，而不是值为 0**）：「这条路上没人拦你」（清河镇）与「有人拦你、但你一个没放倒过」是两件事，用同一个 0 表达就把前者说成了后者 —— 屏据「键在不在」决定那一格印不印，故这条区分是 load-bearing 的。**同一格内跨遭遇去重**（`enemy_roster` 只去重单份模板内的）：废弃镖局的 `escort_loot_split` 与 `escort_chain_grab` 共用 `npc.qinghe.escort_looter_b`，不去重就把同一个人的战绩在同一颗按钮上算两遍 —— 这不是防御性写法，是今天的内容里真会发生的事。**顶层键集 11 → 12**，而 **`shot_runner` 一个字节都不用改**：本键不需要第五份注入目录（数据源是存档里的 `record.defeated` + `SkeletonWorldEncounter` 自己按 ID 定位的内容文件），D3 那条纪律（「往世界屏加区 = 往 `world_context` 加键」）在这里恰好只需要加键那一半。
      - **它够不着的那一半（报告而不是编）**：**「你在这一格输过几次」说不出来** —— `record` 的败绩只有 `losses`/`loss_streak` 两个**整局**计数，不按对手也不按格子记账。要它就要新增一条 WorldDelta 通道（`record.faced[cid]` 之类），而那越过了本棒「纯信息、零经济、不新增 WorldDelta」的硬线。**故屏上一个字都不提败绩。**另：`defeated` 的键是**人**不是**格**（`npc.qinghe.bailian_thug_b` 同时在竹林道埋伏与黑风寨巡逻队的名册里），故这个数精确的说法是「这一格会撞见的人里你放倒过的总人次」，不是「你在这一格放倒过几人次」——按钮上那句话因此说的是**人**（「放倒 N 人次」）而不是地方。**常驻强敌（`BOSS_ENC`）刻意不计入**：它不在任何 `tile.encounter_tables` 里（走的是「站在破庙按按钮」的确定性入口），而这一格是挂在**匪患披露**旁边的 —— 那一格说的正是「路上会不会撞上」，把一个撞不上的人算进去，两格就不再说同一件事。
      - **`%Box` 新增节点 `ExposureLabel`（22 → 23），排在 `HereLabel` 与 `NeighborsTitle` 之间**，`.tscn` 里 `visible = false`。**位置是这一条的核心决定，不是排版**：它是 **D-21 那条错位的正面处理**——「出门前该穿什么」这个决定读的是折叠线**以上**那几行，而行装区恒在**以下**；解法不是把行装（0~25 个按钮）搬上来（D-21 明令禁止），而是把**那身行装的一个后果**搬上来。读起来是一串「你在哪」→「你身上带着什么」→「可去之处」。闭环走既有路径：按下行装区任一颗按钮 → Main 重建世界屏 → 新的一屏从顶端开始 → 这一行当场改口。**不放进 `%NeighborsBox`**：那个容器至今只有 Button，`test_skeleton_main` 有五处 `get_child(0) as Button` 靠着这一点。文案 `UI["exposure"]` + `UI["exposure_ward"]`/`UI["exposure_flaw"]`（**正负各一句、词不同**：`抗` / `畏`——「抗雷 −100%」极易被读成「没有抗性」=×1，而真相是它增伤；换掉那一个字，方向就不依赖读者怎么解释负号），属性中文名走新的 `SkeletonBattleLog.ELEMENT_TEXT`（权威 = combat 的 `element_registry.json` 闭集，drift 门在 `test_battle_log`）。
      - **布局实测（本棒重量）**：**隐藏时零成本** —— 新游戏内容最小高仍 **488px**、「可去之处」首颗按钮顶边仍 **y=68**、`%Back` 底边仍 **y=356**（与 X6/Y4 逐值相同）；显示时那一行**最长 222px**（可用 628px，穷举「能同时穿在身上的带抗性词条」的全部组合，今天 3 种），单行 12px，把首颗邻接按钮从 y=68 推到 **y=84**，仍远在折叠线 y=332 以上。**行装按钮那一行一个字没加**（真上界仍 602px / 余量 26px，S1 量的那个数未变）。
      - **门**：`test_world_screen.test_the_body_line_prints_exactly_the_resist_your_gear_really_carries`（**出口判据·差值形式**，47 屏穷举，期望值走 `_perks_in_the_fight` + `BattleAssembler.load_libs()["statuses"]` 两条独立路径，**百分比也独立复算不调产品那个函数**——否则「丢掉符号」这个变异全绿）· `test_a_ward_and_a_hole_do_not_read_as_the_same_sentence`（两个方向都要有样本且不是同一句）· `test_the_body_line_stands_between_where_you_are_and_where_you_can_go`（位次 + 行宽 + 没把「可去之处」挤下折叠线）· `test_a_hidden_body_line_costs_the_layout_nothing` · `test_the_armor_with_a_hole_in_it_stays_pressable`（**X3**：屏摆出代价，一颗按钮都不许禁）· `test_the_other_half_of_the_element_story_is_still_out_of_reach`（**等条件变了就回来重判**）· `test_longest_body_line_is_measured` · `test_battle_log.test_element_text_covers_every_element_that_can_reach_the_screen`。
    - **Q-3「此地」一行 —— 让相邻的两格互相解释（2026-07-31）**
      - **由来**（阶段报告 §三「没有剧情」那一条里**做得动**的那一半）：这一屏逐格能读到的东西**全是这一格自己的属性**（地名/可见度/匪患/战绩/有没有东西可搜），**没有一句话把两格连起来**。后果最刺眼的是 P-1 加的那两格：`loot_tables` 为空 → 屏上只写「此地无可搜之物」、搜刮按钮灰着，**它们在屏上是纯粹的谜**。而 Q-1 早就给过答案（`BATTLE_SPOILS` 第 ③ 条纪律：「他刚从哪儿弄来的东西」），那个答案**至今只活在一段注释里，一个字都没上过屏**。
      - **`%Box` 新增节点 `HereEchoLabel`（23 → 24），紧跟 `HereLabel`**，`.tscn` 里 `visible = false`。三句话，每一句担一个已经存在的机制事实：`UI["echo_spoils_from"]`（乱葬岗/石佛崖：「打赢这里的人，掉的是废弃镖局/破庙搜出来的那一批」= 我为什么来这儿）· `UI["echo_spoils_to"]`（废弃镖局/破庙：「这里搜出来的，乱葬岗/石佛崖打赢也掉」= 今日已搜过之后还能干什么）· `UI["echo_manual_source"]`（破庙/石佛崖：「3 套武学要参悟的秘籍，就出在此地」= **那本秘籍到底在哪** —— 武学区那颗灰按钮写着「（需参悟 雷音拳谱）」，而此前全游戏没有任何一处说过它从哪来，charter 那句「为了打一个 boss 去刷一个地点」的支点就断在这一节）。**四格有话说、三格无话可说**（清河镇/竹林道/黑风寨山脚的掉表只有一个水龙头，它们在机制上确实与别的格子无关 —— 硬给它们编一句就是写氛围）。
      - **屏侧是推导，不是台词**：`_echo_parts(grid, cur)` 在运行时从 `SkeletonGameState.BATTLE_SPOILS` × `WorldGrid` 里每一格的 `loot_tables` 推出每一句（**跳过 `other.id == cur.id`**：破庙自己也满足「打赢掉的表 = 自己搜刮的表」，不跳就会印出一句零信息的真话）。**改任何一侧的内容，屏上这句话当场跟着变** —— 登记表会腐烂，推导不会。**零新 context 键、零新信号、零新动作、零 WorldDelta**（用的全是 `_state` 里已有的东西，`shot_runner` 一个字节不改，同 D-2/D-18 的既定路）。
      - **唯一写死的内容端点是 `SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE = "loot.qinghe.temple_relic"`**（不是新 ID，loot_lab 既有内容）。**它推不出来**：「哪张掉表里有秘籍」要读 `loot_lab/data/{loot,items}/*.json`，而屏不加载任何数据，接进来要给 `world_context` 加键 + 一份注入目录 —— `main.gd` 不在 Q-3 owns。**故它的强度靠一道读真 JSON 的门顶着**（见下），而不是靠那行常量本身。
      - **不挂可见度闸**（与邻接按钮的匪患/战绩两格不同）：那两格说的是**别处**的内容（「那一格有人」是玩家还没探明的事），本行说的是**脚下这一格** —— 玩家站在这儿，`_arrival_visibility_deltas` 已把它提到 `known`；何况 `%LootLabel` 早就无条件直说「此地可搜 / 此地无可搜之物」。**当前格的内容对站在上面的人不是秘密**，这是既有口径。
      - **为什么是新节点而不是接在既有那一行后面**（本仓「优先塞进既有区块」的既定路，这次**量下来接不动**）：本行最长那一格实测 **480px**，而 `%LootLabel` 自己已占约 170px —— 接上去撑破 628px 可用宽，横向滚动是关掉的（撑破 = 被裁掉，比换行更坏）。
      - **布局实测**：**隐藏时零成本** —— 新游戏（站在清河镇，三个无话可说的格之一）内容最小高仍 **488px** · 一瓶药 **496px** · 「可去之处」首按钮顶边仍 **y=68** · `%Back` 底边仍 **y=356** · 气血行 **546px/504px（未碰）** · 最长邻接按钮 **320px（未碰）** · 行装按钮真上界 **602px（未碰）**。**有话说的那一格 +16px**（乱葬岗 488 → 504），最长「此地」行 **480px**（可用 628px，余 148px），单行 12px。满目录 **1182px（未变**，本行是定高节点，且那一屏站的是清河镇）。
      - **门（六道）**：`test_world_screen.test_q3_each_tile_says_exactly_what_its_own_content_says`（**出口判据·差值形式**，**七格一格不落**逐字对 golden —— 三格的期望值是空串 + 节点不可见，少了那三格「无条件挂一句」也能全绿）· `test_q3_a_named_tile_is_always_one_the_player_can_walk_to_right_now`（**「互相」解释与一条冷知识的分界**：点到的那一格必须在当屏的「可去之处」里）· `test_q3_the_manual_line_names_a_table_that_really_teaches_those_builds`（**拿真 JSON 验那行常量**：`BUILD_UNLOCK_SKILL` 每一个非空 `skill.*` 都必须有一本 `learn_skill_id` 指向它的秘籍真的躺在那张表的 entries/guaranteed 里）· `test_q3_the_shared_faucet_claim_has_both_legs_in_real_content`（两条腿分开验，红字说得出哪条断了）· `test_q3_the_here_echo_line_fits_on_one_line_everywhere` · `test_q3_saying_nothing_costs_nothing`。
      - **今天够不着的三个候选（报告而不是编）**：① 「破庙的金刚尊者自己挂着雷罩门」—— 链是通的（`EncounterSetup` → 单位 `statuses` → `StatusDef.resists`，两个类都在白名单），断在 **owns**：要给 `world_context` 加一个键，而 `main.gd` 不在 Q-3 owns。**这一条是最便宜的下一棒。** ② 「雷部护法是全仓第一个对玩家打属性的敌人」—— 断在 `loadout_id → SkillDef.element` 要 `LoadoutDef`，与 R2 卡住的是**同一堵墙**，裁决未回。③ 「竹林道埋伏方先出手」—— 要复述 `BattleSim.ACT_ORDER_TIE_RULE`，在禁入名单上（S1 已逐条核过）。**候选 ① 已由 Q-4 兑现，见下条。**
    - **Q-4「强敌身上」一行 —— 让玩家在挑战 boss 之前，知道它怕什么（2026-07-31）**
      - **由来**：`npc.qinghe.chen_yu.oneshot`（元素一击·奔雷破罡）打得动金刚尊者，机制来源是 **boss 单位自己挂着 `status.qinghe.jingang_bufang`**（`resists.thunder = −10000`）。R2 把这条词条挂在**玩家**身上时的那个数印出来了；挂在 **boss** 身上的那一份 —— 也就是唯一真正撑起 charter 那句「换一套 build」的那一份 —— 此前**一个字都没上过屏**。Q-3 §五把它判成「最便宜的一棒」：链是通的、只差一个 `world_context` 键。本条是它的兑现。
      - **`SkeletonWorldEncounter.enemy_status_ids(enc_id) -> PackedStringArray`（新公共面）**：一份 `enc.*` 的**敌方**单位身上挂着的 `status.*`，**跨单位去重**、按「模板 units 序 × 该单位 statuses 序」= 内容序。未装配 / 触发器缺失 / 模板加载失败 → 空表（同 `enemy_roster` 的降级）。**它与 `enemy_roster` 是一对姊妹，自律同一条**：只返 **id**，一个战斗字段都不带（不看 `stats`/`loadout_id`，不解析 `duration`/`stacks` —— 后两者要配上运行时状态才有意义，属禁入名单那一侧）。返回类型是 `PackedStringArray`，多带一个字段都要改签名。
      - **⚠ 别把它读成「R2 那堵墙塌了」**：R2 卡住的是「敌人**打**什么属性」（`loadout_id → LoadoutDef → SkillDef.element`，`LoadoutDef` **不在**白名单，放开要改 `tools/`，**裁决未回**）。本条答的是「敌人**抗/畏**什么属性」——**另一条链**，`EncounterSetup` + `StatusDef` 两个类都在白名单里，R2 §2.2 早已核过它是通的、当时缺的只是一个消费者。**两件事不同量纲，别并称「够不着」，也别并称「够得着了」。**
      - **`world_context` 新顶层键 `boss_exposure`（12 → 13）** = `_boss_exposure_rows(state, status_names, status_resists)` 产的 `[{element, bp, percent, perk_id, perk_name, ward}]`，**形状与 `exposure` 逐键相同**。**真相源只有一份**：两者都由**同一个** `SkeletonMain._resist_rows` 产（R2 建的那条读法 + `SkeletonGameState.resist_percent` 的换算，Q-4 一个字都没抄），屏侧也由**同一个** `SkeletonWorldScreen._resist_parts` 渲染 —— 于是「玩家那一行印 −100% 而强敌那一行印 +100%」在结构上不可能发生。唯一的差别是谁提供 status id：一边是装备投影（`_projected_character`），一边是遭遇模板（`enemy_status_ids`）。**又一次不需要第五份注入目录**（两份词条目录已经是 `world_context` 的参数），故 **`shot_runner` 一个字节都不用改** —— 且它已有的 `--after-move <tile_id>` 就是 D3 说的那种「注入参数」：`--screen world --after-move tile.qinghe.ruined_temple` 摆出来的正是站在破庙那一屏（`--after-move` 走真实 `move_to`，在 `injected_state` 里、喂给 `world_context` 之前）。
      - **`SkeletonMain._encounter_resist_rows(enc_id, names, resists)` 刻意收 `enc_id` 而不是「boss」**：这条查询对**任何**世界遭遇都成立，「今天只有 boss 那一区用得上」是 UI 决定、不是这条内容事实的边界。写成通用的另有一个可机械检验的好处 —— 差值门可以拿**全部 13 个装配好的 `enc.*`** 去驱动它（实测 1 有 / 12 无，两个方向都有样本），于是「只对某几场返回常量」「取错 side」「漏了跨单位去重」都当场红。⚠️ **但它抓不到「逐场照抄今天内容」的写死表**（变异钉 M2 实测全绿 —— 全仓只有一个 boss，那张表与真值逐条相同）：**那一种由 `test_q4_the_numbers_follow_the_catalog_they_were_looked_up_from` 独家承担** —— 换一份词条目录（那两份本来就是 `world_context` 的参数）喂进去，屏上那个名字/属性/正负/百分数必须整句跟着换。**两条门缺一不可。**
    - **`%Box` 新增节点 `BossExposureLabel`（24 → 25），夹在 `BossLabel` 与 `BossFight` 之间**，`.tscn` 里 `visible = false`。**位置是这一条的核心决定**：它注解的正是那颗「挑战」按钮 —— 读序是「强敌是谁」→「他身上有什么」→「打不打」。文案 `UI["boss_exposure"]` + `UI["boss_exposure_blind"]`，正文那几截复用 `UI["exposure_ward"]`/`["exposure_flaw"]`（**同一批模板**）。
    - **DEMO-V1-PREP-1 新增 `BossPreparationLabel`（25 → 26）**，位于 `BossExposureLabel` 与 `BossFight` 之间且只在 `_boss.here` 时可见。它只复述既有 `world_context`：唯一 current build 的 `display_name`、`equipped_rows` 的已配/总槽数、`equippables` 可配数，以及 `can_act/has_scavenge_source/can_scavenge` 的当前格搜刮状态；不得读取 combat/loot 内部、推算胜率、推荐 build 或把“未核定”默认成零。任一独立事实形状坏时 fail closed 为 `boss_prepare_unverified`。这是 skeleton-private derived presentation：零新 context 键、零 state/save/RNG、零新 signal/ID/asset。
      - **`here` 那道闸（本行唯一一处「屏自己做的决定」）**：判据 = `_boss.here`（`SkeletonGameState.can_fight_boss`，与「挑战」按钮**同一个**判据，屏不另定一个）。三条理由：① **与本屏既有披露口径一致** —— 邻接按钮那两格（匪患/战绩）挂可见度闸因为它们说的是**别处**的内容，Q-3 那一行不挂闸因为它说的是**脚下这一格**（「当前格的内容对站在上面的人不是秘密」）；boss 身上挂着什么是**破庙那一格的内容**，按同一条口径对站在破庙的人不是秘密、对站在清河镇的人还不是他探明的事，而 charter 那句里「**找一条线索**」正是这一步；② **它把决定与信息摆在同一屏** —— 站在破庙时，上一行是「强敌：… · 就在此地」、下一行是「挑战」，同屏往上是 Q-3 那句「3 套武学要参悟的秘籍，就出在此地」，往下是「参悟」与「武学」两区，**charter 那句话的四个动作第一次全部落在同一屏上**；③ **零布局成本**。**代价（诚实记账）**：没走到破庙的玩家读不到这件事（`%BossLabel` 仍无条件说「强敌在破庙」，故路是通的，但确实**多要求一次出行**）。若将来判定这一步太贵，去掉的是这道闸而不是这一行 —— 那时七格差值门会红一次，那正是一次显式决定该有的样子。
      - **诚实边界印在屏上，不是只写在注释里**：`UI["boss_exposure_blind"]`（「你这一套打不打得出雷，此处不知」）**与那个数同生共死**，有一道门钉着。屏说得出「他挂着一条对雷 −100% 的词条」（可查的静态内容事实）；说**不出**「所以你能赢」—— 那要三样东西，一样都不在展示链上：你这套 build 打不打得出雷（`LoadoutDef`，不在白名单）、那个乘区换算成多少伤害（`DamagePipeline`，禁入名单）、这一场怎么走（要真跑一遍 = ADR-0005 #9 红线）。**不印那半句，上一句会被读成「换套 build 就能赢」。**
      - **布局实测（本棒重量，全部本棒复跑）**：**没站在破庙时零成本** —— 新游戏内容最小高仍 **488px** · 残血+一瓶药仍 **496px** · 「可去之处」首按钮顶边仍 **y=68** · `%Back` 底边仍 **y=356** · 满目录仍 **1182px** · 气血行 **546/504px（未碰）** · 最长邻接按钮 **320px（未碰）** · 最长「此地」行 **480px（未碰）** · 最长「身上」行 **222px（未碰）** · 行装按钮真上界 **602px / 余 26px（未碰）**。**站在破庙那一屏**：内容最小高 **564px**，其中**本行净成本恰好 16px**（同格 A/B 实测：同一份 state 只把抗性目录换成空的 → 548px），这一行 **450px / 628px（余 178px）**、单行 12px；「强敌」三行全部在折叠线以上（名字 y=192 · 本行 y=208 · 「挑战」y=224 · 折叠线 y=332）。**没走的那条路也量了**：接在 `%BossLabel` 末尾 = **606px / 628px（余 22px，比 S1 记的行装按钮那 26px 还窄）**，故走独立节点 —— Q-3 §9.3 那条「同一条纪律在整句上可能给相反答案」的第二个落点。
      - **门（11 道，全在既有的两份测试文件里，零新建文件、零新门、`tools/**` 零字节）**：`test_world_screen` 的 9 条 `test_q4_*`（**出口判据·差值形式**：七格逐格对「boss 单位真实挂着的 status × `resists` 系数」+ 一条**写死整句**的 golden 挡「改文案不改数据」那个方向 · 13 个 `enc.*` 逐个对原始 JSON · **空目录时整行消失** · **换一份词条目录喂进去屏上整句必须跟着换**（唯一堵得住「一句碰巧写对的常量」的那条，见下）· 诚实边界与那个数同生共死 + 不许出现任何武学名 · 主语不串（同一条词条两行不能是同一句，且那一截逐字相同）· 行宽双读数 · 同格 A/B 净成本）· `test_world_encounter` 的 2 条（敌方词条 == 模板那一侧写的、跨单位去重；**「取错侧会不会被看见」有真实对照组** —— 今天只有 boss 那一场两侧不同，找不到就前提红）。
      - **它够不着的那一半（报告而不是编）**：**「这一击会被放大多少」说不出来**（`DamagePipeline` 的 fold + 夹取 + `MIN_DAMAGE` 在禁入名单上）；**「你打得赢吗」说不出来**（要跑一场）；**「你这套 build 打不打得出雷」说不出来**（`LoadoutDef`，R2 那堵墙，裁决未回）。前两者屏一个字都不提，第三者**屏明说自己不知道**。
      - **🔴 一条被变异钉逼出来的教训（写在这里免得下一棒重犯）**：全仓只有**一个** boss，故「七格逐格」与「13 个遭遇逐个」这两条**多输入**差值门，**都放得过一张逐场照抄今天内容的写死表**（M2/M10 实测）——「多输入」不等于「多内容」。堵住它的是**换输入**而不是**加样本**：把 `world_context` 那两份词条目录换成人造的喂进去，屏上整句必须跟着换。**跨单位去重那一行今天则完全没有活样本**（M7 实测不红：44 份模板里没有任何一份把同一条 status 挂在两个敌方单位上），它是防御性的、门的形状对但缺一个正样本 —— 照实记，不是漏洞。
    - **W-1 邻接按钮的脚程那一格 —— 让玩家在按下「去哪」之前知道这一步要花几天（2026-07-31）**
      - **由来**：几乎所有「随时间变好」的机制都按天算（通缉衰减 `ClLawSim.day_tick` / 资源恢复 `WorldTick` / 搜刮冷却 `can_scavenge`），而**推进天数唯一的通道是出行**（全仓只有 `SkeletonGameState.move_to` 里那个逐日循环会产 `day_advance` —— 全仓 grep 过 `WorldTick.day_tick` 的调用点，只有它一个在玩法路径上）。在 W-1 之前，屏上关于天数**只有余额没有价钱**（最上面那行 `第 N 天`）：黑风寨山脚 3 天、清河镇 1 天、其余 2 天，玩家按下去之后才知道。Q-3 把它记成「『去哪』这个决定里唯一还看不见的代价」。
      - **`UI["neighbor"]` 从 `%s（%s · %s）` 扩成 `%s（%s · %s · %s）`**，新的第二格 = 私有 `_travel_text(tile)` = `UI["travel_days"]`（`路上 %d 天`）% **目的地** tile 的 `travel_cost`。**零新节点**（`%Box` 仍 25 个直接子节点，`.tscn` **一个字节没动**）· **零新 context 键**（从既有 `state` 装配出来的 grid 现算，同 D-18 匪患 / D-2 气血行）→ **`shot_runner.gd` 一个字节没动** · 零新信号/动作/WorldDelta · 零内容改动 · 零新 ID。
      - **位置：括号里第一格，排在可见度之前**（这是位置判断，不是排版）。可见度那一格是**一道闸** —— 它右边的每一格（匪患 D-18 / 战绩 P2）都被它闸着（`unknown` 那一档两格一起闭嘴）。而脚程**不挂任何闸**：那两格说的是**目的地的内容**（「那一格有人」是他还没探明的事），脚程说的是**这一步的价钱**，而 D-13/X3 的既定口径是「屏负责让他**知道**代价、不负责替他**决定**」—— 一个连价钱都不告诉他的选项没法知情同意；何况「从这儿走到那儿有多远」不是目的地的秘密。**闸的左边只放不被闸住的事实**，于是这一串读起来是「要付什么 → 我对那儿知道多少 → 我知道的内容」。
      - **真相源只有一份，屏在这里做的是「读」不是「算」**：`travel_cost` 的权威是 tile 内容（`world_tile_lab/data/tiles/*.json` → `WorldTileState.travel_cost`；**默认值 1 也住在 world_tile_lab 那边，屏不抄默认值**），出行规则的权威是 `TravelResolver.travel`（`days_elapsed += t.travel_cost`，**只按「进入」的 tile 累加、起点不计**）。屏一次算术都不做、不抄第二张表。**⚠ 一处诚实边界**：「这一步 = 进入一个相邻格 = 付它一格的 `travel_cost`」是那条规则的**单跳退化情形**，而 world_tile_lab 今天**没有**零副作用的「问一下这条路要几天」入口 —— `TravelResolver.travel(grid, from, to, rng)` 会当场消费 world 流掷遭遇骰，拿它做预览会推着游标走、破坏确定性。**故这里没有可抄的入口，也没有抄**；这条复述的强度靠一道**真走一步**的门顶着（见下），缺的那个入口报给 world_tile_lab（记 STATUS「下次建议」）。
      - **布局实测（本棒重量，两个上界分开记）**：**今天内容的真上界 320px → 398px**（`黑风寨山脚（路上 3 天 · 明知 · 匪患 100% · 曾放倒 29997 人次）`，可用 628px，**余 230px**；枚举基底 = **P2 那 126 屏原样**，7 格站位 × 3 档可见度 × 6 档人次量级）· **含越界脚程样本 416px**（`路上 9999 天`，**余 212px**；另加 4 档越界脚程 × 7 格 × 3 档可见度 = 84 屏，合计 **210 屏**）—— `travel_cost` 在 schema 里**只有下界 1、没有上界**（`world_tile_state.schema.json` 的 doc 原话），故它与战绩那一格同样需要一个越界样本回答「印到四位数会不会裁字」。**+78px 恰好是 `路上 3 天 · ` 这一截**（按 ADR-0006 的 2:1 网格逐字对得上）。按钮仍单行（20px）。**纵向零增长**：新游戏内容最小高仍 **488px** · 残血+一瓶药仍 **496px** · 「可去之处」首按钮顶边仍 **y=68** · 折叠线仍 **y=332** · `%Back` 底边仍 **y=356** · 满目录仍 **1182px** · 气血行 **546/504px（未碰）** · 最长「此地」行 **480px（未碰）** · 「身上」**222px（未碰）** · 「强敌身上」**450px（未碰）** · 行装按钮真上界 **602px / 余 26px（未碰）**。
      - **门（6 条，全在既有的 `test_world_screen.gd` 里；零新建测试文件、零新门、`tools/**` 零字节）**：`test_w1_the_days_on_the_button_are_the_days_the_step_really_costs`（**出口判据·差值形式**：12 条邻接边**一条不落**，屏上那个数必须**恰好等于真调一次 `SkeletonGameState.move_to` 之后 `current_day` 的增量** —— **比对的另一侧是真的结算路径，不是第二份常量表**；边集从磁盘 tile JSON 的 `coords` 独立算出，不问 `WorldGrid.neighbors`）· `test_w1_the_number_follows_the_tile_it_was_read_from`（**换一份内容喂进去**：清河镇的 `travel_cost` 改成 1/3/7/999，屏上那个数与真走一步**同时**跟着换 —— **这是唯一挡得住「一张逐格照抄今天内容的写死表」的那道门**，Q-4 §四.2 的教训；同一条里还钉着**指错格**：改**当前格自己**的 `travel_cost`，屏上一个数都不许动）· `test_w1_the_price_tag_is_the_sentence_we_meant_to_write`（**写死整句的 golden**，专挡「改文案不改数据」那个方向 —— 别处的期望值也是拿 `UI` 模板拼的，模板一改两侧一起变、永远不红）· `test_w1_every_road_out_carries_its_price_and_carries_it_first`（12/12 覆盖 + 位置：脚程必须是括号里第一格；期望值走磁盘 JSON 那条独立路径）· `test_w1_the_price_does_not_rank_or_lock_the_roads`（**不排序 / 不推荐 / 不禁用**：按钮次序仍是地理序，**今天的可证伪样本**是站在竹林道时最便宜的清河镇排在**最后**一颗）· `test_w1_a_road_you_cannot_walk_still_shows_what_it_would_cost`（力竭时按钮 disabled 但价钱照写 —— 价钱是**这条路**的属性，不是玩家状态的属性；⚠ 那一屏「屏上的数 == 真走一步的增量」不成立**且不该成立**，`move_to` 会拒绝出行，差值门的前提写的正是「玩家走得动」）。另有三条既有门跟着改了期望值（`test_neighbor_buttons_disclose_the_ambush_risk` / `test_the_disclosure_gets_sharper_as_the_place_gets_more_familiar` / `test_skeleton_main.test_the_first_world_screen_a_player_sees_already_discloses_the_only_road_out`），**没有改动任何一条既有断言的语义**。
      - **⚠ 两个定位式投影跟着挪了一格**：`_disclosure_of` / `_tally_of` 取的是 `split(" · ")` 的第 n 段，W-1 在括号最前面插了一格，两者各 +1。**这类投影对插入天然脆弱** —— P2 那次就是没挪，于是分档断言差点去比一个与它无关的量（D-23 修过的形状）。三个投影（脚程 / 披露 / 战绩）现在挨着写，改一个就看得见另外两个。
      - **观察面又落后了一格（照实记，刻意没追平）**：`sim/loop_sim_runner.gd` 的 `observable_neighbors` 行里既没有 `travel_cost` 也没有 P2 的战绩 —— `observable_greedy` 现在比真玩家看得见的**少两格**。追平会改变它的行为（多一个价钱维度 = 一个真会改读数的旋钮），那是一次实验设计决定，不是顺手的补丁。该文件头两处陈旧事实（「travel_cost 是一份玩家在世界屏上看不到的地图」/「邻接按钮 = 地名·可见度·匪患」）**已按实测改写**。
    - **W3 邻接按钮的内力那一格 —— 让玩家在按下「去哪」之前知道「那一格打起来，两边的内力回不回」（2026-08-01；第八轮外部评审判据 ③ 的落点）**
      - **由来**：判据 ③ 原文是「**世界屏给出足以区分这两种处境的信息**，玩家能在交战前作出选择；**报告和测试不计作第三份玩家产出**」。U-3（`reports/u3_the_second_axis_was_never_the_objective.md`）把 `encounter.qinghe.escort_ironclad` 三个 `qi_regen` 全改成 0，实测控制流在那一格的优势从 **+67.92 / +64.19 塌到 +25.26 / +25.91**（n=400×两窗口、配对、四个跨格 CI 全不含 0），而速杀 build 的失血只动了 **80.47 → 80.24**——**同一格内容对两套 build 的含义方向不同**，而在本棒之前屏上**一个字都没有**（玩家只能按下去、打完一场、从战报那行「内力不足」反推）。
      - **`SkeletonWorldEncounter.unit_qi_regen(enc_id) -> Dictionary`（新公共面）** = `{"player": PackedInt32Array, "enemy": PackedInt32Array}`：一份 `enc.*` 里**每侧每个单位每回合回多少内力**（`EncounterSetup.units[].qi_regen`），按「模板 units 序」= 内容序、**不去重**（两个敌人各回 3 与一个敌人回 3 不是同一件事，而上下界的正确性依赖每个单位都在表里）。未装配 / 触发器缺失 / 模板加载失败 → 两侧空表（同 `enemy_roster` / `enemy_status_ids` 的降级）。**它是那两个的第三个姊妹，自律逐字相同**：只返一种标量，不看 `stats` / `loadout_id` / `statuses` / 拓扑 —— 返回值的两个成员都是 `PackedInt32Array`，多带一个字段都要改签名。
      - **⚠ 它同样不是「R2 那堵墙塌了」**：本条读的是**单位面板上的一个静态整数**，不经任何 loadout。R2 卡住的那一跳（`loadout_id → LoadoutDef → SkillDef`）**在本棒里原样卡着**，而且这一次它卡住的是**需求那一半**：「我这套 build 每回合烧几点内力」屏说不出来（`LoadoutDef` 不在 `check_lab_boundary` 白名单，放开要改 `tools/`，**裁决未回**）。**故屏只报供给、不报需求，也不下任何判断。**
      - **`world_context` 新顶层键 `qi_supply`（13 → 14）** = `_tile_qi_supply(state)` 产的 `{tile_id: {"player": [min, max], "enemy": [min, max]}}`。**只收「真有装配好遭遇」的 tile**（清河镇那种**键根本不存在**，不是值为 `[0,0]` —— 与 `tally` 那条区分**是同一条**：「这条路上没人拦你」与「有人拦你、而且他们内力不回」用同一个 0 表达就把前者说成了后者）。数据源同 `tally` 那条路（`tile.encounter_tables` → `WorldEncounterTrigger` → `EncounterSetup`），故**不需要第五份注入目录、`shot_runner` 一个字节都不用改**（D3 纪律在这里也只需要「加键」那一半）。
      - **两侧分开印，不合成一个「难度」词 —— 这是判据不是措辞**：你这一侧回不回决定「我的招还打不打得出来」，他那一侧回不回决定「我还挨不挨得着打」；U-3 的 2×2 把这两半量成了两个**方向不同**的独立效应（只断玩家侧 = 全员变糟、只断敌方侧 = 只补偿会挨打的人）。合成一个词 = 把两个自变量绑成一个。**按钮上因此没有「难 / 易 / 推荐 / 不利 / 危险」任何一个字**（外部评审对邻接按钮的原话就是「不显示难度或推荐 build」），有一条门逐字扫这五个字。
      - **`UI["neighbor"]` 的第四格从「匪患[ · 战绩]」扩成「匪患[ · 内力][ · 战绩]」**（`world_screen._refresh` 串好）。新文案 `UI["qi_flow"]`（`每回合内力 你%s 敌%s`）+ `UI["qi_flow_one"]`（`+%d`）/ `UI["qi_flow_span"]`（`+%d~%d`，**下界在前**）。**零新节点**（`%Box` 仍 25 个直接子节点，`.tscn` **一个字节没动**）· **屏一次算术都不做**（上下界在 `SkeletonMain._span`，同 `_tile_tally` 的求和去重）。
      - **位置：插在匪患与战绩之间，不是接在最后**（分组判断，不是排版）。D-18/P2 立的口径是「这一格**是什么**」在前、「**你**干过什么」在后；匪患（会不会打起来）与内力（打起来两边的资源怎么走）都是目的地的内容事实，战绩读的是玩家自己的存档。**三格共用同一道可见度闸**（`unknown` 一档一起闭嘴，理由同 P2：这时冒出一句「每回合内力 你+6 敌+1」等于替「匪患不明」承认了那里有敌人）。
      - **⚠ 第三个定位式投影跟着挪了一格**：`test_world_screen._tally_of` 从 `parts[3]` → `parts[4]`，新增 `_qi_of` = `parts[3]`。**这正是 W-1 那条注释预告过的脆弱，而它这次被实测抓住了**（不挪 → 六条战绩断言红成「期望『未曾交手』、屏上『每回合内力 你+6 敌+1』」）。四个投影仍然挨着写。
      - **今天的实测读数（本棒复量）**：废弃镖局 `你+0~6 敌+0~5`（四张表里 `escort_ironclad` 一张全 0）· 破庙 `你+6 敌+2~6` · 竹林道/乱葬岗 `你+6 敌+1` · 黑风寨山脚 `你+6 敌+3` · 石佛崖 `你+6 敌+6` · 清河镇**整格不印**。全 46 份模板里「两侧全断」**恰 1 份**、「单侧全断」**0 份**。
      - **布局实测（本棒重量）**：**今天内容的真上界 398px → 548px**（`废弃镖局（路上 2 天 · 粗知 · 匪患常有 · 每回合内力 你+0~6 敌+0~5 · 曾放倒 59994 人次）`，可用 628px，**余 80px**）· **含越界脚程样本 566px**（**余 62px**）· 按钮仍是单行（最高 20px）。枚举基底仍是 W-1 那 210 屏。
      - **够不着 / 刻意不做的那几半（报告而不是编）**：① **「这一格有几分之几的场次断供」说不出来** —— 那要复述 `TravelResolver`「先按 `bandit_activity` 掷、再从 `encounter_tables` **等权**抽」这条结算规则（同 `_travel_text` 拒绝复述 `+=` 的纪律），故屏报的是**上下界不是分布**；② **「你这套 build 撑不撑得住」说不出来**（`LoadoutDef`，裁决未回）—— 玩家自己那一半的知识来自他打过的仗，战报那行「内力不足」是这条闭环的另一端，而它早就在那儿；③ **常驻强敌不计入**（不在任何 `tile.encounter_tables` 里，理由同 `_tile_tally`）；④ **这一行不随行装/build 改口** —— `qi_regen` 是**单位级**字段，`assemble` 只覆盖 `character.stats`/`loadout_id`，`augment` 只动 `character`。它说的是**那一格**，不是**你**（「你」那一半是 R2 的「身上」）。
      - **门（9 条，全在既有的三份测试文件里；零新建测试文件、零新通用门、`tools/**` 零字节）**：`test_world_screen` 的 5 条 `test_w3_*`（**判据 ③ 本身**：竹林道路口两颗按钮上那句话必须不同、且断供那一格两侧各自说出 0 · **换内容门**：把 tile 的 `encounter_tables` 换成单场逐个试，13 份遭遇产出 9 句互不相同的话，期望值走**原始 JSON** · **只读一侧可见**：12 份两侧不同的遭遇逐份钉 · 可见度闸 · 「没人拦你」整格不印）+ 更新后的 `W1_EXPECTED_BUTTONS_AT_BAMBOO` 写死 golden（挡「改文案不改数据」那个方向）· `test_world_encounter` 的 3 条（逐份对原始 JSON · 读错侧可见 · **全仓「两侧全断」恰 1 份且无单侧全断**）· `test_skeleton_main` 的端到端那一条（玩家按下「新游戏」看到的第一屏第一颗按钮上就有这一格）。
      - **🔴 一条必须写进契约的判据边界（不写下来下一棒一定会踩）**：**今天全仓唯一那份断供是「两侧同时断」的**，故任何形如「这一格断不断供」的**布尔**谓词，在「只读玩家侧 / 只读敌方侧 / 两侧读同一份」三个变异下**读数完全相同** —— 两个自变量被内容绑成了一个（本仓抓到过的第 2 类假门）。**故上面那几条门比的是逐侧的整数表，不是一个布尔。** `test_world_encounter.test_w3_exactly_one_template_pays_no_stipend_and_it_pays_neither_side` 把这个前提本身写成了一条会红的断言：内容侧哪天出现单侧断供的模板，它会红，红字里写着「那两条门现在可以收紧了」。
      - **观察面刻意没追平**（照 W-1 先例）：`sim/loop_sim_runner.gd` 的 `observable_neighbors` 行里没有这一格。追平会改变 `observable_greedy` 的行为（多一个真会改读数的维度），那是一次实验设计决定，不是顺手的补丁；已记 STATUS。
    - **`world_battle_setup(enc_id, state, item_defs) -> EncounterSetup`**：世界遭遇（出行触发 / boss 挑战 / 六扇门追捕）→ 可打的 setup，**唯一装配路径**。按序做全三件事：① 追捕 flee 换 loadout（`is_pursuit_enc` → `_pursuit_player`）② L9b 装备投影（`inventory` + `item_defs` 交 `SkeletonWorldEncounter.assemble` → `LtBuildAssembler.augment`）③ 世界叙事名（`_world_named`）。任一步 fail → null（调用方「不打、回世界屏」）。
    - **`menu_battle_setup(state, item_defs) -> EncounterSetup`（D-10，历史回归 helper）**：为保留的内部 `_enter_battle` 装配可打 setup，现行产品菜单无调用方。固定模板 **`MENU_ENCOUNTER = "encounter.qinghe.duel_rival"`**（`encounter.*` 内容 ID 串，文件定位交给 `SkeletonWorldEncounter` 的「文件名 = ID 末段」约定）+ 当下 GameState `player.stats`/`loadout_id` + L9b 装备投影。与世界遭遇的差别只有两点：模板是**固定**的（不经 `enc.*` 触发器解析），且**没有追捕 flee 覆盖 / 世界叙事名**（那两件事按定义只属于世界遭遇）。任一步 fail → null（helper 回菜单、不推进）。它仅保留「装备投影 + 同一份 report 落 hp/战绩」的历史回归门；玩家自愿演武从清河镇对手进入。
    - **`battle_context(setup, seed, presentation_role, return_screen := WORLD) -> Dictionary`（D-10 收 resolve；DEMO-V1-USABILITY-2 加表现来源）**：先验证 `presentation_role` 属于 skeleton 私有闭集 `menu_drill|ambient_encounter|qinghe_rival|pursuit|main_goal|synthetic_fixture`，非法值 fail closed、返回 `{}` 且**不 resolve**；成功才返回 `{setup: to_dict(), report: BattleSim.resolve(setup, seed), return_screen, presentation_role}`。该字段只说明这份既有战报从哪个玩家/取证入口进入表现层，不进 GameState/BattleReport/combat contract；清河镇自愿切磋仅由该镇按钮显式传入 `qinghe_rival`，不得复用途中遭遇角色。固定 `shot_runner --encounter` 必须标 `synthetic_fixture`，即使模板看似 Boss 也不得冒充主线。
      - **这是全 lab 唯一的 `BattleSim.resolve` 调用点，一场战斗只 resolve 一次。** D-2 起 Main 恒 resolve 一次（落 hp/战绩 + 追捕回写），而战斗屏 `_run_and_render` **仍自己 resolve 同一场** → 每场非追捕世界战斗跑两次完整结算（两份 report 实测逐位相同，故不是正确性问题，是白烧）。现在 report 随 context 下推，**屏侧不再持有任何结算入口**，于是 **ADR-0005 #9「渲染 = 播放 BattleReport，不是现场模拟」第一次是字面事实**，而不是一条要靠人遵守的纪律。
      - **需要 report 的调用方从返回值里取 `ctx["report"]`**（`_enter_battle` / `_enter_world_battle` 都这么做），**不要另调一次 resolve**。于是「屏渲染的那一场」与「落进存档的那一场」是**同一个 dict 对象**——追捕回写不错配这件事从「靠同 setup+同 seed 的确定性推理」变成结构事实。
      - **刻意不带 `seed` 键**：屏不 resolve 就不需要种子；不给它种子，就没人能顺手把「屏自己再算一次」加回来而不被 `_render` 的「没 report 就演不出来」挡住。（战报抬头显示的 seed 来自 report 自己的 `seed` 字段，不受影响。）
    - **Q-1：`_enter_world_battle` 在这份 ctx 上另加一个 `spoils` 键**（战利品的中文名列表），**加在 `battle_context` 外面**——它依赖 `report.result`，而 report 正是本函数的产物。屏对缺键默认 `[]`。
    - **`is_pursuit_enc(enc_id) -> bool`**：`ClLawSim.TIER_PURSUIT_ENC` 值域查询（闭集权威在 crime_law_lab，skeleton 不另抄）。装配侧（换 flee kit）与结算侧（战后回写 wanted/law_heat）共用同一判据。
    - **为什么落在 `SkeletonMain` 而不是 `SkeletonGameState`**：这几块产的是**展示形状**（`display_name`/`current`/`here`/按 UI 需要排序），是 Main→屏 的下推词汇，不是 canonical 状态或世界规则——搬进 `SkeletonGameState` 会让「canonical 状态 + 规则」那一层开始认识 UI。且 `PURSUIT_PLAYER_LOADOUT`/`_world_named` 本就在此。先例也已存在：`shot_runner` 早就静态读 `SkeletonMain.SCREENS`（屏幕权威在 Main）。
    - **门（D3）**：`test_shot_runner.test_world_context_keys_match_what_main_pushes`（键集同源）· `test_world_context_fills_every_panel_the_screen_draws`（四区都有内容，变异钉：world 分支改回只给 `{state}` 即红）· `test_world_encounter_pursuit_reproduces_the_runtime_flee_loadout`（bug B 变异钉）· `test_skeleton_main.test_enter_world_battle_pushes_exactly_the_shared_assembly`（Main 下推的 setup 与共用入口逐字段相同）· `test_world_context_is_callable_without_a_main_instance`（**静态且纯**——`shot_runner` 是 SceneTree 脚本、不实例化 Main，这是它能调用的硬条件，不是风格偏好）。
    - **门（D-10）**：`test_shot_runner.test_battle_context_keys_match_what_main_pushes`（battle 版键集同源）· `test_context_for_battle_assembles_and_resolves_the_named_encounter`（`--seed` 真被那一次 resolve 消费——只断言「report 非空」时，seed 被忽略也照样绿）· `test_context_for_battle_without_encounter_reproduces_the_menu_battle`（默认战斗屏截的与运行时按「新游戏」打的逐字段相同）· `test_menu_encounter_template_loads` · `test_skeleton_main.test_battle_screen_cannot_conjure_a_battle_without_a_report`（**变异钉①**：把 resolve 加回屏 → 那条错误分支再也走不到）· `test_battle_screen_plays_exactly_the_report_main_resolved` · `test_the_report_on_screen_and_the_one_in_the_save_are_the_same_battle`（**变异钉②**：屏与落账拿到不同 report → 红；用终局 hp 这个**中间值**判而非胜负，胜负只有两档、换一场也有一半概率撞对）· `test_no_screen_holds_a_battle_resolution_entry_point`（**结构门**：扫 `screens/**.gd` 的代码行[剥 `#` 注释]，出现 `BattleSim` 即红）· `test_menu_battle_path_consumes_the_outcome_like_every_other_battle` · `test_menu_battle_now_eats_the_players_equipment`。
      - **⚠ 一条诚实的覆盖边界**：把「屏自己再 resolve 一次**同一场**」（`resolve(setup, report.seed)`）加回去时，产出的 report 与下推的**逐位相同** → 上面所有行为门**全绿**，只有那道**结构门**会红。实测确认过（本棒变异 ①b）。这就是为什么「屏不准出现 `BattleSim`」值得有一道源码扫描门，而不是只靠行为断言。
  - `goto(screen_id: String, context := {}) -> bool`：换屏。成功 true。未知 id → `push_error` 返回 **false 且不动当前屏**（fail-loud + 原子：宁可停在原屏，也不留一个没有屏的 Main）。context 经 `enter` 下推（见 SkeletonScreen）。
  - `current_screen_id() -> String`（未挂屏时 `""`）· `current_screen() -> SkeletonScreen`（未挂屏时 null）。
  - `quit_game() -> void`：**全 lab 唯一碰 `get_tree().quit()` 的地方**（屏只发 `quit_requested`）。
  - `SCREENS: Dictionary`（screen_id → PackedScene，**preload** 而非 load：屏场景路径写错/文件删了 → 编译门当场红，而不是玩家点到那个按钮才崩）。**id 侧权威不在此**，见下；两者由 `test_skeleton_main.test_screens_map_covers_every_screen_id` 的 drift 门锁死。
  - `START_SCREEN` = `SkeletonScreen.MENU`。
  - **换屏语义**：`remove_child`（立即，故换屏后 `current_screen_id()`/`get_child_count()` 当场就是新值，不必等一帧）+ `queue_free`（延迟到帧尾）。**绝不 `free()`** —— goto 常从当前屏自己的按钮回调里调起，立即 free = 引擎返回到已析构对象 = **原生 signal 11 而非 SCRIPT ERROR**（grep 不到，FEASIBILITY §headless 验证闭环点名的坑）。摘屏前先断开信号，防旧屏（帧尾才死）触发幽灵跳转。
- **SkeletonGameState**（`game_state.gd`，W0-c；WT7a 扩世界字段）：canonical **GameState v0** —— 全项目第一份真被存盘的 GameState（ADR-0002 #1 的第一个实体）。纯静态。
  - **形状**：`{schema_version:1, battles_fought:int≥0, next_seed:int≥0, current_day:int≥0, player_tile:非空string, world:{tiles:{tile_id:WorldTileState.to_dict()}}, player:{stats:七维整数dict, loadout_id:String ∈ SkeletonGameState.BUILD_CHOICES, hp_max:int≥1}, wanted:ClWantedState.new_empty()形状, world_rng_cursors:{流名:游标十进制串}, record:{wins,losses,loss_streak:int≥0, defeated:{character_id:int≥1}}, run_seed:int≥0（**可选**，D-17a）}`（键集合权威 `STATE_KEYS`，与 `new_game()` 由 drift 门锁死；`INT_KEYS` 是须整数校验的子集，`player_tile`/`world`/`player`/`wanted`/`world_rng_cursors` 各自另有类型校验，见 `is_valid`）。**`wanted`（CL7a）是必填子树**（同 `world`/`player`，非可选）：`new_game()` 播 `ClWantedState.new_empty()`，`is_valid` 委托 `ClWantedState.is_valid` 深校验（缺失/坏形状 → 非法当无档，同「无 `player` 旧档不迁移」先例）。全整数/串键 = canonical。**`world_rng_cursors`（codex 评审 finding #1）是可选字段**：present 时须为 `{String→String}`（游标的**十进制字符串**编码——int64 位模式可 > 2^53/负，raw 塞 JSON number 经 float64 丢精度，gotcha #6/S8）；**缺失合法**（旧档无此键 = 世界流从 `BASE_SEED` 起 = 现行为，向后兼容不失效——区别于 `player` 缺失=无法装配战斗故必填）。`new_game()` 播种空 dict。编解码助手 `encode_rng_cursors(snapshot:{名→int}) -> {名→str}` / `decode_rng_cursors({名→str}) -> {名→int}`（Main `_persist`/`_get_world_rng` 调用，桥接 core `RngService.snapshot_cursors`/`restore_cursors` 的进程内 int 游标 ↔ 存盘字符串）。**游标是存档快照、非玩法字段**：非系统/agent 提案的世界变更，而是 RngService 确定性流位置的序列化，故在存盘点直接组装（同 `new_game` 装配 `world.tiles`），不经单条 reducer delta（WorldDelta 只承载确定性标量、无法表达一张游标表）；含入 canonical state/StateHash 是对的——复现未来须知流位置，字符串编码使其 round-trip 稳定。**刻意不记战斗内容**（结果/回合）——v0 存「进度」非「战报」，BattleReport 是瞬态词汇不入长期 state。
  - **`player`（WT7b：玩家角色状态字段；A10 收紧持久化域）**：GameState 首个玩家侧字段——出行触发遭遇时装配 EncounterSetup 的玩家来源。**MVP 最小面 = 可变战斗态（`stats` 七维）+ 装配的 `loadout_id`**，`new_game()` 播种 provisional 陈羽数值（同 duel/skirmish seed）+ `loadout npc.qinghe.chen_yu`。`is_valid` 在读取/迁移后的最终 GameState 上要求 `loadout_id` 精确属于 `BUILD_CHOICES`；不认识的、敌方的、旧但未策展的非成员都当坏档拒绝，不静默改回起手 build。解锁进度不属于形状：合法成员即使当前未解锁仍是合法持久化值，玩家主动切换时的解锁纪律归 `set_loadout`。**刻意不存 display_name/名字**（中文字面量进 GameState 会绕过缺字门；名字由遭遇模板玩家单位携带，在 combat 数据文件里 = 缺字门覆盖）。**不含 hp 战后回写**（v0 不记战报）——本字段是未来 hp 持久化/成长的落点，MVP 静态不变。`SkeletonWorldEncounter.assemble` 用它覆盖模板玩家占位的 `character.stats`+`loadout_id`。
  - **`new_game(run_seed := BASE_SEED)`（D-17a 起收参）** · **`advance_after_battle(state, outcome := {})`**（**经 `Reducer.apply` + `WorldDelta`**，硬约束 #1：battles_fought+1、next_seed+1；**D-2 起收可选 `outcome` = `report["outcome"]`**，见下方 D-2 条；失败 push_error 返回原件深拷贝）· `next_seed(state)` · **`run_seed(state)`（D-17a）** · `is_valid(state)`。
  - **D-17a run seed 一等化（2026-07-26 —— 「每个玩家的每一局都逐位相同」的修法）**：新增**可选**顶层键 **`run_seed`（`RUN_SEED_KEY`，int≥0）** = **这一局的种子**。
    - **病灶（D-16 实测，`reports/d16_loopsim_seed1.md`）**：`new_game()` 恒播 `next_seed = BASE_SEED = 1`，且 `SkeletonMain._get_world_rng()` 也恒用 `BASE_SEED` 开世界流 → **两条线的根都是编译期常量**。于是这条链是**确定性的**：满血 120 出城 → 清河镇只有竹林道一个邻居 → 必触 `enc.qinghe.bamboo_ambush` → 战斗种子 1 → seed 1 是必败那场（本 lab 凡需玩家活着走出来的测试都显式改用 `SURVIVED_AMBUSH_SEED` = 6，正是佐证）→ 0 血 → D-13 力竭闸 → 空行囊 → **无任何合法动作**。四条策略实测在第 2–7 天全部死锁。
    - **诚实边界：本次改动只修「①每一局都相同」，不修「②第 2–7 天死锁」。** ② 的真修法是 STATUS 顶部那张 A/B/C 三候选表（**用户拍板**）或内容侧，都不在 skeleton 一家范围内。**但 ① 是 ② 的任何一个答案能生效的前置条件**：今天即使加一颗「重开一局」按钮，按下去也是逐位相同的那场必败 —— 本键把那面**不可证伪的墙**换成**掷骰**。
    - **两处消费点，缺一即只做了一半**：① `new_game(run_seed)` 用它播 **`next_seed`**（战斗线 —— 首战种子必须是本局的种子，否则「换一局」只换了遭遇在第几天撞上）；② **`SkeletonMain._get_world_rng()` 用 `run_seed(state)` 开世界 `RngService`**（世界线）。门 `test_skeleton_main.test_two_new_games_with_different_run_seeds_are_two_different_runs`（**变异钉**：`_get_world_rng` 改回 `RngService.new(BASE_SEED)` → 两局 `world_rng_seed()` 相等即红）· `test_a_run_seed_reaches_the_world_stream_not_only_the_battle_line`。
    - **不经 Reducer 写（硬约束 #1 的正确读法）**：`run_seed` 是 `new_game` 播种的**初始值**，同 `schema_version` —— 一局开始时定下、此后一位不变，**不是状态变化**。**结构门** `test_run_seed_is_never_written_through_a_world_delta`（扫本 lab 全部 `.gd` 的代码行[剥 `#` 注释]，任何 `target_path` 与 `run_seed` 同行即红）把「它永远不走 Reducer」钉成机械事实。
    - **存在性可选、存在时严格**（`is_valid`，与 `RNG_CURSORS_KEY` 完全同一个模式）：**v4 老档没有本键且不进迁移链** → 缺失即降级为 `BASE_SEED`（= 今天那条世界线，逐位不变），**不判损坏**；present 时校验 **TYPE_INT 且 ≥0**。**故 `SCHEMA_VERSION` / `SAVE_STATE_MIGRATION_STEPS` / `save_manager.gd` / `save_envelope.schema.json` / `core_lab/CONTRACT.md` 一个字未动 —— 零迁移、零 core 改动、零 fixture。** 两半缺一不可：只做「可选」→ `"run_seed": "abc"` 那种坏档会被 `int()` 静默转 0 后拿去开世界流；只做「严格」→ 所有 v4 老档当场变损坏档。
    - **`new_game` 对负 `run_seed`：push_error + 回落 `BASE_SEED`**（不是原样播进去）—— `is_valid` 要求 ≥0，播负数 = 产一份**一出生就被自家形状门判损坏**的新游戏。宁可给一份能玩的基线。
    - **会不会造出第四次「免费机制」：不会。** 本键**不产出任何状态**；新增的可乘之机是**开局重掷**，但它是 **reset 不是 accumulate**（重掷一百次，状态仍是 `new_game()` 的基线，净收益恒为 0），代价随时间严格变差（第 0 天重开代价 0，第 20 天重开代价是那 20 天），而且**这个动作今天已经存在**（菜单「新游戏」可无限按），只是期望收益恒为「同一场必败」。护栏门 `test_restarting_carries_nothing_across_runs`（拿一份第 30 天、有物品/已学功法/带 wanted/带伤的 state 走真实入口重开，结果须与从零 `new_game(k)` **深度逐位相等**）。
  - **D-18 出生格的那一次「到达」 + 匪患披露的分档判据（2026-07-26 —— 「纯信息、零经济」）**：
    - **`new_game()` 现在跑一次出生到达**（私有 `_arrive_at_start_tile`）。**病灶**：`new_game` 直接把 `data/tiles/*.json` 的 seed 内容装进 `world.tiles`，而磁盘上除清河镇外全是 `visibility: unknown` —— **出生格的邻居在第 0 天是「未知」，只因为 `new_game` 从没跑过一次「到达」**（只有 `move_to` 落位后才跑 `_arrival_visibility_deltas`）。玩家站在镇上明明看得见旁边那条竹林道，界面却说「未知」。**修法是复用既有的到达逻辑**（`_arrival_visibility_deltas(grid, WORLD_START_TILE)` → **`Reducer.apply`**，硬约束 #1），**不在 `new_game` 里另写一份可见度规则** —— 本仓已因「第二份真相源」翻过三次车（D3 的截图分叉 · D-5 的手搓 hp · D-16 的 harness 自实现循环）。**零 RNG、不推进天数、不碰 `run_seed`/`next_seed`**，只改 `world.tiles.*.visibility`。装配/Reducer 失败 → push_error 后**原样返回**（一份邻居仍是「未知」的新游戏仍完全可玩）。
      - **⚠ StateHash rebase**：每一份 skeleton state 的哈希都变了。**全仓冻结的 64-hex 只有三处**（`test_replay_harness.gd` core 合成 state · `test_save_manager.gd` + `data/saves/fixtures/save_v1*.json` 的 v1 fixture · `test_state_hash.gd`），**没有一处冻结 skeleton 当前 GameState 的哈希**（本棒复核过，同 D-17a 的记账）。**这是运气不是论证** —— 冻结点与 `new_game()` 的解耦没有任何门守着。
      - 门：`test_game_state.test_new_game_already_sees_what_the_town_can_see`（**变异钉①**，期望值由 `WorldGrid.neighbors` 现算，不抄 tile id 清单）· `test_the_spawn_arrival_is_the_same_arrival_move_to_runs`（**「复用」的结构证据**：新游戏的世界 == 磁盘 seed 世界跑一次 `_arrival_visibility_deltas` 的结果，逐位相同 → 改成手写字面量即红）· `test_the_spawn_arrival_changes_nothing_but_visibility`。
    - **匪患披露的三条判据（全部落在本类，屏不自己定阈值）**，值域是万分比（硬约束 #3）：
      - **`tile_ambush_bp(tile: WorldTileState) -> int`** = 这一格**真会不会打起来**的几率。**不是 `bandit_activity` 的别名**：`TravelResolver._maybe_roll_event` 的第一件事是「`encounter_tables` 为空则不掷」，故清河镇（`bandit_activity: 200`、**无遭遇表**）的实际遭遇率恒为 0，照搬那个 200 摆到按钮上 = journal `precisely-answering-the-wrong-question` 说的「精确地回答错问题」。**诚实记账**：这一行**复述**了 world_tile_lab 的规则（对方没有「这一格的遭遇几率」查询入口，加一个属对方契约扩张），故另有一道门拿 `TravelResolver` 的真实行为钉着它（`test_a_tile_with_no_encounter_table_never_ambushes_anyone`，20 条 seed 走清河镇零事件 **+ 同 20 条 seed 走竹林道必须真触发过** —— 后半句挡住「travel 根本不产事件」这个失败值）。
      - **`bandit_disclosure(visibility) -> BANDIT_HIDDEN|BANDIT_BAND|BANDIT_EXACT`**：`unknown` → 什么也看不出 / `rough` → 只给粗略档 / `known`·`insight` → 给准数。未知枚举按最保守的 `HIDDEN` 处理。**这是「探过的地方情报更好」第一次有玩法含义**（此前四档可见度只是四个中文词）。
      - **`bandit_band(bp) -> BANDIT_BAND_{NONE,SPARSE,COMMON,RAMPANT}`**：门限 `BANDIT_SPARSE_MAX_BP = 2000`（≤20%）/ `BANDIT_COMMON_MAX_BP = 5000`（≤50%），0 单独一档。**门限不是拍脑袋**：它把 5 个 seed tile 分成四档，且**玩家真站得到的那个分岔上两边不同档**（站在竹林道时破庙 2000=稀少 / 废弃镖局 2500=常有）—— 门限若被挪到把两者并成一档，「粗知」这一档就只剩装饰，门 `test_the_bands_actually_separate_the_two_roads_out_of_the_bamboo` 会红。
      - **`bandit_percent(bp) -> int`**：万分比 → 百分比，**非零一律向上取整**（整除会把 1..99bp 说成「0%」，而 0% 在本屏与「太平」同义 = 把「很小」说成「没有」）。
      - 中文在 `SkeletonBattleLog.BANDIT_BAND_TEXT` + `UI["bandit_hidden"]`/`UI["bandit_exact"]`（覆盖门 `test_bandit_band_text_covers_every_band`）。**枚举值是本 lab 的局部 UI 词汇，不进 `docs/ids_and_tags.md`**（同屏幕 id 的先例）。
    - **为什么这一整条是「纯信息、零经济」**：只把 GameState 里**已经存在**的两个数翻译成玩家读得懂的话 —— **不新增任何动作**（零新按钮/新信号/新 WorldDelta 通道）、**不改任何速率**（遭遇率、失血、掉落、天数一个字未动）。设计评议否掉的「退走通道」正是因为它有经济后果（实测退走 5.00 hp/天 > 干净分支 4.96 hp/天 = 第四次免费机制）；披露没有这一面。
  - **D-2 战果消费（2026-07-26 —— 「拖时间优于赶路」那条反向激励的第一副解药）**：`report["outcome"]`（combat `4b342cb` 交付的战果投影，此前 skeleton 侧**零消费**）落进 canonical state。**hp 落盘之后 hp 就是整局的有限预算**：搜刮要推进天数 → 推进天数要出行 → 出行会遭遇 → 遭遇扣血，磨时间第一次开始花钱。对应设计纪律：**给每条随时间变好的机制，配一条随时间变差的。**
    - **两个新持久面（存档形状变更 → `save_version` 3→4，见下「两个 version」）**：
      - **`player.hp_max`（int≥1，必填）**：hp **上限**。`new_game` 播 `PLAYER_SEED_STATS.hp`（120），**战后一律不写**。**⚠ 这是本 lab 最容易静默毁掉一切比值判断的地方**：combat 的 `BattleAssembler._unit_state`（`battle_assembler.gd:131`）把运行时 `hp_max` 设成 **`max(entry_hp, 1)`**，即**入场 hp 就是那一场的上限**。故 ① 只落 `stats.hp` 不另存上限 → 60/120 的角色下一场变成「满血、上限 60」，比值判断全错**且测试全绿**；② 把 `outcome.units[].hp_max` 写回本字段 → 上限随伤害逐场**棘轮下降**（同坑镜像）。**要落的是 `hp` 与 `hp_max` 两个字段，不是一个，且 hp_max 不由 outcome 提供。** 代价（诚实记账）：战斗**内部**的 hp_max 仍是入场 hp（combat 侧派生，skeleton 改不了）→ 带伤入场时场内治疗上限也随之变低；本字段管的是**持久层与 UI 的比值**，不是场内上限。
      - **`record`（顶层必填子树，本 lab 自有形状——不像 `wanted`/`inventory` 有对方 lab 可委托）**：`{wins, losses, loss_streak: int≥0, defeated: {敌方 character_id: int≥1}}`，播种器 `new_record()`，键集合权威 `RECORD_KEYS`（drift 门 `test_record_keys_match_new_record_shape`）。答两个问题：**「打赢过什么」= `defeated`**（`times_defeated(state, "npc.qinghe.boss_jingang") >= 1` = 这局打倒过金刚尊者）· **「连败几场」= `loss_streak`**。语义：`escape`（脱离胜利）与 `timeout`（打满回合）**两侧都不计**（既不是赢下这场也不是被打倒，塞进任一侧都会让读数说谎），但**都归零 `loss_streak`**（活着走出来就断了连败）；`defeated` 取自 `outcome.casualties.enemy`（**死亡的权威**——dot/反弹致死不发 death 事件，`kills` 只是「有归属」的子集）**不以整场胜负为门**（「被打倒的是谁」与「这场赢没赢」是正交两轴）。
    - **hp 的两个口径照 combat 留在 `battle_sim.gd:947` 的注释办**：落盘用 `maxi(hp, 0)`（`outcome` 的 hp **可以是负数**，overkill 不夹取）；「这场掉了多少血」直接读 `hp_lost`，**不自己减**。另夹一层 `hp_max` 上界，是防将来 combat 放开治疗上限的守卫，非当前可达路径。
    - **写回 `player.stats.hp` 安全的前提（已用测试钉死）**：`LtBuildAssembler.augment` 的 stat_mods 白名单 = `LtItemDef.STAT_MOD_KEYS` = **attack/defense/speed/evasion 四维，碰不到 hp/hp_max**（hp/qi 在 loot_lab 口径里是「资源」不是「属性」）→ 终局 hp = 基础 hp − 伤害、不含装备加成，写回不会把装备烘焙进持久层。门 `test_game_state.test_equipment_can_never_change_hp_so_writing_it_back_is_safe`——**一旦将来装备能加 max_hp，这条门会红着提醒去改 `_outcome_deltas`**。
    - **只写第一个玩家侧单位**（遍历序 = `outcome.units` 序 = setup 序，combat 保证确定性）：当前全部世界遭遇都是 1 名玩家单位 vs N 敌。
    - ~~**v1 刻意没有恢复通道**~~ —— **D-4a/D-4b 补上了，且是「有代价的」那一种**：loot_lab 出内核（`consume_effects` 上界 40 < 出生上限 120 = 一嗑回不满是 loader 硬约束；恢复品**不得进掉表 `guaranteed`**，`check_content` R9 强制），skeleton 出 UI 与回血 delta（本页「服药入口」条目）。**仍然不做的是「随天数自动回血」**——那会再造一条随时间变好的机制，正是 D-2 要修的病；恢复必须付出随时间变差的东西（物品/钱/天数）。世界屏的「重伤 / 力竭」两档提示保留（现在它们是**行动提示**而不只是讣告）。
  - **`heal_deltas(state, effects) -> Array`（D-4b，恢复通道的 skeleton 那一半）**：`LtItemDef.consume_effects` → 回血那条 WorldDelta（`player.stats.hp`，`op:set`，值 = **`clampi(hp + effects.hp, 0, player_hp_max(state))`**）。`[]` = 不该改 hp（无 hp 效果 / 已满血 / 夹回原值）。**不 mutate 入参、零 RNG、不推进日**。
    - **为什么这条 delta 落在 skeleton 而不是 loot_lab**（层次纪律，硬约束 ⑤，loot_lab CONTRACT/STATUS 已定案）：落点 `player.stats.hp` 与上限 `player.hp_max` 都是本类的字段。`LtLootLedger.consume` 只产「`owned` −1」，效果数据由 `consume_effects` 承载，**消费方读它自己补这一条**。
    - **⚠ 上界夹取是 load-bearing 的，不是防御性写法**：`is_valid` **不校验 hp ≤ hp_max**（hp 只是 stats 里一个整数），世界屏会照实显示「气血 149/120」，`is_wounded` 的万分比比较从此永远为假，而超额血会**存进档、跨场累积** —— 又一条「每一层都接受它、没有一环表态」的静默失效走廊。门（变异钉①）`test_game_state.test_heal_is_clamped_to_hp_max` + e2e `test_skeleton_main.test_consuming_at_one_hp_below_full_cannot_overheal`。
    - **只认 `hp` 一维**（`LtItemDef.CONSUME_EFFECT_KEYS` v1 只有它）；对方加维度时这里读不到新键 = 那一维静默无效果，**不是**产出错状态，故不做版本/未知键 fail-loud（判据同 `_outcome_deltas` 的「哪些键刻意不守」）。
  - **只读查询（D-2）**：`player_hp(state)` · `player_hp_max(state)`（**缺失退回出生值而不是退回 `stats.hp`**——退回 stats.hp 恰恰复刻上面那个坑）· `is_wounded(state)`（`hp*10000 <= hp_max*LOW_HP_BP`，**整数比较不做除法**，硬约束 #3）· `battle_record(state)` · `loss_streak(state)` · `times_defeated(state, character_id)` · **`battles_fought(state)`（P2，2026-07-31）**。全部「查询宽松、形状把关在 `is_valid`」。**`battles_fought` 为什么值得单独有个访问器**：它是全 state 里唯一与「这个玩家动没动过手」严格同步的计数 —— `defeated` 只记「打倒过谁」、`wins`/`losses` 漏掉脱离与打满回合，三者都答不了那个问题。世界屏那一格回顾式战绩靠它区分**两种零**（「一场没打过」vs「打过、这一格一个没放倒」），把两种零说成同一句 = 屏把「你还没开始」和「你打不过」说成同一件事。
  - **`can_act(state) -> bool`（D-13，2026-07-26 —— 杀掉「HP=0 免费吸收态」）**：`player_hp(state) >= MIN_ACTION_HP`（=1）。**这不是提示文案，是「消耗世界资源的动作」的前置**，全 lab 七个消费点共用它一个判据（同 `can_scavenge`/`can_fight_boss`/`is_pursuit_enc` 的「一个判据多处用」纪律）：**结算层四道**（`move_to` / `scavenge` / `SkeletonMain._on_crime_requested` / `SkeletonMain._enter_world_battle`）+ **UI 四组按钮的 `disabled`**（世界屏移动 / 搜刮 / 作恶 / 强敌）。
    - **病灶（外部对抗评审打穿的 D 组招牌主张）**：D-2 起战果落盘的 hp 下界是 **0**（`_outcome_deltas` 的 `maxi(hp, 0)`），而 `move_to`/`can_scavenge`/`scavenge` 函数体内**零 hp 判据**、世界屏邻接按钮**无条件生成**、全 lab 唯一与 hp 相关的门是「**满血**时禁用服药按钮」（方向正好相反）。于是 hp 归 0 之后**再也扣不动**：玩家进入**永久免费的生产态**（保持 0 血、不服药、来回刷两格，每 3 天净得 4 件物品而 HP 收支恒为 0）。**把遭遇率调到 40%/80%/100% 都治不了** —— 已经没有可扣的血了。「hp 是整局的有限预算」实际是「最多先付一次 hp_max，之后全免费」。更刺的一条：旧 UI 文案「力竭，再战必败」恰恰在告诉玩家「在这儿刷是安全的」。
    - **本条刻意是「答案无关」的**：「hp 归 0 之后该发生什么」（死亡重开 / 被擒送医 / 强制休养）仍是**阻塞性的用户决策**（见 STATUS），但**无论定成哪一个，「0 血还能自由行动」都是错的** —— 故先把行动挡住，不等那个决策。
    - **X6 一行未改本条**：`can_act` / `MIN_ACTION_HP` / 四道结算闸 / 四组按钮 `disabled` 全部原样。X6 加的是「归零**之后**多一条明码标价的出路」，不是放松这道闸；折损到底之后玩家**落回本条描述的那个终局态**，一字不差。
    - **挡什么 / 放什么（判据：这个动作会不会消耗世界资源）**：**挡** = 出行（推进天数，而天数是搜刮冷却/通缉衰减/资源恢复三条「随天数变好」机制的计时器）· 搜刮（生产循环的产出端）· 作恶（抬 wanted/bounty/law_heat = 改世界）· 迎战（0 血入场时 `BattleAssembler._unit_state` 给 hp 0 / hp_max 1，开局即死 —— 一按必输的按钮不是难度设计）。**放** = 服药（**唯一出路，挡了就是真死锁**）· 配上/卸下 · 参悟 · 改练 · 返回/查看（四者只动随身之物，对世界零影响、不推进日、不掷 RNG）。门 `test_skeleton_main.test_being_spent_never_blocks_the_way_out` 正着钉住「放」的那一半。
    - **两层都要，不是冗余**：UI 层是玩家**看得见规则**（按钮 disabled 但**仍在**，同未解锁 build 的处理——路不能凭空消失）；结算层是**规则真的成立**（信号绕得过 disabled，且「只做 UI」= 又一个靠调用方守纪律的洞）。变异钉分别是 `test_a_spent_player_can_neither_travel_nor_scavenge`（去掉任一层都红）与 `test_game_state.test_move_to_refuses_a_spent_player` / `test_scavenge_refuses_a_spent_player`。
  - **气血归零的最小可逆占位语义 —— 「勉强起身」（X6，2026-07-29；第五轮评审 §④ 解除阻塞）**：新增 **`COLLAPSE_HP_MAX_COST: int = 24`** · **`COLLAPSE_HP_MAX_FLOOR: int = 24`** 两个常量 + **`can_rally(state) -> bool`** · **`rallies_left(state) -> int`** · **`hp_max_scar(state) -> int`** · **`rally(state) -> Dictionary`** 四个 static 函数。
    - **判据换了，是评审换的**：旧的「主动把血打空**永远**不划算」被判**过强而且不一定对**（它要求机制不存在可利用边界，而不是要求它总体不成为优势策略）。**现行判据**：不得让「主动归零」成为**低成本、可重复、且支配正常恢复与补给**的最优策略。
    - **落的是占位不是答案**：A（死亡重开）/ B（被擒送医）/ C（强制休养）仍是 STATUS 顶部那张表里**待用户拍板**的决策。本层只落四条：① 归零后**退出当前遭遇**（**本仓已结构性成立、零代码**——一场战斗 = `battle_context` 里唯一那次 resolve，屏只播放、打完按「返回」回世界屏，skeleton 没有「留在遭遇里」这个状态）② 扣一个**明确的**成本 ③ 恢复到**最低可行动**状态（`MIN_ACTION_HP`）④ **重复归零不得有净收益**。叙事包装留给后续。
    - **`rally(state)`**：`not can_act` 且 `hp_max − COST ≥ FLOOR` 时，**同一批** `Reducer.apply` 两条 delta —— `player.hp_max` op:set 为 `hp_max − COST` + `player.stats.hp` op:set 为 `MIN_ACTION_HP`（硬约束 #1）。**两条必须同批**（同 `consume_deltas` 那条纪律，理由一模一样）：`Reducer.apply` 的原子性按批，拆开就多出「上限扣了人没起来」与「人起来了没付钱」两个**看着完全合法**的半成功状态，后者正是本棒变异钉要抓的那件事。**两道闸都在**（信号绕得过 disabled）：还站得起来 → fail-loud 停在原状态（放行 = 一颗谁都能按的自伤按钮）；上限已折到底 → fail-loud 停在原状态（放行 = **无限次**的第二条命）。**存档形状零变更**（只写两个早就存在的字段）→ **无迁移、无 `save_version` bump**。
    - **成本为什么是「气血上限」**：**天数 ✗** —— `wanted` 衰减 / `resource_pools` 恢复 / 搜刮冷却**三条都随天数变好**，推进天数是**负代价**（P1 已踩过一次），ROADMAP 那条贯穿纪律直接判它出局，也正是候选 C 被评为「最危险」的理由；**物品/金钱 ✗** —— 它们是**越穷越便宜**的价目表（空行囊时代价恰好为 0，而归零正是穷人才做的事），设计评议早把这条诊断写进 STATUS（「败北的价码是一张越穷折扣越大的价目表」），拿它们收费等于在最需要收费的那一档免单；且本项目**没有**金钱字段；**气血上限 ✓** —— 人人都有、永远收得到，**越穷相对越贵**（同样 24 点对 120 上限是 20%、对 48 是 50%，恰好把那张价目表反过来），**只降不升**（全项目无成长通道抬它），且**玩家早就在看它**（世界屏「气血 h/m」的分母）。
    - **为什么它不支配正常补给**：起身只把 hp 抬到 **1**，而金创药 +10 / 回魄丹 +30 且**不动上限** → 有药时喝药在每一个维度上严格更好。门（差值形式、比两个维度）`test_game_state.test_standing_up_never_beats_actually_drinking_a_potion`。
    - **`PLAYER_HP_MAX_KEY` 的不变量因此收紧了口径**（原文是「战后一律不写」）：现在是 **本字段只减不增，且只有 `rally` 一条减路**。**它不属于 D-2 那条棘轮警告要防的一类**，判据是「这个数从哪来」——警告防的是**从战斗产物读回来**的 hp_max（恒等于入场 hp → 随伤害每场棘轮下降），而 `rally` 写的是**本 lab 自定的常量减法**、与战斗输出无关、只在玩家按下按钮时发生。`advance_after_battle`/`_outcome_deltas` 至今一个字都不写它，正反两条门钉着（`test_persisted_hp_max_does_not_follow_the_wound` / `test_the_scar_and_the_stand_up_land_together_and_nowhere_else`）。
    - **`COLLAPSE_HP_MAX_FLOOR = 24` 的依据是实测的**（一次性探针，走运行时同一条路 `world_battle_setup` → `battle_context`，每格 200 个战斗种子、零策略参与，同 X4 §二 B1 的做法；探针跑完即删、读数抄进 `game_state.gd` 该常量的注释）：**入场上限 24 时破庙拾荒客仍是 189/200 = 94.5% 打赢且活着走出来**（平均终局气血 21.7/24），而它恰是 X4 点名的**唯一安全练级点**、且就在破庙——秘籍掉表与 boss 的同一格。故「折到底」是**残废但还能动**，不是「死局换个名字」（后者正是 D-13 改掉「（力竭，再战必败）」那句话的原因）。**把下限抬高几乎买不到可玩性**：24 → 48 只把竹林道埋伏从 5.5% 抬到 11.5%——真正卡住可玩性的是内容按满血 120 标定的杀伤曲线，不在本 lab（记 STATUS）；既然抬高换不来可玩性，就选让玩家**多几次可数的机会**的那一档（4 次 vs 3 次）。
    - **折到底之后再归零，边界是明确定义的**（不落在未定义状态）：`can_rally` 转 false → 按钮**仍在但 disabled** 且改口 `UI["rally_floored"]`（「起不来了（气血上限已折损到底）」）→ 玩家落回 **D-13 那个一字未改的力竭态**：**有药** → `UI["hp_spent"]`「服药方可再行」，这一局没有结束（说成死局就是假话）；**无药** → `UI["hp_dead_end"]`「此局已成死局，只能重开一局」+ `%Back` 换成 `UI["back_dead_end"]` 指出重开的入口在菜单。**再按一次的成本不是 0，而是根本按不动**（结算层 fail-loud、state 一位不动）。门 `test_world_screen.test_the_rally_button_stays_visible_but_dead_once_the_cap_hits_the_floor`（含「有药那一档不许说死局」的反向对照）。
    - **可逆性 —— 拍板 A/B/C 时要替换的就是这一组**：`COLLAPSE_HP_MAX_COST` / `COLLAPSE_HP_MAX_FLOOR` 两个常量 · `SkeletonGameState.rally` · `SkeletonMain._on_rally_requested` · `SkeletonScreen.rally_requested` · 世界屏 `%Rally` 那一颗按钮与 `UI["rally_*"]` 两句文案。**A** = `rally` 换成「结束本局」（删档/封档）+ 按钮改「重开一局」；**B** = 换成 `ClLawSim` 的被擒结算 + 推进天数 + 醒来 hp 下限；**C** = 换成「休养 N 天」，**但那会重新引入「随天数变好」**，届时 `test_standing_up_does_not_advance_a_single_day` 会红着提醒——替换要走正门，不是绕过去。
    - 🔴 **Y3（2026-07-30）在这一层之外补了一条 delta，把「谷底的败仗」也接上了同一个价签 —— 见下一个条目「谷底的败仗不再免费」。** 本条目描述的四条语义、两个常量、四个 static 函数**一个字未改**；变的是「被打倒」这件事本身从此可能带一笔折损，于是 `PLAYER_HP_MAX_KEY` 的减路从 1 条变成 2 条，替换点也多一项。
    - **出口判据（本层唯一）**：`test_game_state.test_repeatedly_zeroing_out_is_strictly_worse_than_never_zeroing_out` —— **差值形式**（归零 N 次 vs 一次不归零，在 `player_hp_max` 上严格更差；差值形式天然把 no-op 排除在外，而任何「小于某上界」的阈值断言在两者相等时照样成立）+ **成本随次数累积**（3 次严格差于 1 次，挡住「只收第一次的钱」）+ **收益真的存在**（起身确实把「不能行动」换回「能行动」，否则「有净收益」无从谈起）。
  - **谷底的败仗不再免费（Y3，2026-07-30 —— 「败北的价码是一张越穷折扣越大的价目表」那条诊断的下界）**：新增 **`collapse_bruise(hp_lost, hp_max) -> int`** · **`bruise_if_knocked_out_now(state) -> int`** 两个 static 查询 + `_outcome_deltas` 里**一条**条件 delta。文案新增 `SkeletonBattleLog.UI["vitals_next_defeat"]`（`" · 再败必添旧伤 %d"`）。**存档形状零变更**（只写早就存在的 `player.hp_max`）→ **无迁移、无 `save_version` bump**。
    - **病灶（Y2 交回，不依赖任何策略的规则事实）**：三条既有规则叠在一起 —— ① 战果落盘的 hp 下界是 **0**（`clampi(hp, 0, hp_max)`）② `MIN_ACTION_HP` = **1** ③ `rally` 把玩家放到**恰好** `MIN_ACTION_HP`。于是**在 1 点血上输掉任何一场仗的实际代价恒为 1 点血**，与那一场打得多惨完全无关；而 `rally` 把玩家放的正是这一格。**一场败仗的代价可以低于一次起身的代价**，谷底成了全游戏最便宜的地方。
    - **规则**：`collapse_bruise(hp_lost, hp_max) = clampi(COLLAPSE_HP_MAX_COST − hp_lost, 0, hp_max − COLLAPSE_HP_MAX_FLOOR)`，只在**玩家被打倒**（`outcome` 玩家单位 `hp ≤ 0`）时施加。一句话：**一场败仗的总代价不得低于一次起身的价钱；血扣不够的那部分，落成旧伤。**
    - **它为什么不动「你还能倒下 4 次」那个小整数**（X6 的设计好处，Y3 不许违反）：`hp_lost ≥ COLLAPSE_HP_MAX_COST` 时折损**恰为 0** → 只要玩家是在 **≥24 点血**上被打倒的，本条完全不发生，折损序列仍是 120→96→72→48→24。被收钱的只有「已经站不住了还硬撑」这一种打法。门 `test_game_state.test_a_defeat_above_the_price_of_standing_up_leaves_the_countable_four_untouched`（实测变异②「不管掉多少血一律收满」→ `ARRAY([72,24,24,24]) != ARRAY([96,72,48,24])` 当场红）。
    - **overkill 刻意不计入**（`hp_lost` 是 combat 已夹取的量）：计入它代价就无界——一场黑风寨巡逻队能把上限直接打到底，「还能倒下几次」从小整数变成一条谁也说不清的曲线，正是 `COLLAPSE_HP_MAX_FLOOR` 那段注释判出局的形状。同理**否掉的另两个候选**：`rally` 落点改成 `MIN_ACTION_HP + k`（农场每圈仍是「付 24 换回能行动」、圈数仍 4、产出仍 3 件 —— 只改数字不改经济）· 把折损搬到「被打倒」那一刻并让起身免费（账面完全等价，只是换了个收费窗口 —— **改名不是修复**）。
    - **`hp_lost` 从「刻意不守」升级为「必守」**（`_outcome_deltas` 守卫表同步）：本条一旦读它，缺失就不再是「少读一个没用的字段」，而是**静默按 `hp_lost = 0` 收满一份折损**——每一场败仗都白扣 24 点而 `is_valid` 全部接受。故缺失/非 TYPE_INT → push_error + 整批不施加。门 `test_a_defeat_whose_hp_lost_is_unreadable_is_fail_loud`。
    - **`PLAYER_HP_MAX_KEY` 的不变量再收紧一次（第二次）**：不再是「只有 `rally` 一条减路」，而是 **只减不增；每一条减路都必须是「本 lab 常量与 `outcome` 里已夹取过的量」之间的算术，永远不许把 `outcome.units[].hp_max` 读回来**。前半句挡成长/回血通道偷偷抬它，后半句挡 D-2 那条棘轮——而棘轮才是那段警告真正要防的东西。今天两条减路：`rally` · `_outcome_deltas` ①b，**两条都夹在 `COLLAPSE_HP_MAX_FLOOR` 上**（门 `test_the_bruise_never_pushes_the_cap_below_the_floor`，含「离下限只剩 2 点时只折得动 2 点」的半格边界）。
    - **预警是这条机制的必要配件，不是装饰**（X3 的原则：**屏负责让玩家知道代价，不负责替他决定**）：Y3 之前一场败仗对上限的影响恒为 0，玩家不需要提前知道任何事；之后，**带着不足一次起身价钱的血出门**多了一笔事前看不见的钱。故世界屏气血行在**玩家还站得住且 `bruise_if_knocked_out_now > 0`** 时挂一句「· 再败必添旧伤 N」。**出行按钮一颗都没有被 disabled**（明知要落旧伤也可能该拼那一趟）。它同时填掉 STATUS 0-X6 第 2 条记的「没有预警」那个缺口，且填的正是那条建议的最省形状：**塞进既有那一行、零新节点**（`%Box` 子节点仍 22）。数与判据一律去问 `SkeletonGameState`，屏不复述那条算术（同 X3 `_heal_waste` 那条纪律）；门 `test_world_screen.test_the_warned_number_is_exactly_what_the_defeat_really_costs` 是**差值形式**：事先报的数必须恰好等于事后真掉的数。
    - **对 X6 替换点的影响（拍板 A/B/C 时一起改，别绕过去）**：替换点集合**多一项** —— `_outcome_deltas` 的这条 delta 与 X6 那一组**同生共死**（候选 A 删掉整层缓冲时本条也要删：没有 `rally` 就没有「起身的价钱」可以对齐），以及 `collapse_bruise`/`bruise_if_knocked_out_now` 两个查询与 `UI["vitals_next_defeat"]` 那一句。
    - **出口判据（差值形式）**：`test_game_state.test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp` —— 同一个遭遇、同一颗战斗种子、同样输 N 场、同样起身 N 次，只差入场气血；玩家看得见的量 = **旧伤**。**变异钉（删掉本条 delta）实测 2147/2151，红字原文**：「输掉战斗现在是免费的：在最低可行动血量（1）上反复输掉战斗，玩家看得见的「旧伤」与正常打**一样多**（都是 48）」。
    - 🔴 **Y4（2026-07-30）改了本条那个式子的形状 —— `collapse_bruise` 从「收差额」变成「收整份」，见下一个条目。** 本条的**规则原文**（`hp_lost + 折损 ≥ COLLAPSE_HP_MAX_COST`，只在被打倒时施加，overkill 不计入）**一字未撤，而且更贵**；变的只是「不足的那部分」从 1~23 点的零头改成一整次起身的价钱。第 156 行那个 `clampi` 式子**已作废**，原文保留存证。
    - **⚠️ 诚实记账：本条不是「堵住一个已被证明占优的漏洞」。** Y3 的 A 段实测（`reports/y3_cheapest_tier_is_not_dominant.md`）**否掉了 Y2 那个「支配」的读法**：一条把永久上限排在「rollout 推进了几天」之前的前瞻策略，在同一段 29 条 run seed 上把 `free_production` 从 20/29 打到 **3/29**、上限折损合计从 2664 打到 **192**，而行囊件数**反而更高**。故本条的正当性**不是**「它占优」，而是**那条规则本身是反向的**（同一场仗、入场 1 点血 `hp_lost` = 1，入场 120 点 `hp_lost` = 120 —— 政策无关的实测），而 ROADMAP 那条贯穿纪律说反向激励要在被利用之前修掉。**若用户不接受这条正当性，本条是一次两处回退**（`_outcome_deltas` 的那段 delta + 世界屏那一句预警），回退点上面已逐一点名。
  - **折损按「一次起身」这个面额收，不收零头（Y4，2026-07-30 —— 第六轮外部评审 §「它从这条错前提里顺手推出一个我们没发现的 bug」）**：`collapse_bruise` 换式 + 新增 **`rallies_for_cap(hp_max) -> int`** · **`rallies_lost_if_knocked_out_now(state) -> int`** 两个 static 查询 + 文案新增 `SkeletonBattleLog.UI["vitals_next_defeat_rally"]`（`" · 再败必添旧伤 %d（少一次起身）"`）。**零新常量、零新状态、零新节点、零新信号；存档形状零变更 → 无迁移、无 `save_version` bump**（`is_valid` 对 `hp_max` 的要求仍只是 int ≥1，老档带着 Y3 产的非刻度上限照常读得回来）。
    - **病灶（评审原话：「双重收费 / 选项价值削弱」）**：Y3 收的是**差额**（`COST − hp_lost` ∈ [1,23]），而它消费掉的东西是**整整一次起身** —— `rallies_left` 是 `(hp_max − FLOOR) / COST` 的**下取整**。两个数在 `room` 不是 24 的倍数的那一段上**不再互相整除**，于是同一条式子在两头都错：
      - **收得不够**：上限 120、气血 20 的玩家被打倒，只付 **4** 点，而 `120 → 116` 让 `rallies_left` 从 **4 掉到 3` —— 4 点买走了一整次起身；
      - **收了钱不给货**：上限 48、气血 1 的玩家（屏上「尚可起身 1 次」）被打倒，付 **23** 点，`48 → 25`，`rallies_left` 从 **1 掉到 0` —— 那 23 点**什么也没换到**（一次要 24 点），而剩下的 1 点上限在**每一个**判据上都与 24 相同（`can_rally` 均假 · `rallies_left` 均 0 · 力竭文案同一档）= 纯损失。**破坏路径不在起身那一侧，玩家在屏上预测不到**：他看到的两个数（「尚可起身 1 次」/「再败必添旧伤 23」）各自都对，没有任何一处告诉他那个 1 会归零。**X6 那句「你还能倒下几次是玩家心算得出的小整数」在这一段上不成立。**
    - **规则（本条唯一权威，第 156 行那个式子作废）**：`collapse_bruise(hp_lost, hp_max) = 0 if hp_lost ≥ COLLAPSE_HP_MAX_COST else mini(COLLAPSE_HP_MAX_COST, hp_max − COLLAPSE_HP_MAX_FLOOR)`。一句话：**一场把你打倒的败仗，代价恰好是一次起身 —— 血扣够 24 点就算付清，扣不够就用一次起身付。**
    - **由此得到的不变量（本 lab 从此的一条恒等式）**：**`player.hp_max ≡ COLLAPSE_HP_MAX_FLOOR (mod COLLAPSE_HP_MAX_COST)`** —— 永久气血上限只按「一次起身」这个**面额**变动。出生值 `PLAYER_SEED_STATS.hp = FLOOR + 4 × COST = 120` 播下它；两条减路各自保持它（`rally` 减一整份；本条收一整份，或恰好把上限推到下限）。**它值钱在哪**：世界屏印的分母 `气血 h/m` 里的 `m` **本身就是刻度**，`(m − 24) / 24` 是玩家一眼可读的小整数；上限的每一次变动都恰好等于 **±整数次起身**，不存在「付了钱次数没动」或「次数动了没收够钱」。
    - **它满足 Y3 的规则原文、而且更贵**：`hp_lost + 折损 ≥ COST` 照旧成立（差额 1~23 → 整份 24）。「入场 1 点血 `hp_lost=1`、入场 120 点 `hp_lost=120`」那条反向价目表照旧被压住。**这不是把 Y3 撤掉，是把 Y3 收的那笔钱补足到它实际卖出去的东西。** Y3 的出口判据 `test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp` 在本条之下**照常绿**（两轮之后旧伤 96 vs 48，差额比 Y3 原式更大）。
    - **「你还能倒下 4 次」那个小整数一位没动，而且这句话变强了**：`hp_lost ≥ COST` → 折损恰 0，序列仍是 120→96→72→48→24；**Y4 之后连「离开这个序列」都不可能发生**（可达集闭包实测 = `[24, 48, 72, 96, 120]`，5 个值）。
    - **两条被否掉的替代（都试着让屏上那个数在败仗前后完全不动，都不成立）**：① **让折损给下一次起身当预付款**（起身改收「补齐到下一个刻度」）—— 那样「倒下 + 起身」一圈的永久代价恒为 24，与在满血上倒下**完全一样贵**，Y2 那条农场循环原样复活，Y3 的出口判据当场红（实算：两条路径旧伤都变 48）。**那是把 Y3 撤掉，不是修它。** ② **`rallies_left` 改上取整 + 起身收 `mini(COST, room)`** —— 零头不再浪费，但起身从此有两个价钱，且「这一败会不会吃掉一次起身」取决于余数落在刻度哪一侧（上限 120 时第一次谷底败仗不吃、第二次吃），**比现在更不可预测**。
    - **⚠️ 诚实记账：这一条真的更贵，台阶在 `hp_lost` 的 23/24 之间。** Y3 对 `hp_lost = 23` 的败仗收 1 点，Y4 收 24 点。**这是有意的**：台阶的位置就是「一次起身的价钱」，而屏上那句「再败必添旧伤」恰好在 `hp < 24` 时开始挂 —— 玩家看得见这条线在哪，线的两侧各只有一个结果（不折 / 折一次）。**一条看得见的硬线，好过一条 1~23 点连续滑动、却在暗处按整次起身扣货的斜坡。** 副作用方向（未跑扫描，照实标为未测）：常年薄血硬走的打法（`boss_rush`/`greedy_near`）会更快折到底；会管药的打法（`observable_greedy`）几乎碰不到这一条（它极少在 24 点血以下被打倒）。
    - **预警随之升一级（`vitals_next_defeat_rally`）**：Y4 让「这一败会不会吃掉一次起身」在算术上有了确定答案，但**「成立」不等于「读得出来」** —— 要读出来玩家得先知道下限 24、单价 24，再做一次除法。故世界屏那一句把代价换算成**次**：`· 再败必添旧伤 24（少一次起身）`。**次数同样去问 `SkeletonGameState`**（`rallies_lost_if_knocked_out_now`，恒为 0 或 1），屏一次除法都不做。**只在那个次数真是 1 时用本句**，否则退回裸句 —— 老档的非刻度上限那一档说「少一次起身」是**假话**（门里有这一向对照）。
    - **出口判据（差值形式，分母写全套）**：`test_game_state.test_the_screen_count_survives_the_defeat_it_warns_about` —— `hp_max` 取遍 `[24,120]` 的**每一个**整数（97 个）× 入场气血取遍 `[1, COST+1]`（`hp_lost` 只在这一段改变折损），共 **2424 格**，每格都走真的战果落盘（`advance_after_battle` → `Reducer.apply`）。四段：① 屏上的 `rallies_left` == 连按起身真按得动的次数；② 刻度上的上限：`(败前 N − 败后 N) × COST == 屏事先报的旧伤点数`；③ 折损不许把刻度上的上限变成非刻度的；④ 老档零头那一步清掉的恰好是那个零头。配套 `test_the_cap_only_ever_moves_in_whole_stand_ups` 是不变量的**闭包形式**（机械枚举两条减路 × 全部 `hp_lost` 的可达集）。
    - **变异钉（全套分母）**：**变异 A（`collapse_bruise` 换回 Y3 的 `clampi(COST − hp_lost, 0, room)`）→ 2151/2153**，两条 Y4 门同时红，红字原文：「**屏上说还能起身 N 次，实际起不来** …… 最刺眼的一格是「上限 48 · 气血 1」：屏上写着「尚可起身 1 次」，他输一场付掉 23 点上限，然后**一次也起不来了**」，闭包那条打印出可达集从 5 个值炸成 97 个。**变异 B（去掉预警的换算那一半）→ 2151/2153**（`test_the_vitals_line_warns_that_the_next_defeat_will_leave_a_bruise` / `test_the_warned_number_is_exactly_what_the_defeat_really_costs`）。⚠️ **变异 A 之下，Y3/X6 的既有门一条都不红** —— 本 bug 在 Y4 之前**整套 2151 条测试对它完全无感**，这正是它活过三轮评审的原因。
    - **对 X6 替换点的影响**：替换点集合再多两项 —— `rallies_for_cap` / `rallies_lost_if_knocked_out_now` 两个查询与 `UI["vitals_next_defeat_rally"]` 那一句（与 Y3 那条 delta 同生共死）。
  - **`load_crime_defs() -> {crime_id: ClCrimeDef}`（玩家犯案入口，2026-07-25）**：加载 crime_law_lab `data/crimes/*.json`（文件名字典序确定性 + `ClCrimeDef.from_json_string`，同 `_seed_world_tiles` 惯例：单文件失败 push_error 跳过、目录打不开 push_error 返回空 dict）。Main `_ready` 调用一次、持有结果作 `ClCrimeLedger.commit` 查表权威 + 世界屏「作恶」按钮来源。读对方 `data/` 是公共面消费（同 `_seed_world_tiles` 读 world_tile_lab tiles），非跨 lab 类引用逻辑。
  - **WT7a 世界扩展**：`new_game()` 额外播种 `current_day:0`、`player_tile:WORLD_START_TILE`("tile.qinghe.town")、`world.tiles` = 装配自 world_tile_lab 清河县 5-tile seed 内容的 `to_dict()` 全量（同 `world_sim_runner._build_initial_state` 惯例：不可变/可变字段一并落 GameState，首版从简，见 world_tile_lab CONTRACT「GameState 落点」）。`assemble_world_grid(state) -> WorldGrid`（`state.world.tiles` 反归一化装配，world_screen 与 `move_to` 共用，避免各自重复一遍装配逻辑；失败 push_error 返回 null）· `find_tile(grid, tile_id) -> WorldTileState`（`WorldGrid` 本身只按坐标查询，这里补 id 直查，线性扫描，5 tile 规模足够）· `move_to(state, to_tile_id, rng) -> {state:Dictionary, encounter:String}`（**移动结算的唯一入口**：`TravelResolver.travel` 消费 world 流算出 `days_elapsed` **+ 出行遭遇 events**；逐日 `WorldTick.day_tick` 推进世界 **+ `ClLawSim.day_tick`（CL7b：WorldTick 施加后每天跑一次，读推进后的 current_day，wanted.* 通缉热度衰减，零 RNG）**；落位 `player_tile`；到达 tile 提升到 `known`、其邻居提升到 `rough`（`WorldGrid.promote_visibility` 单调不降语义）；**落位后一次 `ClLawSim.roll_pursuit`（CL7b：读到达 tile law_heat + 衰减后 wanted_tier 掷 `crime` 流判追捕，触发则追捕 `enc.*` 覆盖出行遭遇=追捕优先；清白玩家 chance≤0 不实例化 crime 流、`null` 降级为无追捕不 bail 移动）**；**全部经 `Reducer.apply`**。**WT7b 起返回 `{state, encounter}`**（WT7a 返回裸 state、丢弃 events）——`encounter` = 途中**第一个**触发的 `enc.*` id 或 `""`；世界状态（天数/law_heat/落位/可见度）**无论是否触发遭遇都完整推进**（= 战斗前世界已推进、战斗不改它、战斗后仍保持，BACKLOG WT7b 验收落点）。**本函数不装配战斗、不路由战斗屏**——`enc.*`→EncounterSetup 归 `SkeletonWorldEncounter`、路由归 Main。失败（网格装配失败/出行不可达/day_tick 结构非法/reducer 拒绝）→ push_error 返回 `{state: state.duplicate(true), encounter: ""}`，同 `advance_after_battle` 的「不吞不编」纪律）。**D-13 起本函数的第一件事是力竭前置**（`can_act` 不成立 → push_error + 原样返回 + 空 encounter）：位置在 `snapshot_cursors` **之前**（此刻 rng 一个字都没消费，无需 `_move_bail` 的回滚），门 `test_game_state.test_move_to_refuses_a_spent_player` 连「游标零漂移」一起钉。
  - **L9a loot 接入（2026-07-25）**：GameState 顶层新增**两个必填子树**——`inventory`（= `LtInventory.new_empty()` 形状 `{owned, equipped, learned_skills}`，形状权威在 loot_lab，`is_valid` 委托 `LtInventory.is_valid`，落点由 loot_lab CONTRACT 决策 #3 指定）与 `scavenged`（`{tile_id: 最后一次搜刮的日子 int≥0}`，**搜刮冷却台账**，本类拥有）。键名常量 `INVENTORY_KEY`/`SCAVENGED_KEY`。
    - **`load_item_defs() -> {item_id: LtItemDef}` / `load_loot_tables() -> {loot_id: LtLootTableDef}`**：照 `load_crime_defs` 逐行同构（文件名字典序确定性 / 单文件失败 push_error 跳过 / **重复 id 不 last-write-wins** / 目录打不开返回空 dict 降级）。四个 def 目录加载器共用私有 `_json_files(dir, who)`。**loader 落在 skeleton 而非新造 `LtLootCatalog`**：既有三个先例同形（tiles/crimes/encounters），且新造 loot_lab public 类型会触硬约束 #5 要改 `loot_lab/CONTRACT.md`（归 S2 且该 lab 正被 L7 持有）。代价 = L8 harness 将来要同一逻辑时会重写一遍；届时若上收 loot_lab，本函数原样搬即可。
    - **`tile_loot_table_id(state, tile_id) -> String`**：tile 挂的 `loot_tables[0]`（v1 取首张——清河县 5 个 seed tile 各恰挂一张；多表选择规则收在本函数内，调用方不必改）；无掉表/tile 查不到/装配失败 → `""`（不报错，同 `find_tile` 的查询宽松纪律）。
    - **`can_scavenge(state, tile_id) -> bool`**：~~冷却判据 = 台账里该 tile 的「最后搜刮日」`!=` 当前日。~~ **V-1b（2026-07-31）起改为 `当前日 >= scavenge_ready_day(state, tile_id)`**（下一条）。**不判该 tile 有无掉表**（正交条件，由调用方合取——世界屏据此分别显示「此地无可搜之物」与「此地已搜过（第 N 天可再搜）」）。
    - 🔴 **`scavenge_cooldown_days(day) -> int` / `scavenge_ready_day(state, tile_id) -> int`（V-1b，2026-07-31 —— 「天数」那一轴上的第一条「随天数变差」）**：`cooldown = SCAVENGE_COOLDOWN_BASE_DAYS(=1) + day / SCAVENGE_COOLDOWN_GROWTH_DAYS(=4)`（整数除，单调不减，**不封顶**）；`ready = 上次搜这一格的日子 + cooldown(上次那一天)`。**冷却长度按「上次搜的那一天」算而不是按「今天」算** —— 否则那个期限会自己往后跑，而这一格的全部意义就是它是个期限（门 `test_v1b_the_promised_day_does_not_drift`）。台账无该键 / 台账形状坏 / 台账里是未来日（坏档）→ 返回当前日（此刻就能搜；最后一条正是原 `!=` 判据守住的「不永久锁死这一格」）。
      - **它对位的是哪一条「变好」**：⑤ 搜刮冷却重置（「不是今天就能再搜」= 每多熬一天白送一次搜刮）。W-1 的全量点数发现 `current_day` 的消费点里**三条随天数变好、零条随天数变坏**，ROADMAP 那条贯穿纪律在天数轴上一条都没落地（此前三次落地 P1/D-13/X6 **全在 hp 那一轴**）。V-1b §A 实测：`observable_greedy` 60 天里的动作是 **20 次搜清河镇 + 20 次搜竹林道 + 40 次往返，一步没踏出这两格**，而它是七条 policy 里行囊件数最高（中位 84）、死锁 0/29、永久上限折损最低的那条 —— **磨时间不冒险不是「划算」，是支配**。
      - **零新 state 字段、零存档迁移**：冷却是既有台账 `scavenged[tile] = 最后搜刮日` 那个 int 的**纯函数**，`SCHEMA_VERSION` 与 `SAVE_STATE_MIGRATION_STEPS` 一位没动。
      - **第 0–3 天与 V-1b 之前逐位相同**（`1 + day/4` 在 `day ≤ 3` 时恒为 1）。出城第一步（第 2 天）与第二步（第 4 天）那四个窗口**复量逐位不变**：第一步无条件力竭 **6.25% / 4.00%**（n=400 两窗口）· **4.95% / 5.10%**（n=2000 两窗口），平均失血 20.45 / 15.86 / 20.25 / 19.60 —— 与 S-2 的读数逐位相同。
      - **不封顶是刻意的**：它配对的三条「随天数变好」没有一条封顶；封了顶就等于在某一天之后重新变回「磨时间免费」。它顺带给了这个游戏第一条**软期限**（磨得够久，搜刮这条通道自己会停）—— 而这不是「不可见的死线」：世界屏那一行每一刻都印着当前的冷却天数。
      - **出口判据（差值形式）**：`test_game_state.test_v1b_grinding_the_same_two_tiles_is_strictly_worse_than_spreading_out` —— 8 条 run seed × 60 天，两条**真走的**路线（全部经真实入口）只差「下一步走哪」一条规则：只守最近两格 vs 走还搜得动的邻居。实测 **搜刮 150 vs 178 · 行囊 257 vs 301（8/8 逐条严格）**。变异钉（冷却增长去掉）之下「铺开」那条**自己退化成守两格**（走过的格子只剩清河镇与竹林道），两条逐位相同（288 / 530）。
    - **`scavenge(state, table, rng) -> {state, items}`（搜刮结算唯一入口）**：`LtLootSystem.roll`（**loot 命名流，唯一 RNG 消费点**）→ `LtLootLedger.grant` → 追加「本 tile 今日已搜」台账 delta → **同一批经 `Reducer.apply`**（硬约束 #1；整批原子 = 记了账必有货、有货必记账）。返回的 `items` 是 LootReport 的 `item.*` 列表（**瞬态展示用，不入 state**）。**冷却挡下 = 合法退化**（原样返回 + 空 items + 不碰 rng，不 push_error，同 `LtLootLedger` 的 `[]` 语义）。**不推进日、不掷 world/tile/crime 流**（既有世界/追捕确定性 golden 逐位不变）。**D-13 起先过力竭前置**（`can_act`，排在冷却闸**之前**故错的原因也报得对）：与冷却的 `[]` 合法退化不同，**力竭走 fail-loud** —— 冷却是「今天已经搜过了」这种正常节奏，力竭时收到搜刮信号意味着有人绕过了 disabled 按钮。**只挡出行不挡搜刮是不闭合的**（玩家会被钉在原地继续白拿），两道一起才关掉免费生产循环。
    - **游标原子性（照 `move_to` 的 `snapshot_cursors`/`_move_bail` 范式）**：失败路径经 `_scavenge_bail` 恢复入口游标快照，避免存下「旧背包 + 前进了的游标」（重试同一次搜刮得不同掉落）。**⚠ 快照前先 `rng.stream("loot")` 把流实例化**——`snapshot_cursors` 只含已实例化的流，首次搜刮时 `loot` 流是在 `roll` 内部才创建的，不预先实例化则快照里没有它、`restore_cursors` 无从恢复（回滚静默失效）。代价仅是存档 `world_rng_cursors` 可能多一条停在起点的 `loot` 记录，恢复时等价。
    - **`battle_spoils_table_id(enc_id) -> String` / `battle_spoils(state, enc_id, result, table, rng) -> {state, items}`（Q-1，2026-07-31 —— 全仓第二条逐格收益通道）**：结算形状**逐行照 `scavenge`**（`LtLootSystem.roll` 走 loot 流 → `LtLootLedger.grant` → `Reducer.apply`；同一套 `snapshot_cursors`/`_spoils_bail` 游标原子回滚；同一个 `{state, items}` 返回形状），差别只在闸门 —— **搜刮的闸是「每格每天一次」，战利品的闸是「打赢了才有」**。于是两条通道**付的是不同的货币**：搜刮付天数（而推进天数只能靠出行），战利品付血。
      - **登记表 = `SkeletonGameState.BATTLE_SPOILS`（`enc.* → loot.*`，skeleton 侧常量，同 `BUILD_CHOICES`/`BOSS_ENC`/`PLAYER_LOADOUT` 的「玩法策展决定不进内容文件」惯例）。它的三条纪律写在常量注释里，此处只点题**：① 只挂「掷骰撞见的出行遭遇」，**boss 与追捕遭遇刻意不在表内**（两者都是不推进日的按钮 → 挂上掉表 = 不受天数封顶的印钞机）；② 值只准是**既有**掉表（新建 `loot.*` 会撞 `check_content` R8「每张掉表必须被某个 `tile.*` 引用」，而 tile 内容不在 Q-1 owns）；③ 掉哪张表的判据是「他刚从哪儿弄来的东西」——乱葬岗的盗尸贼扒的是废镖局镖师的尸首（`escort_scrap`）、石佛崖的断臂罗汉是破庙那一脉（`temple_relic`），于是 P-1 那两个 `loot_tables: []` 的纯成本格各自成了**既有那张表的第二个水龙头**。
      - **三条合法退化**（原样返回 + 空 items + **不碰 rng**）：非 `RESULT_WIN`（**脱离也不掉** —— 追捕战的胜利判据恰是脱离，两条合起来使「犯案→被追→脱离」这条环零收益）· 该 `enc.*` 没登记 · grant 退化。**两条 fail-loud**：`table`/`rng` 为 null · **`table.id` 与登记的不是同一张**（传错表产出的是「打赢 A 掉出 B 的东西」这种 `is_valid` 完全接受的错状态，同 D-2R 的判据）。
      - **不设力竭闸**（与 `move_to`/`scavenge`/`_enter_world_battle` 的 D-13 三道闸不同，这不是遗漏）：它不是玩家能按的动作，是一场已经打完的仗的后果；「打不打得起来」那道闸已经立在 `_enter_world_battle` 的入口上。
      - **只碰 `inventory.owned`**：不改 hp/hp_max、不推进日与战斗种子、不记战绩、**不占搜刮的每日额度**。故它对任何一条失血/天数读数的影响在**构造上**是零（另有实测：同一批 seed 走含/不含战利品两条路，出城第一步四个窗口的 hp 分档逐位相同，见 `reports/q1_the_second_faucet.md` §A）。
      - **门**：`test_game_state` 的 8 条 `test_q1_*`（含登记表两侧都指向真内容、boss 与全部追捕 enc 不在表内、传错表要响、「便宜到能刷的那一格」的表里不许有恢复品）· `test_skeleton_main` 的 3 条端到端（赢了进货且战报印出来 / 输了什么也没有 / boss 按钮打完行囊不动且日子没走）· `test_battle_log` 的 2 条（有战利品才加那一行）。
    - **搜刮冷却/代价 = 每 tile 每天一次（显式设计决策）**：搜刮不推进日；要再搜同一 tile 必须等日子变，而推进日子只能靠出行（出行有天数代价 + 遭遇/追捕风险）→ 产出与「跑图」挂钩，正是 farm 循环要的形状，且 `loot` 游标增长有界（≤1 次/(tile,天)）。**未选另两个候选**：「搜刮推进一天」既不设产出上界（点 N 次得 N 份、游标无界增长进存档 → L8 掉率调参失去意义），又因 `current_day` 是通缉衰减的计时器而使「代价」变成**负代价**（正是 P1 在追捕收益倒挂上踩过的同型坑）；「搜刮走 `move_to`」会把搜刮与出行结算耦合（还得给「原地移动」造语义），且同样不设上界。
  - **存档状态层默认值注册（S0 的另一半，L9a 落地）**：`state_defaults() -> Dictionary`（= `new_game()`，**单一权威不另立会漂移的字面量表**——故 `world.tiles` 天然走 `_seed_world_tiles()` 真播种，永不可能退化成空 `{}` 那种「结构合法但语义损坏」的档）· **`SAVE_STATE_MIGRATION_STEPS: PackedInt32Array = [1, 2, 3, 4, 5, 6]`**（**core 每次 bump `CURRENT_SAVE_VERSION` 都必须在此登记新步**，drift 门 `test_save_state_migrations_cover_every_step` 会红着提醒）· `save_state_migrations() -> {版本步: Callable}`（注入 `SaveManager.load_latest` 的 `state_migrations`）。**语义分工**：core 出机制（链 + 工厂），消费层出默认值——出生 tile/player stats/wanted/inventory 形状/要真播种的 world.tiles，core 一个都不认识也不该认识（S0 定案，见 core_lab/STATUS）。**覆盖语义提醒**：注册项覆盖 core 内建项；今天六步的内建项都是恒等，覆盖无损，但若将来 core 在某步放了真的信封层迁移，本处覆盖会吃掉它（届时该步须组合两者）。v6→v7 使用专用 `qinghe_town` 迁移器，且更早步骤显式剔除该默认值。
    - **D-2 起每步是 `_state_migrator(defaults)` 这个组合迁移器**（不再是裸 `fill_missing_keys_migrator`）：**core 的顶层补缺 + skeleton 的 `player` 子树补缺**。**为什么**：`fill_missing_keys_migrator` 是**浅**补，对一份已有 `player: {stats, loadout_id}` 的 v3 档，它看到 `player` 存在就整个跳过 → `player.hp_max` 永远补不上 → `is_valid` 不过 → **所有 v3 档被判损坏**。这不是 core 的缺陷：「player 子树里缺的字段该补什么」是 skeleton 的语义（S0 分工不变）。三条保证与 core 那份逐条对齐：**不覆写 / 幂等 / 深拷贝**（门 `test_v3_save_without_record_and_hp_max_migrates_and_loads` + `test_state_migrator_is_idempotent`）。**只补 `player` 一层，刻意不做通用递归深合并**——递归会在 `world.tiles`/`inventory.owned` 这类**由内容/玩家填充的开放 map** 上把默认值硬塞回去（新游戏的 5 个 seed tile 会被合并进玩家的世界），比「少一个字段」严重得多。要补哪棵子树是语义决定，故逐棵显式列（今天只有 `player`）。
  - **S3 战前 build 选择 + boss 挂点（2026-07-25 —— charter「核心乐趣验证」句里的「换一套 build」「打一个 boss」；A10 收紧持久化域）**：**零存档字段变更**（`player.loadout_id` 自 WT7b 起就在 state 里、`assemble` 早已消费；S3 只是把「谁来写它」从「`new_game` 写一次的常量」变成「玩家随时可改」）。A10 让 `is_valid` 在存档/导入最终形状上校验 `BUILD_CHOICES` 成员，堵住任意非空串；字段、schema 与迁移版本均不变。
    - **`BUILD_CHOICES: PackedStringArray`**：战前可选 build 的候选表（元素 = combat_lab `data/loadouts/*.json` 的 `character_id` **内容 ID 串**，非跨 lab 类 import，同 `PLAYER_LOADOUT`/`PURSUIT_PLAYER_LOADOUT` 惯例）。**第 0 项须 == `PLAYER_LOADOUT`**（新游戏起手 = 候选表第一项；drift 门 `test_game_state.test_build_choices_first_entry_is_the_new_game_loadout`）。中文名在 `SkeletonBattleLog.BUILD_NAME`（缺字门只扫 const 表），两表覆盖门 `test_build_name_covers_every_build_choice`；每一项都必须真能装配出一场仗，门 `test_every_build_choice_assembles_into_a_real_setup`。**为什么候选表在 skeleton 侧而不是从 combat 现查**：① 敲 `LoadoutDef` 类名不在 `check_lab_boundary` 白名单（那属 L11 的契约扩张）；② combat 的 34 个 loadout 绝大多数是敌方 kit / 平衡测试变体，「哪几个是玩家能练的武学」是 skeleton 的**玩法策展**决定，不是内容库的属性。
    - **`BUILD_UNLOCK_SKILL: Dictionary`（G1）**：`{build_id → 解锁它所需的已习得功法 `skill.*`}`，空串 = 无条件（起手那套）。**值是 `skill.*` 而非 `item.manual.*`**：判据读 `inventory.learned_skills`（`LtLootLedger.learn` 写进去的就是秘籍的 `learn_skill_id`），故判据是纯函数、不必为「能不能选」去加载物品目录；展示侧要秘籍名时由 Main 反查目录。**映射是玩法策展**（同 `BUILD_CHOICES` 本身）：起手通用无条件 · 元素一击 ← 雷音拳谱 · 控制流 ← 腐骨掌谱 · 脱离 ← 寒潭掌谱；**四本秘籍全在 `loot.qinghe.temple_relic`（破庙掉表 = boss 自己那格）**，于是「为了打 boss 去刷一个地点」第一次在结构上成立。门：`test_game_state.test_build_unlock_skill_covers_every_build_choice`（覆盖 drift）· `test_every_locked_build_has_a_manual_that_is_actually_droppable`（**内容门**：门限功法必须真有秘籍教、那本秘籍必须真在某张掉表里，否则该 build 永久不可达）。
    - `learned_skills(state) -> Array`（读 `inventory.learned_skills`，缺失/形状不对 → `[]`，只读查询宽松）· `is_build_unlocked(state, loadout_id) -> bool`（候选表外 / 解锁表未登记 → **保守判 false**，让 drift 门红着提醒而不是静默放行成免费 build）· `unlocked_builds(state) -> Array`（按 `BUILD_CHOICES` 序，新游戏恰 1 项）。
    - `current_loadout_id(state) -> String`（缺失/形状不对退回 `PLAYER_LOADOUT`，只读查询宽松）· **`set_loadout(state, loadout_id) -> Dictionary`**（**经 `Reducer.apply` + `WorldDelta(target_path "player.loadout_id", op set)`**，硬约束 #1；不 mutate 入参；**候选表外的 id 一律 fail-loud 返回原 state 深拷贝**——放行会写进存档一个 `BattleAssembler` 查不到的 loadout，此后每一场战斗装配都失败；**G1 起未解锁的 id 同样 fail-loud** —— 候选表说的是「这游戏有哪几套武学」，`BUILD_UNLOCK_SKILL` 说的是「这一局练得了哪几套」，世界屏那侧按钮已 disabled，这里是第二道闸（信号绕得过 disabled），放行等于把门限做成纯装饰）。**A10 分工钉**：`is_valid` 拥有读取/导入/迁移后的持久化成员约束；`set_loadout` 另拥有动作当下的解锁约束，二者不得互相替代。
    - **`BOSS_TILE = "tile.qinghe.ruined_temple"` / `BOSS_ENC = "enc.qinghe.jingang_trial"`** + `can_fight_boss(state) -> bool`（= 玩家正站在 `BOSS_TILE`；世界屏「挑战」按钮 disabled 与 Main 第二道闸共用这一个判据）。**零新战斗内容**：新增的唯一内容文件是 world_tile_lab `data/encounter_triggers/jingang_trial.json`（`WorldEncounterTrigger` 三字段），其 `encounter_id` 指向**既有**的 `encounter.qinghe.pareto_boss_control`（S5 交付的 `npc.qinghe.boss_jingang`，280hp + `status.qinghe.jingang_bufang` = 雷弱点 ×2 + 控制韧性 + 减伤 10）。**不挂进任何 tile 的 `encounter_tables`**：boss 必须**可达且可重试**，随机遭遇既不保证撞得到、也不该让玩家赶路时被尊者伏击 → 用「站在破庙按按钮」的确定性入口。代价：「boss 在破庙」这条挂点关系落在 skeleton 常量里而非 tile 内容（tile schema 无「常驻强敌」字段，加字段属 world_tile_lab 的契约扩张，不在本棒范围）。**boss 无次数/冷却、打赢也不消失**——它是「换了 build 再来一次」的靶子（零状态变更 = 零存档形状变更）。
  - **两个 version 是不同轴**：state 的 `schema_version`（GameState 结构，本类拥有）≠ SaveManager 信封的 `save_version`（存档容器，core 拥有，管迁移链）。QINGHE-FOLLOWING-A 后 `save_version = 7`（v1 = W0-c 三键 genesis、v2 = S0 划线、v3 = `inventory`/`scavenged`、v4 = `record` 与 `player.hp_max`、v5 = `coin`/`satiety`/`morale`/`commodities`、v6 = world resource capacity、v7 = `qinghe_town` durable state），GameState `schema_version = 2`。**bump 的连带项（core CONTRACT 明写的）**：`godot/data/schemas/save_envelope.schema.json` 的 `current_save_version` 与 `core_lab/CONTRACT.md` 那一行须同步，两道 drift 门 `test_save_manager.gd::test_schema_matches_code` / `::test_contract_documents_current_save_version` 分别锁死。
  - **schema 校验归本类，不归 core（W0-c 决策）**：core 的 `SaveManager._validate_state` 保持「Dictionary + canonical」——core 是所有 lab 之下的共享内核，让它认识某层的 GameState 形状是**层次倒置**。加载走双层：core 保证「没损坏」（hash 完整性），skeleton 的 `is_valid` 保证「形状对」。core 里那句「完整 GameState schema 校验待 state 组装成型再扩展本函数」按本决策不再兑现（改 core 注释归 core session，已入 BACKLOG）。
- **SkeletonWorldEncounter**（`world_encounter.gd`，WT7b）：出行遭遇 → 战斗装配。纯静态、纯数据（不碰场景树，同 `SkeletonGameState` 分工）。把出行途中触发的 `enc.*` 解析成一份可交给 `battle_screen`/`BattleSim.resolve` 打的 `EncounterSetup`——**玩家侧用当前 GameState 玩家状态、敌侧/拓扑/目标用遭遇模板**。
  - **两层间接（WT7-design 定案的落地）**：`enc.qinghe.bamboo_ambush`（world_tile_lab 触发器，`WorldEncounterTrigger`）→（`encounter_id` 钩子）→ `encounter.qinghe.bamboo_ambush`（combat 战斗模板，`EncounterSetup`）。模板 `units[]` 结构上强制内嵌固定 player+enemy 快照（balance-testing 载体），本类补上「用 GameState 玩家覆盖模板玩家占位」这一步。
  - `resolve_trigger(enc_id) -> String`（`enc.*` → 它装配的 `encounter.*` id；未装配/触发器缺失/id 不符 → `""` = 合法「无战斗」。**CL7a 起多目录 fallback**：`TRIGGER_DIRS` 依序试 world_tile_lab + crime_law_lab 的 `data/encounter_triggers/`，第一个 `file_exists` 命中者用之，故追捕触发器 `enc.qinghe.six_doors_pursuit{,_dragnet}` 也能解析；撞名由命中后的 `trig.id == enc_id` 校验兜底）· `load_template(encounter_id) -> EncounterSetup`（按「文件名 = ID 末段」惯例定位 + 加载 + 校验 id 一致）· **`assemble(player, template, inventory := {}, items := {}) -> EncounterSetup`**（**纯装配、可单测**：用 GameState `player.stats`+`loadout_id` **覆盖**模板玩家侧单位的 `character.stats`+`loadout_id`，名字/站位/敌方/拓扑/目标保留模板值；`EncounterSetup.from_dict` 再校验）· `build_setup(enc_id, player, inventory := {}, items := {}) -> EncounterSetup`（真链路 resolve→load→assemble，任一步失败/enc 未装配 → null，调用方据此「不打、回世界屏」）。 · **`enemy_roster(enc_id) -> PackedStringArray`（P2，2026-07-31）**：这场仗**敌方**单位的 `character.id`，单份模板内去重、按模板 units 序（未装配/触发器缺失/模板加载失败 → 空表，同 `build_setup` 的降级）。**唯一消费者是 `SkeletonMain._tile_tally`**（世界屏那一格回顾式战绩），而它返回的正是 `GameState.record.defeated` 那张表的**键** —— `_defeated_counts` 就是把 `outcome.casualties.enemy` 的 uid 经 `outcome.units` 翻成 `character_id` 落账的。**返回类型刻意是 `PackedStringArray` 而不是带字段的行**：多返回一个 `stats`/`loadout_id` 就等于给「在场景树里估一估这仗难不难打」开了门，而那是 ADR-0005 #9 的红线。跨遭遇那一层的去重归调用方（它才知道一格挂了几张表）。门 `test_world_encounter.test_the_enemy_roster_names_exactly_who_the_template_puts_on_the_other_side`（期望值走原始 JSON）· `test_the_roster_speaks_the_same_id_vocabulary_the_battle_report_writes_down`（**拿一场真打完的仗对账**：拿错 id 词汇会让屏上恒为「未逢一胜」——一个合法的失败值，别的断言全绿）。
  - **装备投影（L9b，2026-07-25）**：`assemble` 在覆盖完玩家 `stats`/`loadout_id` **之后**，对该玩家单位的 `unit["character"]` 调 `LtBuildAssembler.augment(character, inventory, items)`，用返回值**整体替换** `unit["character"]`（stats 与 merge 后的 statuses 都要接住——只接 stats 会漏掉 `grant_status` 通道）。
    - **为什么落点在这里而不是 Main 传 `_state.player`**：`GameState.player` 只有 `{stats, loadout_id}`、**没有 `statuses`**，而 `augment` 的 character 形状门要求两者俱在 → 在 Main 那侧调必然 fail-loud 返 null（装备静默完全不生效 + `push_error` 打红 GUT）。这里的 `unit["character"]` 是模板经 `EncounterSetup.to_dict()` 出来的完整 CharacterState dict（恒含 `statuses`），是全链路上第一处形状正确的位置。**loot_lab/CONTRACT.md 原写的插入点（`main.gd:330-331`）已由本棒订正。**
    - **顺序是 load-bearing 的**：augment 必须在 stats 覆盖之后，否则装备加成被 GameState 的 stats 整个冲掉。
    - **`inventory`/`items` 是可选参数**：`inventory` 为空 dict = 调用方不注入装备信息 → 跳过投影，产出与 L9b 之前**逐位相同**（`{}` 本身也过不了 `LtInventory.is_valid`，故不歧义）。保住 `shot_runner` 截图路径与既有单测调用点。正常游戏由 `SkeletonMain._enter_world_battle` 传 `_state.inventory` + `_item_defs`（**追捕 flee 装配同样吃装备**）。
    - **每战一次的投影**：只作用于 `template.to_dict()` 的副本，**永不回写 `GameState.player.stats`**（持久层永远存基础未装备 stats，loot_lab 决策 #5）。装备负项由 `LtBuildAssembler.STAT_FLOOR` 夹到 0（`Stats` 非负不变量，否则 `Stats.from_dict` 会 reject 整场装配）。
    - **fail-loud 不降级**：inventory 坏形状 / equipped 引用的 item 不在 `items` 目录 → `assemble` 返 null（调用方回世界屏，与「enc 未装配」同一条既有降级路径）。静默跳过装备会让玩家「装了但没生效」而毫无提示。
  - **跨 lab 边界**：只碰三个已白名单的对方 contract 类型——`WorldEncounterTrigger`（world_tile_lab，WT7b 加白名单）解析 enc、`EncounterSetup`（combat_lab）装配、`LtBuildAssembler`（loot_lab，L9b 加白名单）投影装备。不碰任何战斗结算内核（ADR-0005 #9 红线）。
- **SkeletonScreen**（`screens/skeleton_screen.gd`，W0-a；W0-c 扩）：一屏的基类（`extends Control`）。
  - 信号（**屏→Main 的完整词汇**，Main 全连、屏只发用得上的）：`navigate_requested(screen_id)` · `quit_requested()` · **`new_game_requested()` · `continue_requested()`（W0-c）** · **`world_requested()` · `move_requested(tile_id)`（WT7a）** · **`crime_requested(crime_id)`（玩家犯案入口，2026-07-25——世界屏「作恶」按钮发，Main 经 `ClCrimeLedger.commit → Reducer.apply` 结算）** · **`scavenge_requested()`（L9a，2026-07-25——世界屏「就地搜刮」按钮发，Main 经 `LtLootSystem.roll → LtLootLedger.grant → Reducer.apply` 结算；**无参**，搜刮对象恒为玩家当前所在 tile，由 Main 从 GameState 读，屏连「搜哪」都不决定）** · **`equip_requested(item_id)` / `unequip_requested(slot)`（L9b，2026-07-25——世界屏「行装」区按钮发，Main 经 `LtLootLedger.equip/unequip → Reducer.apply → _persist` 结算）。`equip_requested` **不带槽位**：一件物品装哪个槽由它自己的 `LtItemDef.equip_slot` 决定（闭集内容规则，ledger 还会再校验一次「item.equip_slot == 目标 slot」），屏不该复述内容规则；`unequip_requested` 反过来只带槽位（腾空一个槽不必知道里面是什么）** · **`build_requested(loadout_id)` / `boss_requested()`（S3，2026-07-25——世界屏「武学」区按钮发 `build_requested`，Main 经 `SkeletonGameState.set_loadout → Reducer.apply → _persist` 结算；「强敌」区「挑战」按钮发 `boss_requested`，**无参**——打哪个 boss 由玩家所在 tile 决定，Main 从 GameState 读，同 `scavenge_requested` 「连打哪都不由屏决定」的纯意图形态） · **`learn_requested(item_id)`（G1，2026-07-26——世界屏「参悟」区按钮发，Main 经 `LtLootLedger.learn → Reducer.apply → _persist` 结算）。带的是 **item id 而非 skill id**：一本秘籍教哪门功法由它自己的 `LtItemDef.learn_skill_id` 决定（同 `equip_requested` 不带槽位的分工，屏不复述内容规则）** · **`rally_requested()`（X6，2026-07-29——世界屏 `%Rally`「勉强起身」按钮发，Main 经 `SkeletonGameState.rally` 的**两条同批** delta → `Reducer.apply` → `_persist` 结算）。**无参**：折损多少、还剩几次都由 `SkeletonGameState` 的常量与当前 state 决定，屏一个数都不指定（同 `scavenge_requested`/`boss_requested` 的纯意图形态）。**它是那颗待替换的占位按钮**——拍板 A/B/C 时换掉的就是这条信号的结算端与按钮文案，世界屏其余部分不动** · **`consume_requested(item_id)`（D-4b，2026-07-26——世界屏行装区「服用」按钮发，Main 经 `SkeletonMain.consume_deltas`[= `LtLootLedger.consume` 的「owned −1」+ 本 lab 补的回血 delta] → **同一批** `Reducer.apply` → `_persist` 结算）。带的是 **item id 而非治疗量**（同上分工：一瓶药回多少血是它自己的 `LtItemDef.consume_effects`；而「回血要夹到 `player.hp_max`」更是屏够不着的持久层规则）**——屏只发意图，**建/载/推进 GameState 全归 Main**（屏不认识 SaveManager、不持有 state、不碰 `TravelResolver`/`WorldTick`/`Reducer`/`ClCrimeLedger`）。**屏不认识 Main**：不换场景、不碰 SceneTree、不 `get_parent().goto()`。理由 ①屏可单独实例化单测（不必造 Main）；②否则 main.gd preload 屏场景、屏脚本又引用 SkeletonMain → GDScript 循环依赖。
  - `enter(context: Dictionary)`（W0-c，Main→屏 数据下推）：Main 在 instantiate 之后、**add_child 之前**调用（menu 收 `{has_save}`、**battle 收 `{setup, report, return_screen}`（D-10：不再收 `seed`/`encounter`——屏不 resolve、不读文件）**、**world 收 `{state}`（WT7a，整份 GameState——世界屏要渲染的天数/所在 tile/邻接 tile 全从里面读，同 `assemble_world_grid` 装配入口）**）。**屏只存不用**——此刻 @onready 尚未就绪，配置 UI 放 _ready。base 默认 no-op。
  - `SCREEN_IDS: PackedStringArray = [MENU, BATTLE, WORLD]` —— **屏幕 id 闭集的唯一权威**（放基类而非 Main，正是为了上面的单向依赖）。常量 `MENU = "menu"` · `BATTLE = "battle"` · `WORLD = "world"`（WT7a）。新增屏 = 在此登记 + Main 补 `SCREENS` 映射，两处不同步 → drift 门红。
  - **屏幕 id 不是内容 ID**：它是 skeleton 局部的 UI 词汇，**不进 `docs/ids_and_tags.md`**、不走 `category.namespace.name` 文法。先例 = combat_lab 的 BattleReport 事件 type（"战斗内瞬态词汇，不进 ids_and_tags"）。
- **SkeletonBattleLog**（`battle_log.gd`，W0-b）：BattleReport → 可读文本行。**纯函数**（零 Node / 零 RNG / 零状态写入 / 不读盘——内容库由调用方注入），故可单测、可对同一 report 反复渲染。
  - `render_lines(report: Dictionary, setup: EncounterSetup, libs: Dictionary, arena: TacticalMapSpec = null, spoils: Array = []) -> Array[Dictionary]`（**Q-1 起第五个参数** = 这一场的战利品，**已由 Main 翻成中文名**——渲染器不认识 `item.*`、不查目录，同「屏一次算术都不做」的分工。非空才在末尾追加一行 `result` 档的「战利品：…」；**空数组一行也不加、也不印「一无所获」**，理由见 `UI["spoils_found"]` 那段注释：绝大多数世界战斗按设计根本不掉，给它们每场都印一句空回执是把「这里没有设计」说成「你运气不好」。缺省值使既有全部调用点逐位不变） → `[{kind, text}]`。**刻意不直接产 bbcode**：kind 是语义（这行是什么）、颜色是表现（怎么显示）——分开后单测断言的是「第 N 行 kind=skip 且写着内力不足」，而非一串带标签的字符串。kind ∈ `header`/`meta`/`section`/`turn`/`action`/`detail`/`skip`/`result`。
  - `to_bbcode(lines) -> String`（表现层：kind→色 + `[` 转义）· `all_display_text() -> Array[String]`（**缺字门的扫描入口**，见下）。
  - **中文对照表是 const**（`REASON_TEXT`/`RESULT_TEXT`/`OBJECTIVE_TEXT`/`TRIGGER_TEXT`/`DMG_TYPE_TEXT`/`VISIBILITY_TEXT`/**`WANTED_TIER_TEXT`（CL7b：通缉档位五档→中文，权威枚举 `ClWantedState.TIERS`）**/**`EQUIP_SLOT_TEXT`（L9b：装备槽五档→中文，权威枚举 `LtInventory.EQUIP_SLOTS`，drift 门 `test_skeleton_main.test_equip_slot_text_covers_every_slot`）**/**`BUILD_NAME`（S3：候选 build id→中文名，权威 id 集 `SkeletonGameState.BUILD_CHOICES`，drift 门 `test_game_state.test_build_name_covers_every_build_choice`；名字自带「这套 build 擅长什么」的线索——候选表是玩家唯一能看到的 build 说明，而招式名要现查得走跨 lab 的 `BattleAssembler.load_libs()`，屏够不着）**/**`WORLD_ENCOUNTER_NAME`（S3：`enc.*` → 世界叙事身份中文名，供 `SkeletonMain._world_named` 覆盖战报抬头 + 世界屏「挑战」按钮共用，一名两用不漂移；表里没有的 enc 沿用 combat 模板名）**/`UI`，均纳入 `all_display_text()` 供缺字门扫描）：与 combat_lab 的枚举权威（`ActionExecutor.R_*` / `BattleSim.RESULT_*` / `EncounterSetup.OBJECTIVES` / `MindlawDef.TRIGGERS` / `StatusDef.DAMAGE_TYPES`）由 `test_battle_log.gd` 的 **drift 门**锁死——对方加枚举而这里没跟 → 战报会静默显示英文原文，故让门先红。
  - **两条渲染语义**（改前先读，都是踩过的）：① **命中行主数字取 `amount`（pre_shield）而非 `to_hp`** —— 盾全挡时 `to_hp == 0`，会渲成「命中 0」，读起来像没打中；② **`on_hit_taken` 的被动/护盾行要扣住、补到它所反应的那条命中行之下** —— 结算顺位 `S2 on_hit_taken → S8 hit`，事件流里反应排在命中之前，直渲会挂到上一条行动上。未命中无需处理（`roll > hit_bp` 直接 `EV_MISS` + return，on_hit_taken 不触发）。
  - **只渲染玩家侧的 rule_fire 未放行**（敌方的槽扫描细节会让行数翻倍且玩家无从调整）；末尾
    `出招记录 · 这些招为什么没放` 按 (招, 原因) 计数取前 3。它只是胜负皆可出现的行动历史，**不是败因**。
  - **R10-13 败局 formatter**：`render_defeat_observations(result, observations) -> Array[String]`
    只消费 `CbtDefeatAnalysis` 已验收 DTO，loss 以外和合法空数组返回 `[]`；非空合法结果固定为标题加
    1–3 条 observation 文案。它不查 report、不解释 evidence refs、不按 priority 重排，也不因未知值
    回退 raw code。九条文案的闭集与 facade code 双向相等，由 `test_battle_defeat_feedback.gd` 锁死。
- **屏实现**：
  - **`SkeletonMenuScreen`（R10-07；R10-11 扩）**：`enter` 收 Main 一次性下推的 `{has_save, completed, dead_end}`。三位都只是**菜单投影**：屏不读档、不持有 state、不重算 boss 战绩或可行动判据；`completed` / `dead_end` 没有有效 save 时 fail-closed 回 fresh。固定 `640×360` no-scroll 结构 = 16px safe area → 40px header + 8px gap + `392px information / 8px gap / 208px actions` 两栏；左栏仍是四块各 64px。完整中文只进 `.tscn text`；脚本从隐藏 copy source 取 variant 文案，不在函数体造缺字门扫不到的字。
    - **fresh（无档）**：Continue 与 World 都隐藏且 `FOCUS_NONE`；World 不再用“无档时自动新开”的退化路径绕过说明卡指定的新游戏起点。可见焦点闭环 = `NewGame「新游戏（开始清河初行）」 → Quit → NewGame`，默认 NewGame。
    - **ordinary save（有档、未完成、非死局）**：可见焦点闭环 = `World「继续旅程（读档 · 不开战）」 → Continue「继续当前位置（读档 · 不开战）」 → NewGame「开启新旅程（需确认覆盖）」 → Quit → World`，默认 World。Continue 不自动开战；镇内存档进入 Town，镇外存档进入 World。
    - **completed save**：Continue 隐藏；World 改口 `继续游历（保留当前存档）` 并默认聚焦。返回世界仍保留全部原动作与 AP1 可重复挑战，只投影既有完成记录；世界底栏改口 `返回菜单（存档保留 · 可另开新旅程）`。
    - **dead-end save（优先于 completed）**：Continue 隐藏；World 改口 `查看当前存档（不会恢复行动）`，世界首焦点直接落固定 Back，且 world footer 仍用死局句，不冒充 free-roam。地图/build 说明等只读查看面仍可读。
    - **有档 NewGame 的唯一语义（R10-11）**：第一次按只打开菜单局部 `%NewJourneyConfirm`，隐藏原 action stack，不发 Main 信号。焦点闭环 = `Cancel「取消（保留当前存档）」 → Confirm「确认开启新旅程」 → Cancel`，默认 Cancel；Cancel 还原原 variant 并把焦点放回 NewGame，state/save 零变；只有 Confirm 发**既有且至多一次** `new_game_requested`。不新增 screen id / signal / state / schema / save version。
    - `SkeletonMain._open_menu` 只读一次有效 save，再由 `_boss_offer(saved).completed` 与纯函数 `_journey_dead_end(saved, item_defs)` 产瞬态投影，避免 has-save/completed/dead-end 描述不同快照。`_journey_dead_end` 复用 `can_act` / `can_rally`，药路只承认真正 `consume_effects.hp > 0` 且持有的 consumable；同一个结果也进入 `world_context.dead_end`，菜单与世界不各抄一份判据。
    - Tab/Shift+Tab 与上下方向键用同一组显式邻居，不依赖几何猜顺序；隐藏控件不形成幽灵焦点。专属门在 `test_menu_screen.gd`、`test_world_screen.gd`、`test_skeleton_main.gd`；真实 cold-save 连续证据在 `reports/raw/r10_11/visual/metadata.json`。
  - **`SkeletonBattleScreen`**（W0-b 文本战报 + W1 色块/飘字回放；**D-10 起是纯播放器**）：`enter` context 认 **`setup`**（`EncounterSetup.to_dict()`，画方块 + 查名用，**不用来跑仗**）· **`report`**（`SkeletonMain.battle_context` 已算好的那一份）· **`return_screen`**（按「返回」发 `navigate_requested` 的目标屏，默认 `MENU`；世界遭遇/boss/追捕/清河镇切磋设为 `WORLD`）· **`presentation_role`**（上述六值闭集；固定抬头逐字区分读档演武/途中遭遇/清河镇自愿切磋/官差追捕/主线决战/验证夹具）· `beat`（int，只由 `--shot --beat` 注入；正常游戏走真时序播放，不传此键）。缺 setup/report 保留既有“本屏只播放”的根因诊断；有真实 report 但缺/坏 role 则在败局观察和 replay 之前 fail closed，不播放貌似可信的无来源素材。所有中文映射只经 `SkeletonBattleLog.UI/BATTLE_ROLE_UI_KEY`。
    - **终态原子布局保证**：`ResultBanner` 是中央 `Arena/Field` 的 220×48 子节点 overlay，28px 结果字保持在该 Field 内并置于已结束阵位之上；它不与 Log、败局观察或 Controls/%Back/%Pause 相交。原生 640×360 安全边距内各区完整可见、可聚焦；`%Back` 仍只发既有 `return_screen` 导航，不改变 BattleReport、GameState 或回放语义。
    - **败局观察固定层（R10-13）**：`_ready` 渲染主战报后调用 `_render_defeat_feedback`；该函数先隐藏并清空面板，只对非空、无 error 的同一 `_report` 投影一次。合法观察非空才显示。面板在滚动 Log 外，不偷 Back 焦点；三行上限在 640×360 下仍让 Back 完整落在 4px safe margin 内。无证据、胜/逃/超时或坏报告时保持隐藏。
  - **D-10 删掉的两个键**：`seed`（屏不 resolve 就不需要种子——战报抬头那个 seed 现在读 report 自己的 `seed` 字段）与 `encounter`（屏不再加载任何文件；菜单那份固定模板改由 `SkeletonMain.MENU_ENCOUNTER` + `menu_battle_setup` 负责）。同时删掉常量 `ENCOUNTER_PATH`；`BATTLE_SEED = 1` **保留但本屏不再消费**（它现在只是 `shot_runner --seed` 的缺省值 + 几份单测惯用的种子，见 STATUS「下次建议」）。
  - **`_render()` 没有 report 就出错误行、不播放**（故意做成硬失败而不是「那我自己算一场」）：`setup` 缺失/坏了或 `report` 为空 → 渲染一行 `UI["report_error"]` + ASCII 诊断串 `NO_REPORT_HINT`，不摆方块、不建 beat。**这条错误分支就是「屏不持有结算入口」的行为门**：谁把 resolve 加回来，它就再也走不到。
- **SkeletonWorldScreen**（`screens/world_screen.gd`，WT7a）：列出当前 tile 与其邻接 tile，玩家点邻接 tile 移动过去。**本屏很薄，同 SkeletonBattleScreen 分工**——`enter(context)` 只收 `{state}` 存着；`_refresh()` 用 `SkeletonGameState.assemble_world_grid`/`find_tile` **只读**装配网格用于展示（天数+气血 `UI["day_vitals"]`、所在 `UI["here"]` + `VISIBILITY_TEXT`、邻接 tile 按钮各自 `UI["neighbor"]`），装配失败退回 `UI["world_broken"]` 文案不崩；**CL7b 通缉面板**（`_refresh_wanted()` → `%WantedLabel`）读 `_state.wanted` 展示 wanted_tier（中文经 `WANTED_TIER_TEXT` 查）/ wanted_points / bounty，模板串 `UI["wanted"]`；只读展示、不发信号（屏不认识 Main），wanted 缺失时防御性默认 clean/0/0；邻接 tile 按钮按下只发 `move_requested(tile_id)`，**不自己调 `TravelResolver`/`WorldTick`/`Reducer`**（那是「结算」，Main 算完新 state 后重新 `goto` 本屏渲染结果——同「进入即定」精神的世界版：按下的瞬间就已经算完，本屏只播放结果）。**玩家犯案入口「作恶」区（2026-07-25）**：`enter` 额外收 `context.crimes`（Main 下推的 `[{id, display_name}]`，屏保持无数据加载）；`_refresh_crimes()` 每罪一个按钮（`text = display_name`，data 侧中文经缺字门扫 `data/` 覆盖，同 HereLabel 显示 tile display_name 的先例——`.tscn` 里标题 `作恶` 走缺字门扫 `.tscn` text）清空重建（同 `%NeighborsBox` 邻接按钮模式），按下只发 `crime_requested(crime_id)` 交 Main 结算（**屏不认识 `ClCrimeLedger`**）。**L9a 搜刮面板（2026-07-25）**：`enter` 另收 `context.loot`（这次搜到的物品名，Main 已翻好）+ `context.scavenged_now`（本次重建是否紧跟一次搜刮）——**瞬态回执，不入 state**；`_refresh_loot(cur)` 渲染 `%LootLabel`（`UI["inventory"]` = 行囊件数 + 三态之一 `scavenge_ready`/`scavenge_done`/`scavenge_none`）、按 `cur.loot_tables` 非空 **且** `SkeletonGameState.can_scavenge` 双条件设 `%Scavenge` 的 `disabled`（两条件分开显示，玩家才知道是「这地方没东西」还是「明天再来」）、`%LootFound` 只在 `scavenged_now` 时可见（`UI["loot_found"]` / 空手 `UI["loot_none"]`，用 `UI["loot_sep"]` 连接）。按下只发 `scavenge_requested()` 交 Main 结算（**屏不认识 `LtLootSystem`/`LtLootLedger`/`Reducer`**）。**L9b 行装面板（2026-07-25）**：`enter` 另收 `context.equippables`（`[{id, display_name, slot}]`——行囊里可装备的物品，Main 已按 id 字典序排好并翻好名）+ `context.equipped_rows`（`[{slot, id, display_name}]`——五个固定槽的当前状态，按 `LtInventory.EQUIP_SLOTS` 序，空槽 id/display_name 为空串）；`_refresh_equip()` 渲染 `%EquipLabel`（`UI["equipped"]` 汇总一行，逐槽 `UI["equip_slot_line"]` + `EQUIP_SLOT_TEXT` 中文槽名，空槽 `UI["equip_empty"]`，用 `UI["equip_sep"]` 连接——**连分隔符都在 const 表里**，函数体内 join 一个中文字面量会绕过缺字门）+ `%EquipBox`（先每个非空槽一个 `UI["unequip_action"]` 按钮、再每件可装备物品一个 `UI["equip_action"]` 按钮，固定顺序 = 确定性可断言；一个都没有时给一行 `UI["equip_none"]` 而不是留空白）。**D-4b 起 `%EquipBox` 末尾再加每件恢复品一个「服用」按钮**（`enter` 另收 `context.consumables` = `[{id, display_name, heal, usable}]`，Main 已剔干净墓碑键/非消耗品/无效果的消耗品）：`usable == false`（气血已满）→ 文案换 `UI["consume_full"]` 且 `disabled = true`，**按钮仍摆出来**（同未解锁 build 的处理）。**刻意不新开一区**：世界屏内容早已高于可视区，新开一区要多一个标题 Label 且触 `%Box` 的结构 drift 门，而「随身带的药」本就属于行装；固定顺序（卸下 → 配上 → 服用）= 确定性可断言。按下只发 `equip_requested(item_id)` / `unequip_requested(slot)` / `consume_requested(item_id)` 交 Main 结算（**屏不查物品目录、不判可装备性**——那是内容规则，归 Main/loot_lab）。**S3 武学 + 强敌两区（2026-07-25）**：`enter` 另收 `context.builds`（`[{id, display_name, current}]`）+ `context.boss`（`{enc_id, display_name, tile_id, here, knockdowns}`）；`_refresh_build()` 渲染 `%BuildLabel`（`UI["build"]` = 在练那套的中文名）+ `%BuildBox` 每个候选一个 `UI["build_action"]` 按钮（在练的那个名字外再包一层 `UI["build_current"]` 标记——**它仍出按钮**，再点是幂等退化，同「已装备的物品仍列在配上表里」的既定处理）；`_refresh_boss(grid)` 渲染 `%BossLabel`（`UI["boss_here"]` / `UI["boss_elsewhere"]`，后者的 tile 中文名从**本屏已有的 grid** 查——屏本来就为展示装配了一次，不必让 Main 再装配一遍；grid null / 查不到 → 退回裸 tile id）+ `%BossFight` 按钮（`UI["boss_action"]`，`disabled = not here`——**按钮永远在**，让玩家知道这件事存在、且知道要去哪，不是藏起来）；`_boss` 为空 dict（Main 未下推 / 还没有进行中的游戏）→ 整区隐藏。按下只发 `build_requested(loadout_id)` / `boss_requested()` 交 Main 结算（**屏不判 loadout 合不合法、不认识 Reducer**）。**G1 参悟区 + build 门限渲染（2026-07-26）**：`enter` 另收 `context.learnables`（`[{id, display_name}]`）+ `context.learned_count`；`_refresh_learn()` 渲染 `%LearnLabel`（`UI["learn_status"]` = 已习得几门）+ `%LearnBox`（每本待参悟秘籍一个 `UI["learn_action"]` 按钮；一本都没有时给一行 `UI["learn_none"]` 而不是留空白，同 `equip_none`/`no_neighbors` 的处理），按下只发 `learn_requested(item_id)`（**屏不认识 ledger、不判「这本学没学过」**——那是台账规则，Main 已在 `learnables` 里剔干净）；`_refresh_build()` 对 `unlocked == false` 的候选改用 `UI["build_locked"]`（`%s（需参悟 %s）`）并 `disabled = true`（缺省 `unlocked` 视为已解锁 = 保持 S3 行为，Main 未下推该键时不会凭空锁死所有 build）。**D-2 气血显示（2026-07-26）**：`_refresh_day_and_vitals()` 把「第 N 天」那一行扩成 **`第 %d 天 · 气血 %d/%d`**（`UI["day_vitals"]`），血量读 `SkeletonGameState.player_hp` / **`player_hp_max`（不是 `stats.hp`——拿当前血当上限则比值恒为满血，正是 D-2 要修的坑）**；力竭（`not SkeletonGameState.can_act`）追加力竭提示（力竭优先）、否则 `is_wounded` 追加 `UI["hp_wounded"]`（阈值判据在 `SkeletonGameState.LOW_HP_BP`，屏不自己定阈值）。**D-13 力竭改口 + 分两档**：旧文案 `（力竭，再战必败）` 在当时是诚实的（0 血确实每场必败），但它同时在说「不打就没事，在这儿刷是安全的」—— 而当时 0 血**确实**还能自由出行/搜刮。现在力竭 = 做不了任何消耗世界资源的动作，故文案说的是「动不了」而不是「打不赢」，且**按行囊里有没有真能回血的东西分两句**：`UI["hp_spent"]`（`（力竭，无法行动 · 服药方可再行）`）与 **`UI["hp_dead_end"]`（`（力竭，无法行动 · 行囊无药，此局已成死局，只能重开一局）`）**。分界判据 = 私有 `_has_cure()`（扫 Main 已下推的 `consumables` 里有没有 `heal > 0` 的一项，**不新开 context 键** → `shot_runner` 零改动）。**刻意不写模棱两可的鼓励话**（「去找点药吧」）：力竭且无药时玩家寸步难行、找不了任何东西，那是假希望；本项目诚实优先（同 D-2 当初把 0 血照实写出来）。门 `test_skeleton_main.test_a_spent_bag_with_no_medicine_is_named_a_dead_end`（变异钉：把两档合回一句 → 红）。**D-18 匪患披露 + 死局屏的退出口文案（2026-07-26）**：① 邻接按钮的模板从 `%s（%s）` 扩成 **`UI["neighbor"]` = `%s（%s · %s）`**，第三格是私有 `_bandit_text(tile)` —— 按 `SkeletonGameState.bandit_disclosure(tile.visibility)` 分三档取 `UI["bandit_hidden"]` / `BANDIT_BAND_TEXT[bandit_band(...)]` / `UI["bandit_exact"] % bandit_percent(...)`，几率取 `SkeletonGameState.tile_ambush_bp(tile)`。**屏不定任何阈值、也不判「这一格会不会掷骰」**（三条判据全在 GameState，见其 D-18 条），中文全部经 const 表。**不新增 context 键**（从既有的 `state` 现算，同 D-2 的气血行）→ **`shot_runner` 零改动**（D3 纪律：往世界屏加区 = 往 `world_context` 加键；这里连键都不必加）。② `_refresh_day_and_vitals()` 末尾按同一个 `dead_end` 判据设 **`%Back` 的文案**（`UI["back_dead_end"]` = `返回菜单（此局已成死局 · 去开新的一局）`，否则 `UI["back"]`）—— **两个分支都写**，不是只在死局分支单向覆盖（`_refresh` 今天只在 `_ready` 里跑一次，但单向覆盖会给「将来改成状态变化时重刷」留一颗回不去的按钮）。**改 `%Back` 而不是新造一颗「重开一局」按钮**：`%Back` 在 `%Box` 之外（`BOX_CHILDREN` 那 21 项不含它）→ 零结构 drift、零布局增长；而一键、无警告、直接毁档的重开按钮会放大 D-15 记的那条代价（「新游戏」无确认覆盖旧档），且等于替用户拍板了 STATUS 顶部那张 A/B/C 表里的候选 A。门：`test_world_screen.test_neighbor_buttons_disclose_the_ambush_risk`（变异钉②）· `test_the_disclosure_gets_sharper_as_the_place_gets_more_familiar`（变异钉③，**比的是剥掉可见度词之后的披露那一段** —— 直接比整串按钮文本是假门，`未知`/`粗知`/`明知` 三个词本来就不同，披露恒为同一句也照样三三不等）· `test_the_dead_end_screen_says_where_the_way_out_is`（变异钉④，**带正反对照**：还动得了的那一屏须仍是「返回」，否则「无条件写长文案」也能全绿）· `test_the_neighbour_panel_separates_the_roads_a_player_actually_has`（**玩家价值那一问**：站在第一个真有得选的路口，三条路须给出三句**不同**的披露）· `test_longest_neighbor_button_is_measured`（横向余量）· `test_skeleton_main.test_the_first_world_screen_a_player_sees_already_discloses_the_only_road_out`（端到端）。**X6 勉强起身按钮 + 力竭文案从两档拆成四档（2026-07-29）**：① `.tscn` 的 `%Box` 里**新增一个节点** `Rally`（Button，`visible = false`），**紧跟 `DayLabel` 排在上半段** —— `%Box` 直接子节点因此 **21 → 22**（`BOX_CHILDREN` 那道冻结清单门跟着改了一次，这正是它存在的意义：加区块不是错，但必须是显式决定）。**为什么必须在上半段**：玩家倒下的那一屏，它是**唯一按得动的世界动作**，排到折叠线以下等于让他滚动去找他唯一能做的事（D-21 立项时那个病灶的原型）；**为什么不能像 D-4b 的「服用」那样塞进既有 `%EquipBox` 省一个节点**：那一区在下半段、恒在折叠线以下。**布局零增长**：隐藏的子节点不参与 `VBoxContainer` 的最小尺寸计算 —— 实测新游戏内容最小高仍 **488px**、带一瓶药仍 **496px**、`%Back` 底边仍 **y=356**、「可去之处」首颗按钮顶边仍 **y=68**（折叠线 332），四个数与 X6 之前逐值相同。② `_refresh_rally()`：`visible = not can_act`（**只在倒下那一刻出现**，与本屏其它按钮「永远摆着、按不动就 disabled」的既定处理**故意不同** —— 那条纪律要解决的是「藏起来会让玩家以为这游戏没有这个系统」，而「起身」只有倒下的人才需要知道它存在，常驻等于在满血那一屏摆一颗永远灰着的自伤按钮）；可起身 → `UI["rally_action"]`（**把价钱写全**：折损多少 + 含这次还剩几次，读 `COLLAPSE_HP_MAX_COST`/`rallies_left`）、可按；折到底 → `UI["rally_floored"]` 且 `disabled = true`（**按钮仍在**，同未解锁 build / 满血服药的处理）。判据全在 `SkeletonGameState.can_rally`，屏不自定阈值。**明码标价是这颗按钮存在的全部理由** —— 自动扶起来也能满足「恢复到最低可行动状态」，但那样代价就发生在玩家看不见的地方；写在按钮上等于每一次都要他知情同意一次。③ 力竭文案**从 D-13 的两档拆成四档**（两个自变量：有没有药 × 起不起得来）：`hp_spent_rally`（有药+能起身，两条路都摆出来、**不替玩家排序**）· `hp_spent_rally_only`（无药+能起身，**这一档在 X6 之前根本不存在**，而它此前会被说成「死局」—— 那是假话，且是会让玩家关掉游戏的那种）· `hp_spent`（有药+起不来，D-13 原句）· `hp_dead_end`（无药+起不来 = **真死局**，才是 A/B/C 要接管的终局态）。`%Back` 的 `back_dead_end` 仍只挂在第四档。④ 气血行末尾多一格 **`UI["vitals_scar"]`（`· 旧伤 N`）= `SkeletonGameState.hp_max_scar`**（出生上限 − 当前上限），**没折损过就整格不挂**（恒为 0 的读数是噪音）；**排在伤药读数之前**（它注解上一格那个分母，伤药说的是行囊）；**死局那一档照挂**（`hp_dead_end` 一个字没提上限，不构成重复；而那一刻「这一局一共亏了多少」是玩家唯一还能带走的信息）。**最长气血行实测 546px**（可用 628px，行高 12px 未换行）—— 仍是死局那一行，因为它的旧伤取最大值 96。**零新增 context 键** → `shot_runner` 一个字不改（同 D-2 的气血行、D-18 的匪患披露）。门：`test_world_screen.test_the_rally_button_is_absent_until_the_player_actually_goes_down`（含「隐藏节点不吃布局」那条前提）· `test_the_rally_button_prints_the_price_and_how_many_are_left`（**差值形式**：第一次与第二次倒下必须说两句不同的话，挡住写死的剩余次数）· `test_the_rally_button_stays_visible_but_dead_once_the_cap_hits_the_floor`（**直接读 `disabled`** —— X3 实测过：`pressed.emit()` 不理会 `disabled`，走信号的 e2e 用例对这类退化逐条全绿；含「折到底+有药 ≠ 死局」的反向对照）· `test_the_four_tiers_of_being_down_each_say_their_own_thing`（四档互斥且四句不同）· `test_the_vitals_line_prints_what_standing_up_has_cost_so_far`。**Y3 预警（2026-07-30）**：气血行再多一格 **`UI["vitals_next_defeat"]`（`· 再败必添旧伤 %d`）= `SkeletonGameState.bruise_if_knocked_out_now`**，只在**玩家还站得住**（`can_act`）**且那个数 > 0** 时挂 —— 它是 Y3 那条机制改动（「谷底的败仗不再免费」）的**必要配件**：那条改动造出了一笔玩家事前看不见的钱，而 X3 的原则是屏负责让他**知道**代价、不负责替他**决定**（故出行按钮一颗都没 disabled）。**零新节点**（`%Box` 仍 22 个直接子节点），数与判据一律去问 `SkeletonGameState`（屏不复述那条算术）。**倒下之后不挂**：那时「再败」不是他面对的问题，且力竭那几档里最长的一行已占 546px/628px。**由此气血行有两个互斥的上界形态，此前只量了一侧**：力竭/死局侧 **546px**（Y3 未改）· 「站得住」侧含预警 ~~**420px**~~（`第 999 天 · 气血 1/96（重伤） · 旧伤 24 · 再败必添旧伤 23 · 伤药 9`），两条现在都由 `test_vitals_line_stays_a_single_line` 量着。门另有 `test_the_vitals_line_warns_that_the_next_defeat_will_leave_a_bruise`（三向对照：薄血挂 / 血厚不挂 / 倒下不挂）· `test_the_warned_number_is_exactly_what_the_defeat_really_costs`（**差值形式**：事先报的数必须恰好等于事后真掉的数，屏抄第二份规则即红）。**Y4 预警换算（2026-07-30）**：同一句在「这一败真会吃掉一次起身」时改用 `UI["vitals_next_defeat_rally"]`（`· 再败必添旧伤 %d（少一次起身）`），判据 `SkeletonGameState.rallies_lost_if_knocked_out_now(_state) == 1`（**屏一次除法都不做**）；那个数为 0 时（只有老档的非刻度上限会这样）退回裸句 —— 那一档说「少一次起身」是假话，`test_the_vitals_line_warns_that_the_next_defeat_will_leave_a_bruise` 有第四向对照钉着。**零新节点**（`%Box` 仍 22）、**零新 context 键**（`shot_runner` 一个字不改）。**布局实测（本次重量）**：内容最小高 **488px** / 带一瓶药 **496px** · `%Back` 底边 **y=356** · 「可去之处」首颗按钮顶边 **y=68**（折叠线 332）· 力竭/死局侧最长气血行 **546px** —— 五个数与 Y3 逐值相同；**只有「站得住」侧那条从 420px 长到 504px**（`第 999 天 · 气血 1/96（重伤） · 旧伤 24 · 再败必添旧伤 24（少一次起身） · 伤药 9`，可用宽 628px，行高仍 12px 未换行）。
  - **R10-11 `enter` 订正**：上面 WT7a 的“只收 `{state}`”是历史起点，不是当前键集。World 现另收 Main 下推的 `dead_end`，只存 `_dead_end`；footer 优先级 `dead_end > boss.completed > ordinary`，真死局首焦点落 Back，但地图/build 等只读面仍可读。屏不从 state/药目录重算死局，故与菜单不会漂成两套判据。
  - **WORLD-ESC-MENU-EXIT-REPAIR-1（2026-08-27）**：World 的 ordinary `ui_cancel`/Esc 与 `%Back` 共用既有 `_on_back_pressed()`，只发一次 `navigate_requested(SkeletonScreen.MENU)`，是纯导航意图：不改 canonical state/save，不消费 RNG，不推进天数，也不虚构 gameplay。无论 modal 是否打开，屏在发出任何可能换场景/释放节点的既有 intent **之前**，都必须趁 viewport 仍有效标记 input handled；不得在 callback 后再 dereference viewport/node。BuildPreviewOverlay 可见时仍拥有严格优先级：首个 Esc 只关闭该 modal、恢复 opener（若 opener 已失效则回既有首焦）并标记 handled，绝不导航；下一次 Esc 才走同一 MENU intent。`InputEvent.is_action_pressed` 保持 Godot 的 release/echo 抑制，故按键抬起和 repeat 不会双发。门：`test_world_ui_cancel_matches_back_once_and_leaves_fresh_state_unchanged`、`test_world_ui_cancel_is_pure_in_the_rally_1_of_72_wounded_state`、`test_world_ui_cancel_handles_input_before_menu_navigation_can_detach_the_screen`、`test_world_ui_cancel_closes_build_preview_before_navigating_and_restores_focus`；既有 `test_completed_world_back_is_a_safe_menu_exit_only` 继续守 `%Back`。
  - **P2 邻接按钮的第四格：回顾式战绩（2026-07-31）**：`UI["neighbor"]` 的模板**一个字没改**（当时仍是 `%s（%s · %s）`；**W-1 起是 `%s（%s · %s · %s）`**，见下面 W-1 那条），第三格由 `_bandit_text(t)` 与私有 `_tally_text(t)` 用既有的 `UI["equip_sep"]` 串起来 —— **故 `%Box` 子节点仍 23、`.tscn` 一个字节没动、纵向零增长**（实测新游戏内容最小高仍 **488px**、「可去之处」首颗按钮顶边仍 **y=68**、`%Back` 底边仍 **y=356**、折叠线仍 **y=332**，四个数与 R2 逐值相同）。**三档，且两种「零」必须是两句话**：`tally_untested`（`SkeletonGameState.battles_fought(state) == 0` = 一场没打过，**第一次路过时它就是这句 —— 这条通道的诚实边界写在屏上，不藏在注释里**）· `tally_no_win`（打过仗、但这一格名册里一个都没放倒）· `tally_wins`（`曾放倒 %d 人次`）。**两道闸各有各的理由**：`_tally` 里没这个 tile → 那条路上根本没人拦你（清河镇）；可见度 `BANDIT_HIDDEN` 档 → **与匪患共用同一道闸**（战绩本身不必藏，要藏的是它顺带承认的「这一格有人」——`unknown` 那一档连「匪患不明」都还在说「我不知道」）。**屏一次算术都不做**（人次求和与跨遭遇去重在 `SkeletonMain._tile_tally`，分档判据在 `SkeletonGameState`，同 `_bandit_text` 的既定分工）。**行宽实测**：最长邻接按钮 `黑风寨山脚（明知 · 匪患 100% · 曾放倒 29997 人次）` = **320px**（可用 628px，**余量 308px**），枚举 7 格站位 × 3 档可见度 × 6 档人次量级（一场未打 / 0 / 1~4 位数）= 126 屏；行高仍 20px 未换行。门 `test_world_screen.test_the_tally_on_a_road_equals_the_knockdowns_the_state_really_holds`（**出口判据·差值形式**，84 屏 144 颗按钮，期望值走**原始 JSON 独立路径**）· `test_never_having_fought_does_not_read_like_never_having_won`（两种零不是同一句）· `test_the_number_moves_with_knockdowns_and_with_nothing_else`（动 `wins`/`losses`/`loss_streak` 屏上一个字不许变）· `test_a_face_you_meet_on_two_roads_is_counted_once_per_road`（去重 + 跨格同名，样本从真实内容里现找）· `test_a_road_with_nobody_on_it_keeps_quiet_about_records`（两道闸）· `test_a_real_fight_moves_the_number_on_the_button`（**整条真路径**：`world_battle_setup → battle_context(resolve) → advance_after_battle` → 屏，那个数必须恰好等于这场仗真放倒的人数）· `test_the_road_that_has_beaten_you_every_time_stays_pressable`（**X3**：写着「你没在这儿赢过」的那条路照样按得动）。
  - **D-13 四组按钮的力竭 `disabled`**：邻接移动按钮 · `%Scavenge` · 作恶按钮 · `%BossFight`，判据一律 `SkeletonGameState.can_act`（与结算层那四道闸同一个，屏不自己定 hp 阈值）。**按钮仍在、只是按不动**（同未解锁 build / 不在 boss 格的既定处理）——路不能凭空消失，玩家要知道世界还在那里、只是此刻他走不动。**V-1b（2026-07-31）起「可搜」与「已搜过」两档各带一个数**：`UI["scavenge_ready"]` = `此地可搜（搜过之后须隔 %d 天）`（**按下之前**就写出这一次的价钱）、`UI["scavenge_done"]` = `此地已搜过（第 %d 天可再搜）`；两个数分别去问 `SkeletonGameState.scavenge_cooldown_days` / `scavenge_ready_day`，**屏一次算术都不做**，且与按钮 `disabled` 判据（`can_scavenge` 自己就是拿 `scavenge_ready_day` 判的）**同源**。**零新节点、零新 context 键**（`shot_runner` 一个字不改）。**最长「行囊」行实测 294px / 可用 628px**（枚举基底：天数 4 档含越界样本 9999 × 行囊件数 4 档 × 可搜/冷却中 两态 = 32 屏，行高仍 12px 未换行）。门：`test_world_screen.test_v1b_the_loot_line_prices_a_day_before_you_press`（差值形式：第 0 天 vs 磨了 44 天）· `test_v1b_the_day_the_screen_promises_is_the_day_the_button_wakes_up`（**两侧都是真的**：一侧是屏渲染出来的那个数字，另一侧是把 `current_day` 推到那前后各一天之后按钮自己的 `disabled`）· `test_v1b_loot_line_stays_a_single_line`。
`%LootLabel` 的状态槽多一档 **`UI["scavenge_spent"]`（`力竭，搜刮不动`）且优先于既有三档**：那三档说的是「这地方有没有东西可搜」，显示成「此地今日已搜过」在力竭时是**假话**（明天来还是搜不动）。**布局零增长**：全部塞进既有节点，`%Box` 直接子节点仍是 21 个、新游戏内容最小高仍是 488px、`%Back` 底边仍是 y=356（D-13 实测）。**塞进既有那一行、不新开区块**：世界屏内容早已高于可视区（G1 后实测 488px vs 可用 352px），新开一区就再顶掉一行；**实测加了气血之后内容高仍是 488px、最长那行（`第 999 天 · 气血 0/120（力竭，再战必败）`）宽 246px < 可用 628px、行高 12px 未换行**——三条都由新建的 `test_world_screen.gd::test_vitals_line_stays_a_single_line` / `test_showing_vitals_costs_zero_layout_height` 守着。**v1 无恢复通道是刻意的**，故这两档提示是玩家唯一的预警。
  - **行装按钮的词条名 + 按槽分组（V2，2026-07-30）**：`_refresh_equip()` 在 `_equippables` 的 slot 变化处插一行组标题 Label（`UI["equip_group"]`「主手：」），「配上」按钮文案不再带槽名；`_preview_text()` 末尾那一截多出词条 —— 得（`stat_perk_gained`）/ 失（`stat_perk_lost`）/ 得失成对时合成一截（`stat_perk_swapped`「词条 A→B」）。**屏侧一个 `status.*` 字面量都没有**：名字由 Main 从 combat 的 `StatusDef.display_name` 翻好放进 `display_name`，屏只用 `loot_sep`（「、」）串起来。**分组也不是屏的决定**：顺序由 `SkeletonMain._equip_choices` 按 `LtInventory.EQUIP_SLOTS` 排好，屏只在 slot 变化时插标题 —— 故 Main 那边一旦漏排，屏上会出现**重复的组标题**（看得见），而不是静默失效。理由、读数、门与变异钉全在 `SkeletonMain` 那条 V2 条目。
  - **速度那一步的注脚（S1，2026-07-31）**：`_refresh_equip()` 在 `%EquipBox` **最前面**插一行 Label（`UI["equip_speed_note"]`），**条件 = 本屏至少有一颗按钮的 `stat_preview.changes` 里含 `speed`**（`_any_step_changes_speed()` / `_preview_changes_speed()`，判据只读 Main 已下推的那份预览 —— 屏不另算一遍，否则会出现「有速度数却没有注脚」或反过来）。**零新 context 键** → `shot_runner` 一个字不改。**屏为什么只说得到这个程度**（缺 combat 一个「把 `EncounterSetup` 变成开局出手序」的公共入口）、**为什么句式是「可能……也可能……」**、**为什么是区级一行不是每颗按钮挂一截**（行宽真上界 602px / 可用 628px，余量 26px），三条理由全在 `SkeletonMain` 那条 S1 条目与 `SkeletonBattleLog.UI["equip_speed_note"]` 上方的注释里。
  - **行装按钮的属性预览（Z4，2026-07-30）**：`_refresh_equip()` 给每颗「配上 …」/「卸下 …」按钮的文案**末尾**接一截 `_preview_text(stat_preview)`（`配上 老铁剑（主手） · 攻 24→32 · 速 14→13`）。**屏一次算术都不做** —— `{changes, statuses}` 由 Main 用 `augment(之后) − augment(之前)` 算好下推（见 `SkeletonMain` 那条），本屏只查 `SkeletonBattleLog.STAT_TEXT` 拼串，同 `_bandit_text` 只查表不定阈值、`consume_waste` 的浪费量由 Main 算的既定分工。三档输出：**空 dict = Main 算不出来 → 退回原文案**（不编数）· **空 changes = 真的一位不变 → 明说「属性不变」**（沉默会被读成「屏还没算」）· 否则逐项列出（按 `LtItemDef.STAT_MOD_KEYS` 序）+ 词条条数。**「配上/卸下」一颗都不 `disabled`、也不重排**（X3 原则：让他知道代价，判断留给他 —— 与「会浪费的服药按钮照样可按」是同一条）。**零新节点、零新区、纵向零增长**（加的是按钮上的字）。
  - **「武学」那一行末尾的秘籍出处（Y1，2026-08-01）——`world_context` 第 15 个顶层键 `manual_trail` + 第五份注入目录 `loot_tables`**：`%BuildLabel` 的文案从 `UI["build"] % 在练那套` 扩成它再接一截 `_trail_text()`，形如 `武学：通用·拳掌刀飞刀 · 那几本秘籍出在 破庙（路上 4 天），那儿的收获里 30% 是你缺的`。**零新节点**（`%Box` 仍 25 个直接子节点，`BOX_CHILDREN` 一位不动）· **零布局增长**（488 / 496 / 1182 · 「可去之处」首按钮 y=68 · 候选区 y=204..246 · `%Back` y=356 逐值不变）· **`.tscn` 零字节**。
    - **病灶**：G1 的三颗灰按钮写着「（需参悟 雷音拳谱）」= **要什么**，而全游戏说得出**在哪**的只有 Q-3 的 `echo_manual_source`，它的判据 `reachable_here` **只在玩家已经站在破庙/石佛崖上时才开口** —— 清河镇离破庙 4 天。charter 那句「愿意**去刷一个地点**」的第一个动词在屏上是空的。
    - **构造点**：`SkeletonMain._manual_trail(state, item_defs, loot_tables)`，三种返回**互斥且穷尽** —— `{}`（没有进行中的游戏 / 四套全解锁 / 世界装配失败 / **目录未注入** / **脚下这一格就是出处**（让位给 Q-3）/ 出处一格都到不了）· `{"in_bag": N}`（那几本里有 N 本已在行囊、只差参悟；**0 天，故它优先于出处**）· `{tile_id, display_name, days, table_id, chance_bp, chance_percent}`（最近的那个出处，候选按 `(天数, tile_id, table_id)` 排序取第一 = 确定性）。**屏一次算术都不做**：取 min、最短天数、加权占比、取整（`SkeletonGameState.percent_ceil`）全在 Main。
    - **`percent_ceil`（Y1 从 `bandit_percent` 抽出来的）**：万分比 → 无符号百分比、非零向上取整。`bandit_percent` 现在只是它的别名（行为逐位不变）。屏上三处百分数（匪患 / 元素抗性 / 秘籍出处）由此共用**一条**取整规则。
    - **`travel_days_from(grid, from_id) -> {tile_id: days}`（公共面，static；R10-NATURAL-SLICE-1 去重）**：从某一格到每一格的天数逐格调用 `TravelResolver.quote`，只取其 `days_elapsed`；不再持有第二份寻路/计价算法。规则仍为只按「进入」的那一格累加、起点不计，quote fail-loud 的目的地不进入结果。
    - **两行的分工写成了一条会红的门**：只要还有练不了的武学，七格里每一格**恰有一处**告诉玩家秘籍在哪（站在出处上 = Q-3 的「就出在此地」，站在别处 = 本行）。**两边同时闭嘴与同时开口都会红**，而两行各自的门都看不见这件事（`test_world_screen.test_exactly_one_line_tells_the_player_where_the_manuals_are`）。
    - **为什么塞进既有那一行而不是新开一个常态隐藏节点**（本仓那四次都走的是后者）：那四个在它们该出现的那一屏之外全是隐藏的、零布局成本；**本行恰恰要在新游戏第一屏就出现**，新开节点会把内容最小高 488 → 504，而本仓有**四条**既有的门拿 `488.0` 当读数（X6/Q-3/Q-4/D-21），**那四条守的是别的功能「隐藏节点不吃布局」这条性质**。宽度量下来够：今天 **510px**、构造上界 **564px**（可用 628px，余 64px，有行宽门钉着）。
    - **门（本棒新增 10 条）**：`test_world_screen` 9 条（七格逐字 golden · 恰一处开口 · **天数差值门**（穷举全部简单路径 + 真调 `move_to` 两条独立侧）· 换四份内容（空目录 / 抽掉破庙两条通道 / 改脚程 / 改权重）· 占比按真权重算 · 占比随已学功法缩小 · 行囊里已有书时改口 · 与 Q-3 那行常量的 drift · 行宽）+ `test_skeleton_main` 1 条（**端到端**：按下「新游戏」的那一屏逐字，挡「`_goto_world` 漏传第五份目录」——那不会编译红）；另有 `test_shot_runner` 1 条断言（截图工具那份 `manual_trail` 非空，挡 D3 那个「留档与游戏分叉」）。
  - **「强敌」那一行末尾的战绩（AP1，2026-08-02 —— 让「你打赢过这个 boss」第一次在屏上留下痕迹；零新节点、零新状态）**：`_refresh_boss()` 在既有 `%BossLabel` 文本末尾接一格 `UI["boss_cleared"]`（` · 曾放倒 %d 人次`），数取 `context.boss.knockdowns`（Main 已求好和，**屏一次算术都不做**，同 `tally` 的分工）。`%Box` 子节点仍 **25**、`world_context` 顶层键仍 **15**（本键在 `boss` 这个既有子 dict 里）→ **`shot_runner` 一个字节都不用改**。
    - **由来**：阶段报告 §〇 第 3 条「破庙那个 boss 打赢之后什么都不会发生」每一版都写着。**A 段实测把这句话砍成两半，两半答案相反**：状态那一半**六棒前就成立了** —— `_outcome_deltas` ③ 把 `npc.qinghe.boss_jingang` 从 `outcome.casualties.enemy` 落进 `record.defeated`（`game_state.gd:986-1006`），`test_skeleton_main.test_beating_the_boss_is_recorded_in_state`（`:2852`）拿一场真战斗钉着它；**不成立的是「屏上看得见」那一半**（`_tile_tally` **刻意**不收 boss，`%BossLabel` 打没打倒过逐字相同）。**故本条是「接上」不是「发明」。**⚠️ 常被转述成「`BOSS_ENC` 在 state 里连一个记账位都没有」的那句话（`game_state.gd:389`/`:404`）说的是 **`BATTLE_SPOILS`（掉表）**那一位，**不是战绩那一位** —— 两者在源码里隔着 600 行。
    - **它一位状态都不加**（这是本条能落地的全部原因，不是措辞）：`world_context` 是纯查询，不进 state、不产 WorldDelta、不动 `STATE_KEYS`/`RECORD_KEYS`/`SCHEMA_VERSION`/存档迁移链 ⇒ **`StateHash` 逐位不变、一切 `--loopsim` 留档的 `final_hash` 一位不动**（实测见 `reports/ap1_boss_win_shows_on_screen.md`）。**真加一位记账位**（如 STATUS 记的 `record.faced`）要 bump schema + 迁移器 + 旧版 fixture（且 `core/save_manager.gd` 不在本棒 owns）**并让每一格 `final_hash` 全变** —— 那正是 GG1 撤回冷却时的同一条判据。
    - **量法与 `_tile_tally` 同源，一条口径都不新发明**：`SkeletonWorldEncounter.enemy_roster(BOSS_ENC)`（模板内已去重）→ 逐个 `SkeletonGameState.times_defeated` 求和。故单位是**「人次」**（`defeated` 记的是被放倒的敌方**单位**数、不以整场胜负为门）——今天 boss 那一场敌方只有一个单位，这个数事实上就是「你放倒过他几次」；内容将来给他配随从，措辞不用改一个字仍然为真。
    - **⚠️ `0` 刻意不印，而这是判据不是省字**：`record` 里**没有**「你挑战过 boss 几次」这一位（败绩只有 `losses`/`loss_streak` 两个**整局**计数），故 0 分不出「还没去过」与「去了打不过」—— 而这两种零要玩家做的事完全相反。P2 那一格靠 `battles_fought` 把两种零撬成 `tally_untested`/`tally_no_win` 两句话；**本区撬不开，故它闭嘴，不编第三句。**
    - **⚠️ 它不挂 `here` 那道闸**（与 `%BossExposureLabel` 分道，理由是判据不是口味）：那一行挂闸是因为它说的是**破庙那一格的内容**（对没走到跟前的人还不是他探明的事）；本格说的是**你自己干过什么**，那件事在清河镇也不是秘密。**主语不同，披露口径就不同。**
    - **⚠️ 它一个字都不说「通关 / 结局 / 达成」**：屏说得出的只有「这件事发生过几次」，而「所以你赢了这个游戏」是一次**尚未做出的设计决定**（阶段报告原话：「这不是漏做，是还没设计」）。本条刻意不引入任何终止语义 —— 同 `boss_exposure_blind` 那条「说不出就不说」。
    - **接在既有那一行而不是新开节点，两条理由都是重量出来的**（AM1 立的「先量再决定」，故没有照抄 Q-4 的结论）：① **量得下** —— 那一行自己 192px、接上之后仍远在**实测**可用宽 620px 以内（Q-4 那次不接，是因为**它那一整句**接上要 606px、真余量只剩 14px，那是那一句的读数不是这一行的）；② **主语相同** —— 上一句刚说完「强敌：<名>」，新开一行就得把名字再写一遍才说得清主语（Q-4 那一行是主语从「你身上」换成「他身上」才必须独立）。
    - **门（`test_world_screen` 4 条 + `test_skeleton_main` 1 条）**：`test_the_boss_line_says_nothing_until_you_have_actually_put_him_down`（三向：新游戏不印 / 打赢过印 / **打过仗但没放倒过仍不印** —— 第三向挡的正是「拿 `battles_fought` 或 `wins` 当分子」这类错接线）· `test_the_boss_line_counts_the_same_way_the_tile_buttons_do`（**期望值走 `record.defeated` 原始表**，不调被测那条求和）· `test_the_boss_record_shows_wherever_you_stand`（在场/不在场两屏都印 —— 挡「顺手挂上 `here` 闸」）· `test_the_boss_line_with_the_record_is_measured`（横向余量，分母走 `_usable_width` 实测）· `test_skeleton_main.test_the_world_screen_admits_it_after_you_beat_the_boss`（**端到端**：真按「挑战」打赢 → 回世界屏 → 那一行改口，且 `StateHash` 之外一位不加）。
    - **`%Box` 的区块顺序（D-21，2026-07-26）——它是这一屏的公共形状，故写进 CONTRACT，不是排版细节**：`[DayLabel, WantedLabel, HereLabel] → [NeighborsTitle, NeighborsBox] → [LootLabel, LootFound, Scavenge] → [BossLabel, BossFight] → [EquipTitle, EquipLabel, EquipBox] → [LearnTitle, LearnLabel, LearnBox] → [BuildTitle, BuildLabel, BuildBox] → [CrimeTitle, CrimeBox]`（21 个直接子节点，数量与 D-18 逐个相同，**只换了序**；`%Back` 仍在 `%Box` 之外的底栏）。**此后五次显式加节点**：X6 `Rally`（21→22，紧跟 `DayLabel`）· R2 `ExposureLabel`（22→23，`HereLabel` 与 `NeighborsTitle` 之间）· **Q-3 `HereEchoLabel`（23→24，紧跟 `HereLabel`）** · **Q-4 `BossExposureLabel`（24→25，`BossLabel` 与 `BossFight` 之间）** · **DEMO-V1-PREP-1 `BossPreparationLabel`（25→26，`BossExposureLabel` 与 `BossFight` 之间）**。前三个条件节点在无话时隐藏；准备摘要只在 boss 当前格出现。冻结清单与真实 640×360 几何门在 `test_world_screen.BOX_CHILDREN` 及 prep 专属 tests。
    - **X1（2026-08-01）第一次换序（不是加节点）：`[BuildTitle, BuildLabel, BuildBox]` 从下半段第 9 位挪到上半段末位**（`BossFight` 与 `EquipTitle` 之间），节点数仍 **25**。今天的完整次序 = `[DayLabel, Rally, WantedLabel, HereLabel, HereEchoLabel, ExposureLabel] → [NeighborsTitle, NeighborsBox] → [LootLabel, LootFound, Scavenge] → [BossLabel, BossExposureLabel, BossFight] → [BuildTitle, BuildLabel, BuildBox] → [EquipTitle, EquipLabel, EquipBox] → [LearnTitle, LearnLabel, LearnBox] → [CrimeTitle, CrimeBox]`。
      - **病灶（实测，不是推的）**：武学区被分进下半段靠的是「与参悟成对 · 两者都是低频」两条**非分界判据**的理由，而 D-21 自己立的分界判据是**「这一区会不会随行囊变长」** —— 武学区**不会**（按钮数恒等于 `SkeletonGameState.BUILD_CHOICES.size()`）。后果按行囊里可装备的件数实测（折叠线恒 y=332）：**0 件** 标题 y=268 / 候选区 **300..342（第二行两颗被裁）** · **1 件** 标题 y=304 / 候选区 **336..378 = 一颗都看不见** · **2 件** 标题 y=326 也出线。而新玩家**第一颗按得动的按钮**（清河镇「就地搜刮」）掉的 `loot.qinghe.market_common` **保底给一件 `item.curio.zhenlei_fu`（镇雷符，trinket 槽，**同样可装备**——NN1 `7d818eb` 起；原为 `item.weapon.old_iron_sword`，因它对 boss 值 +43pp 而被换掉，**而「保底是可装备物」这个前提正是换成 curio 槽的首要理由，故本段结论不变**）** → **这一区只在玩家什么都还没做的那一屏可见，他做的第一件事就会把它推出视野**，而「换一套 build」是 `PROJECT_CHARTER.md` 核心乐趣验证句里点名的四个动作之一。
      - **搬上来不违反 D-21 的推论**（「任何新的**可变长度**区块只准加在下半段」）：它不是可变长度区块。搬完后上半段仍全是定长节点，「可去之处」首颗按钮顶边 **y=68 一位没动**（三种行囊状态同值，D-21 那条门原样绿）。**新位置紧跟「强敌」是有理由的**：两区连起来读正是 charter 那句话 —— `强敌身上：金刚不坏（罩门畏雷） 畏雷 -100%` → `武学：… · 元素一击·奔雷破罡（需参悟 雷音拳谱）`。
      - **参悟与武学的因果不靠相邻维持，靠既有的重建路径维持**：按下「参悟」→ Main 重建世界屏 → 新的一屏从顶端开始 → 刚解锁的那颗「改练 …」亮在折叠线以上（同 R2 那条闭环论证）。
      - **布局读数（X1 实测）**：「武学」标题顶边 **y=172** · 候选区 **y=204..246** —— **三种行囊状态（空 / 一瓶药 / 满目录）同值**。内容最小高 **488 / 496 / 1182px** 三个数**逐值不变**（换序不改总高，正是 D-21 那条「不能拿高度量这件事」的原话）。
      - **门（本棒新增，两道）**：`test_world_screen.test_switching_your_build_sits_above_the_fold`（**验收核心**：三种行囊状态下逐一断言标题底边与**每一颗**候选按钮的底边 ≤ 折叠线，且三个标题顶边同值。变异钉：把三个 `Build*` 节点搬回 `LearnBox` 之后 → 红）· `test_the_build_section_is_the_same_length_no_matter_what_is_in_the_bag`（**它是上一条的许可证**：按钮数恒 = `BUILD_CHOICES.size()`。哪天候选表变成随进度长出来的，本条当场红，提醒的正是「那就得搬回下半段」）。
      - **⚠ 顺带修掉一处「读了退化值还报绿」的量法**：`test_world_screen._force_layout`（同步强制排版）此前**只跑一遍前序遍历**，而 `HFlowContainer`（`%BuildBox`）的最小高**依赖自己的宽度**，父容器排到它时它还没有宽 → 那一趟给它的高是 **0**，它下面每个节点被上提 42px。X1 的坐标门**第一次跑就是绿的，而它量到的是 `y=204..204` —— 高度为 0 的容器永远在折叠线以上**。修法：`_force_layout` 跑**两遍**（第二遍时最小高缓存已刷成 42，与「等 2 帧」量到的几何逐值相同）+ 坐标门另加一条前提断言直接钉 `%BuildBox` 的高 > 0，排版没排到位时先红。D-21 那条门躲过这个坑纯属运气（`%NeighborsBox` 是 VBox，最小高与宽无关）。
    - **病灶**：D-21 之前「可去之处」是**最后两个**节点，而内容最小高 **488px** vs 折叠线 **y=332**（`%Scroll` 可视区底边，= 352px 可用高再减掉底栏与间隔）→ **它恒在折叠线以下**。「去哪」是玩家**每一回合必做**且**唯一推进天数**的动作，他却每次都要滚过装备/参悟/武学/作恶才找得到。**这一屏的信息层级把最常用的东西放在了最不容易够到的位置。** 附带后果：D-18 的匪患披露做完了、数据也对，**却一张截图都拍不到**（截图不滚动，D-19 实测重产的两张与三轮之前逐字节相同）。
    - **分界线 = 「这一区会不会随行囊变长」**。上半段（`DayLabel` … `BossFight`）**全部固定高度**，故「可去之处」首颗按钮的顶边恒为 **y=68**——**三种行囊状态（空 / 一瓶药 / 装下整个 30 件目录）读数同值**，位置不随进度漂移。**R2 补一条限定**：上半段两个常态隐藏的节点（`Rally` / `ExposureLabel`）出现时各把它下推一行——`ExposureLabel` 显示那一屏实测 **y=84**（+16 = 12px 行高 + 4px 间距），仍远在折叠线 y=332 以上，且**三种行囊状态那条「同一个 y」仍然成立**（穿没穿装备与行囊里有什么是两个自变量，那三屏都没穿）。**恒为 y=68 这句话的准确说法是「不随行囊漂移」，不是「永远是同一个像素」** —— 条件出现的固定高度节点不破坏这条性质要守的东西（每回合必做的那件事不用滚动就够得到），但把它写成一个像素常数会在下一个隐藏节点出现时假红。下半段（`Equip*` … `Crime*`）长度随行囊/进度变化（满目录时 25+ 个按钮），允许滚动。**推论（这条比顺序本身更该记住）：任何新的可变长度区块只准加在下半段**，否则「可去之处够得到」就重新变成「行囊碰巧还空着」的侥幸。
    - **每一块为什么在那儿**（逐条理由写在 `world_screen.gd` 类注释）：天数气血 = 每回合第一件要读的事（有限预算 + 力竭决定下面每颗按钮按不按得动）· 通缉 = **「去哪」的直接输入**（wanted 档位 + 目的地 law_heat 决定会不会被追捕）· 所在 = 选路的原点，与「可去之处」构成「你在 X → 可去 Y、Z」一对 · **可去之处 = 唯一无条件、每回合都在的动作**（搜刮/行装/强敌全是条件性的）· 搜刮 = 同为高频但条件性（此地可能没掉表 / 今日已搜过），且那一行带「行囊 N 件」正好引出下半段 · 强敌 = 固定两节点且**说的是一个去处**，与出行决策同类 · **武学（X1 起在上半段末位）= 定长区**（按钮数恒 = `BUILD_CHOICES.size()`），紧跟强敌因为两区连起来读正是 charter 那句「为了打一个 boss……换一套 build」 · 行装（含服用）= 下半段最常用（受伤就嗑药）· 参悟 = 拿到秘籍才有得学、长度随行囊变（0~4 颗按钮）；~~参悟 → 武学 = **一对因果**，必须相邻且按此序~~ **X1 订正：那条因果不靠相邻维持**（参悟之后 Main 重建世界屏、新的一屏从顶端开始，刚解锁的那颗「改练 …」当场亮在折叠线以上），而**把定长区钉在变长区后面 = 让定长区的位置随行囊漂移**，正是 D-21 那条推论要防的事 · 作恶 = 可选玩法、频率最低、唯一「主动给自己找麻烦」的动作。
    - **门（本棒新增，两道）**：`test_world_screen.test_where_to_go_next_sits_above_the_fold`（**验收核心**：三种行囊状态下逐一断言首颗邻接按钮的**坐标**——顶边 < 折叠线、底边 ≤ 折叠线、且三个顶边同值。变异钉：把 `.tscn` 顺序改回 D-21 之前 → 红，红字直接说「可去之处在折叠线以下」）· `test_the_context_a_player_needs_comes_before_the_choice`（`DayLabel`/`WantedLabel`/`HereLabel` 的索引须小于 `NeighborsTitle`——**位置门单独立不住这条**：把整块搬到最顶上、连气血都排到它后面，位置门照样全绿）。
    - **⚠ 为什么不能拿高度/数量量这条性质**（本条最容易写成假门的地方）：重排**不改变**内容总高（子节点一个不多一个不少，实测 488/496/1098 三个读数重排前后**逐值相同**），故任何「总高 < 某值」的断言永远不红；而 `BOX_CHILDREN` 那道 drift 门虽是**有序**比对、换序确实会红一次，它的红字却只说「清单漂了」，**不说「可去之处掉到折叠线以下了」**——那正是本仓库反复栽的「门看起来在守、但给不出信号」。故这条性质有自己的坐标门，drift 门只负责让换序成为一次**显式的决定**。
  - **布局（G1 改）**：`.tscn` 结构由 `Margin → Scroll → Box` 变成 **`Margin → Outer(VBox) → [Scroll(expand, follow_focus) , Back]`** —— `%Back` **移出滚动区**钉在底栏（内容再长也按得到，`2b92b00` 那次事故正是它被顶出屏外），`Scroll` 开 `follow_focus`（键盘/手柄焦点移到屏外按钮时视图跟随）。两条性质由**新建的布局门 `test_world_screen.gd`** 守（headless 量真几何：640×360 SubViewport + 同步强制排版，**不 await**——GUT 的 push_error 归属在 await 挂起期间不隔离，会造成「单跑绿、全量红」）。返回按钮同其余屏发 `navigate_requested(MENU)`。
    - **R10-07 首焦点与可见 intent 下界（R10-09 接地图；DEMO-V1-USABILITY-2 / PREP-1 / RECOVERY-1 订正）**：`_ready` 必须先 `_refresh()` 建好 product map、把 `%Scroll.scroll_vertical` 归零，再从现有控件里取首个 visible + enabled + focusable，优先级以**可逆恢复先于永久代价、可逆当前地点整备先于高后果决战、当前地点又先于离开**：`Recovery medicine → Rally → Scavenge → BossFight → WorldMapPanel.focus_first_reachable() → BuildBox → EquipBox → LearnBox → CrimeBox → Back`。因此 HP0 持药时先看到/聚焦真实药，HP0 无药才聚焦 Rally；破庙尚可搜时首焦点是 Scavenge，该机会已用/不可用后 BossFight 才恢复为当前地点首动作。固定底栏 `%IntentLabel` 只复述真实键盘 focus 的下一次 Return 行为；鼠标 hover 只改 `%RouteDetail`，不得假装改变 Return intent。地图初始 detail 是中性“聚焦地图节点查看路线”，focus/hover 后才显示“查看路线”，第一次激活后显示“已选路线/再按确认”。鼠标 press 必须先把所点节点 grab_focus 再发 signal，因此 mouse/Return 共用一套两段确认状态机。任一路线被 terminal/rejection 挡回时，必须 `clear_pending_route()` 同时清内部 pending 与旧按钮“再按一次”文案；不得留下视觉已选、内部未选的假状态。不得递归扫描 `%NeighborsBox` 子树或把 panel root 设成焦点；Back 只在前面全无可执行动作时兜底。
    - **主线挑战二段确认（DEMO-V1-PREP-1）**：第一次 mouse/Return 激活 `%BossFight` 只写 Screen-local `_boss_confirmation_armed`，按钮/固定底栏逐字改口，`boss_requested` 为 0 且 StateHash/save/RNG 不动；同一按钮连续第二次激活才清 arm 并发原有无参 signal 恰一次。离开挑战焦点、选择路线或执行任何其它世界动作立即清 arm；挑战与路线 pending 互斥，屏上不得同时有两项“再按一次”。它不按装备/武学/搜刮状态封锁第二次挑战，保留玩家知情裸装硬闯的选择；Screen rebuild 天然清零。
    - **抵达反馈几何（DEMO-V1-USABILITY-2）**：旅行提交后的 banner 是顶端窄条、`mouse_filter=IGNORE`、总时长约 0.8s；不得再用全屏遮罩覆盖地图/Back/下一行动。它只播放 committed destination display name，不改 state/hash/RNG，也不替路线确认。
  - **`.tscn` 结构（S3 改）**：`Margin` 下多包一层 **`ScrollContainer`**（`horizontal_scroll_mode = 0`），内容 `Box` 挂在 `Margin/Scroll/Box`。**为什么**：世界屏累积到 19 个纵向节点，实测内容最小高 **398px > 可视区 352px**（640×360 减上下 margin 8）——不包滚动就是静默截断，而截断的恰恰是底部的「可去之处 / 返回」。`%` 唯一名不受层级变化影响，既有测试的 `get_node("%NeighborsBox")` 等照旧。`%BuildBox` 用 **`HFlowContainer`**（同区其它按钮区是 VBox）：候选 build 是「四选一」的横向选择器，竖排四个长按钮会再多顶掉两行。**改 UI 的收尾动作是量一次真实布局**（2b92b00 的教训：GUT 测逻辑不测布局）。零 tile 邻接（当前 5-tile seed 网格不会发生，town/bamboo_road 链的两端 blackwind_foothill/abandoned_escort 各仍有 1 个邻接）时退回 `UI["no_neighbors"]` 文案，防御性处理非当前可复现路径。
- **SkeletonBattleView**（`battle_view.gd`，W1）：BattleReport → 色块/飘字回放用的「beat」序列。**纯函数**（零 Node/零 RNG/零状态写入/不读盘），与 `SkeletonBattleLog` 同一分工——本类只产语义，颜色/方块摆放/动画全在 `battle_screen.gd`（表现层）。
  - `build_beats(report: Dictionary, setup: EncounterSetup) -> Array[Dictionary]` → `[{kind, unit, side, text}]`。`kind` ∈ `turn`/`hit`/`miss`/`shield`/`dot`/`stun`/`death`/`escape`；`unit`/`side` 为空串表示不针对具体单位（目前只有 `turn`）。不产 pending 缓冲（同 `SkeletonBattleLog` 的 on_hit_taken 归属问题在这里不存在——飘字是独立浮空文本，没有"挂错行"的可读性顾虑，按事件流原始顺序出 beat 即可）。
  - **命中飘字**：主数字取 `hp_loss`（盾全挡时 `hp_loss<=0` 且 `absorbed>0` → 显 `盾N` 而非 `-0`，同 `SkeletonBattleLog` 的「命中 0 读起来像没打中」教训）+ `damage_breakdown` 归因后缀——对 `{stage, before, after}` 算 `|after−before|` 降序取前 2 条 diff>0 的 stage（DP2 §13 定的排序法），并列按 stage 在管线里的原始位置（`idx`）tiebreak（`sort_custom` 不保证稳定，必须显式兜底，否则同 report 可能渲出不同文本）。stage→中文标签用 `SkeletonBattleLog.STAGE_TEXT`。
  - **中文文案零内联**：本类不定义任何中文字面量，全部引用 `SkeletonBattleLog.UI`/`STAGE_TEXT`——缺字门（`test_font_coverage.gd`）只扫 `SkeletonBattleLog.all_display_text()` 这一个 const 文案入口。
  - **不做的事**：无 HP 条/百分比血量（W1 当时两个契约入口都不暴露 `hp_max`，反推会脆弱耦合结算内部字段语义。**D-2 更新**：`report["outcome"].units[].hp_max` 现在暴露了它，故「战报里画血条」不再有契约障碍——**但仍未做**，且注意 outcome 的 `hp_max` = **入场 hp**（`BattleAssembler._unit_state` 的 `max(entry_hp,1)`），带伤入场时它 ≠ 玩家的持久上限 `player.hp_max`；真要画血条得想清楚画的是哪个上限）；无走位/拓扑动画（色块位置固定两列，不按 zone/cell 摆放）；无 reinforce 动态方块（T1 遭遇不含该场景）。

## 工具

- **`--loopsim` 闭环长期模拟**（`sim/loop_sim_runner.gd`，SceneTree 驱动脚本，非测试非 core——同 combat `sim_runner` / world_tile `world_sim_runner` / crime_law `crime_sim_runner` 惯例置于 lab 下的 `sim/`，受 check_gd/check_rng/check_lab_boundary 三门覆盖）：**D-16，落地外部对抗评审给出的新纪律** ——
  > **每个经济/生存论证必须有一个跨多日、允许玩家选择策略、包含边界状态的闭环模拟；验证的是「我们政策下的长期净收益」，不是「单次动作的局部期望」。**（`reports/codex_review_d_group.md` §④）
  - 跑法（headless）：`godot --headless --path godot -s res://labs/skeleton_lab/sim/loop_sim_runner.gd -- --loopsim --seed <n> --days <k> --policy <名|all> --out <abs.json>`。产 `<out>.json` + 兄弟 `<out>.md`（原始 json 放 `reports/raw/`，留档 md 拷 `reports/`）。退出码：0 全绿 / 1 确定性破坏或写盘失败 / 2 参数错。
  - **⚠️ 铁则：不重新实现游戏循环。** 它只**驱动**真实入口，一条规则也不自己算：`SkeletonGameState.` `can_act` / `move_to` / `can_scavenge` / `tile_loot_table_id` / `scavenge` / `advance_after_battle` / `set_loadout` / `is_build_unlocked` / `unlocked_builds` / `can_fight_boss` / `learned_skills` / `assemble_world_grid` · `SkeletonMain.` `world_battle_setup` / `battle_context`（**全 lab 唯一的 `BattleSim.resolve` 调用点**，本工具不另调）/ `is_pursuit_enc` / `consume_deltas` · `LtLootLedger.equip` / `learn` · `ClLawSim.resolve_pursuit` · `Reducer.apply`。这些入口**全是 static、纯数据、不碰场景树**，故本工具**不实例化 `SkeletonMain`**（同 `shot_runner` 的硬条件）。**理由与 D3 同源**：一个重新实现了循环的模拟是**第二个真相源**，它一定会漂，而漂了之后它给出的结论看起来完全正常。
    - **诚实记账 —— 唯一被复制的东西**：`SkeletonMain._enter_world_battle` / `_on_move_requested` 是 `Node` 上的 `func`（要 `goto` 屏 + `_persist`），静态调不到，故本工具的 `_fight` 复述了它的**顺序**（力竭闸 → `world_battle_setup` → `battle_context` → 追捕回写 → `advance_after_battle`），每一步仍是真实入口。`shot_runner.after_battle` 已复述过同一段 —— **现在是第三份**。收口做法（未做，记 STATUS）：提成 `SkeletonMain` 上的一个 static。
  - **零磁盘副作用**：**不调 `SaveManager`**（结构门 `test_loop_sim.test_the_sim_writes_no_save_file` 盯着）。唯一写盘 = `--out` 的 json/md。读盘同运行时 `_ready`（`data/{tiles,crimes,items,loot}` + 遭遇模板，只读）。
  - **policy（策略）是本工具的核心概念** —— 「长期净收益」只有在给定策略下才有定义。**权威清单在 `ALL_POLICIES`**（下面这段是索引，别在这里维护第二份）。D-16 的四条：`greedy_near`（最近两格往返搜刮，有药且不满血就吃）· `hoard`（同上但从不吃药）· `exploit_zero`（先去遭遇率最高两格把血打空，再回最近两格永远刷，全程不吃药）· `boss_rush`（在 boss 格那条环上刷秘籍 → 参悟 → 改练克制 build → 站上 boss 格挑战）；X2 的两条：`observable_greedy`（0 步前瞻，只吃世界屏真的渲染出来的字段）· `oracle_rollout`（1 层枚举 + 12 天定策略 rollout）；**Y3 的第七条：`oracle_thrifty`**；**BB2 的第八条：`boss_naive`**（与 `boss_rush` 逐行相同，**只删掉参悟与改练那两行**，连同挑战条件里的两个前置 —— 穿起手那套通用武学直接站上 boss 格挑战）；**CC1 的第九条：`boss_opportunist`**（与 `boss_rush` 逐行相同，**只把挑战条件里的两个前置删掉** —— 该打就打、路上顺手参悟、参悟到了就换，不等改练完成才按挑战键）；**EE1 的第十条：`boss_swapper`**（与 `boss_opportunist` 逐行相同，**只把「改练」那一行拆成两行** —— 一行**临阵**换进去（站上 boss 格、血过半、真要按挑战键的那一刻），一行**打完立刻换回起手那套**；其余六行逐字未动，故它是「一个会把 build 换回来的玩家」）。`--policy all` 一次跑完对比。**共用第一条规则：空槽有东西可填就先配上**（装备不推进日、不掷 RNG，是纯免费的变强手段；不做则 harness 比真人还笨，「打不过」的结论不可信）；**X6/Y2 之后共用第二条：倒下 + 行囊无药 + 上限还折得动 → 勉强起身**。
    - **四条 boss 策略是一张三位布尔表**（BB2 + CC1 + EE1）：

      | policy | 会参悟/改练 | 不换就不打 | 打完换回来 |
      |---|---|---|---|
      | `boss_rush` | ✔ | ✔ | ✘ |
      | `boss_opportunist` | ✔ | ✘ | ✘ |
      | **`boss_swapper`** | ✔ | ✘ | **✔** |
      | `boss_naive` | ✘ | —（不适用） | —（不适用） |

      于是每个配对差各只动一位——`opportunist − naive` = **换 build 这个动作本身**的贡献、`rush − opportunist` = **「不换就不打」那条自律**的代价（两者相加恒等于 BB2 报的 `rush − naive`）、`swapper − naive` = **「一个会换回来的玩家」**相对「从不换」的全部贡献、`swapper − opportunist` = **「什么时候换、换向哪边」**。**每条差集都有会红的门**（`test_loop_sim` §13/§14/§15 穷尽枚举同一批 ctx 比 `decide` 的返回），**另有一条门钉住本设计的唯一前提**：参悟与改练**不推进天数、不消费任何命名流**（`test_learning_and_switching_cost_no_day_and_no_random_draw`）——它一旦不成立，`boss_opportunist`/`boss_swapper` 会静默变回绕路策略，而读数照样出得来、照样双跑一致。留档 `reports/cc1_the_swap_that_buys_nothing_and_costs_the_run.md` · `reports/ee1_the_player_who_swaps_back_arrives_too_late.md`。
    - **`boss_swapper` 的定义性质另有一条门，因为差集门看不见它**（EE1）：差集门只保证「多出来的动作是 `ACT_BUILD`」，**它看不见方向** —— 一条只换进去、从不换回来的策略（= `boss_opportunist`）在两条差集门下全绿。故另钉 `test_the_swapper_never_walks_out_of_the_temple_wearing_the_counter_build`：**凡 `current_build == BOSS_BUILD`，`decide` 的值域只有五个 —— 换回起手 / 就地挑战 / 配装 / 起身 / 参悟**（后三个不推进天数也不掷骰）。它比「绝不穿着克制 build 出行」严，严出来的那一截钉的是**「打完立刻换回来」这个次序**（作者决定，见 `decide` 里 ② 那一段的逐行说明）。**实测：把 ② 挪到回血之后或挑战块之后，两个窗口 58 格的 `final_hash` 逐位不变**（EE1 的 M2/M3 变异），故次序的自由度是「6 选 5」——唯一会改结论的位置是挪到最后那个 `return` 之后（那样它永不触发）。
    - **处置发生率两栏（`swaps_to_counter` / `swaps_back`）进 `chain`，因而进扫描行**（EE1；聚合在 `chain_summary` 的 `runs_swapped_in` / `runs_swapped_back` / `*_total`）。**为什么非记不可**：报「无效应」有一个廉价的伪造法 —— **一条从不真的执行那个动作的策略会给出一模一样的 CI 和 p，读起来完全正常**；而 `build_days` 只记「第一次在练某套是第几天」，**一条只换进去和一条每战换进换出在它眼里长得一样**。两栏只数**真的改了 `player.loadout_id`** 的那些（`set_loadout` 对未解锁 id 是 fail-loud 返原状态，那一次不进分子），门在 `test_loop_sim` §15。⚠️ **它们是本棒新增的两个键**：与 BB2/CC1 的 `reports/raw/*.json` 逐格比对时，判据是「CC1 那些键逐位一致 + `final_hash` 逐位一致」，不再是「扫描行整行」。
    - **逐次挑战三元组三栏（`boss_attempt_days` / `boss_attempt_hp` / `boss_attempt_wins`）进 `chain`**（GG1；三条等长，下标对得上同一次挑战，门在 `test_loop_sim` §16）。**为什么两个标量不够**：`boss_attempts`/`boss_wins` 答不出「**第一次按下去就赢的占几成**」，而那个数**就是「一次都不许重试」那个世界的端到端胜率** —— 即任何「给重试加代价」的改动所能达到的下界。GG1 用它在动手之前算出那一族改动的效应上界（58 格 = 40 格第一次按就赢 + 14 格第一次按输了 + 4 格没按，端到端 42/58 ⇒ 上界 ±2/58 = ±3.4pp，而配对 CI 半宽是 ±5.4pp），并据此**撤回了自己加的 boss 冷却机制**，只留下这三条仪表。⚠️ **它们是纯仪表**：只进 `chain`，**不进 state、不改一位 `final_hash`**（撤回那次撤掉的正是一个会改 `final_hash` 的存档键；撤完后四条 policy × 两窗口 × 29 格逐格复现 HEAD）。**它们同样是新增键**，故与 BB2/CC1/EE1 逐格比对时判据仍是「既有键逐位一致 + `final_hash` 逐位一致」，不是「整行」。
    - **`oracle_thrifty` 与 `oracle_rollout` 共用同一个 `decide_oracle`，只差 `price_cap` 一个参数**（枚举、环路闸、rollout、并列定序、fallback 一行不差 —— 没有第二份枚举逻辑可以偷偷漂掉）。打开时 `oracle_score` 紧跟①插一位「rollout 终局的永久气血上限」。**它存在的唯一理由是回答一个问题**：Y2 说「`oracle_score` 七位里没有上限，故那条策略连自己付了什么都不知道，**所以这是更强的证据**」——那句推论是错的，一条不给某项成本定价的策略**必然**过度花费它。`prices_the_cap(policy)` 是「哪条策略看得见上限」的唯一声明点，门 `test_exactly_one_policy_prices_the_permanent_cap` 逐条过 `ALL_POLICIES` 要求恰好一条为真（否则 X2/D-17c/Y2 三份留档会在无人表态的情况下失去对照物）。
    - **`--tagged-gear`（AF2，2026-08-02）：第二位实验开关，形状照抄 `price_cap`，默认关。**
      **它绑的那次事故**：`equippable_options` 的候选判据是「`stat_mods` 净和 > 0」，而 NN1 换上去的第 0 天保底
      `item.curio.zhenlei_fu` **没有 `stat_mods`**（只授 `status.thunder_ward`）⇒ **它在 `--loopsim` 里被掉出来过、
      从来没被穿上过**；AE1 据此量到的 `boss_naive` 前后 −19.0pp **只兑现了「那把剑没了」这一半**。
      - **判据（唯一权威 = `word_only_gear`）**：`stat_mods` **逐维**没有任何非零项 **且** `grant_status_ids` 非空。
        **不是「净和 ≤ 0」** —— `+5 攻 / −5 防` 净和也是 0，放行它等于 harness 替玩家判了「那个词条值这次属性挪动」，
        而本工具铁则禁止发明装备评分函数。故净和为负的两件（`huiyan_cijian` −3 / `poyun_zhui` −2，两件都带词条）**不放行**。
      - **默认关这一位是既有留档可比性的全部依据**，实测：四条 boss 策略 × 两窗口 × 29 格与
        `reports/raw/ae1/**` **`final_hash` 232/232 逐位相同、扫描行整行 232/232 逐位相同**。
        门在 `test_loop_sim`（`parse_args` 默认位 · 两个动作面各一条 · **两条走真 `run_policy` 的端到端反空转钉**），
        六颗变异钉全红（M1 no-op / M2 默认翻面 / M3 判据放宽到净和 / M4 `read_ctx` 丢参 / M5 `decide_oracle` 丢参 / M6 旗标不置位）。
      - ⚠️ **它只补上了两个缺口里的一个，第二个补完之后开始咬人**：本函数仍然**只填空槽、从不换装**，
        而真玩家在世界屏上按得动「同槽换一件」（`SkeletonMain._equip_choices` 一件都不筛、
        `world_screen._refresh_equip` 一颗按钮都不 disabled —— X3 立的原则，见那两处注释）。
        实测（`boss_naive`，58 格逐局日志）：开着时镇雷符 **58/58 局、58 次**在第 0 天占住 trinket 槽，
        而关着时那个槽在 **36/58** 局里装的是琥珀珠（19）或八卦盘（17）。
        ⇒ **开关买来的是「词条上身」，卖掉的是「这个槽后来能装的东西」——读数要连这一笔一起读。**
      - **产物里记着这一位**：`out_doc["tagged_gear"]`（json）+ md 抬头一行 + 控制台一行。
        一份不写明自己开着这一位的报告，被引用时就是又一个「口径丢在摘要里」的读数（AB2）。
    - **`--swap-gear`（AJ2，2026-08-02）：第三位实验开关，同形，默认关。补的是上一条自己点出的那个缺口。**
      **它绑的那次事故**：AF2 打开 `--tagged-gear` 之后，`boss_naive` **58/58 局**在第 0 天把镇雷符焊死在
      trinket 槽上（它是清河镇掉表的保底），而关着的那条臂那个槽在 **36/58 局**最终装的是琥珀珠/八卦盘。
      ⇒ **两条臂都不是真玩家**：关着的低估这件护符（永不上身），开着的高估它的代价（上了摘不下来）。
      - **判据（唯一权威 = `outscores_worn`）**：槽已占时也提名，当且仅当候选的 `gear_score`
        （= `stat_mods` 各维之和，本文件早就有的量）**严格高于**身上那件。目录里查不到身上那件 → fail-closed 不换。
      - **「严格」这一位是三件事的同一个决定**，其中最要紧的一件是**它按构造不可能对倒**：
        换装是**零代价**动作（`LtLootLedger.equip` 只写一条 delta、**不推进天数、不掷 RNG、无冷却** ——
        `loot_ledger.gd:113-149` 里连「槽已占」都不校验，唯一的退化是「该槽已装同一件 → 返 `[]`」），
        而 `decide` 的第一条就是「有得配就先配上」，且换装会改 `StateHash` ⇒ `stall` 永不累加
        ⇒ **死锁闸抓不住它**。严格 `>` 让每个槽的分严格单调递增 ⇒ 每槽换装次数 ≤ 该槽持有的不同物品数。
        **这不是论证，是量出来的**：把判据换成「有分就换」（变异 M7）实测
        `stop_reason = step_budget_exhausted`、**480 步 = 恰好 60 × `STEPS_PER_DAY_BUDGET`(8)**。
        `>=` 也不是假想的边 —— 真实目录里 `tiegu_jia` / `bugui_ruanjia` / `fanzhen_zhanpao` **三件甲净和都是 6**。
      - **默认关这一位同样是既有留档可比性的全部依据**，实测：四条 boss 策略 × 两窗口 × 29 格，
        两位全关时与 `reports/raw/af2/off_**` **`final_hash` 232/232 + 扫描行整行 232/232 逐位相同**，
        只开 `--tagged-gear` 时与 `reports/raw/af2/on_**` 同样 **232/232 整行逐位相同**
        （中间零次内容改动：HEAD 就是 AF2 那个提交，`data/**` 一个字节没动）。
      - ⚠️ **它补上了动作面，而它用的那把尺子会把词条扔掉 —— 这一位必须连读数一起读**：
        `gear_score` 只数四维之和，**不看 `grant_status_ids`**。实测 19 次换装里 5 次是
        `old_iron_sword`（攻 8 · 速 −1 · **带 `status.beishui`**）→ `qingfeng_ruan_jian`（攻 10 · 闪 3 · **无词条**），
        9 次是 `beiming_pei`（攻 6 · 速 −3）→ `pingan_yupei`（防 2 · 闪 2）—— 拿 6 点攻换 2 防 2 闪，
        而 DD1 量过旋钮效率 hp 16.2 > 攻 > 闪 > **防 2.6 最差**。
        **副作用照实记**：换装后那一场按构造可比的战斗（同一天 · 同一遭遇 · 同一入场血，18 格）
        **胜 12/18 → 9/18、失血 13.67 → 16.94**（配对 +3.28，7 格更高 / 2 格更低 / 9 格持平）。
        ⇒ **开着这一位的臂是「照一把弯尺子换装的玩家」，不是「更接近真玩家的玩家」。**
      - **产物里记着这一位**：`out_doc["swap_gear"]`（json）+ md 抬头一行 + 控制台一行；
        候选行多一格 `replaces`（空串 = 填空槽，非空 = 换下了谁），`decide` 的理由串与逐步日志据它分两支。
      - **`observable_greedy` 拿不到这两位中的任何一位，而两条不对称方向相反**（钉成了断言，别顺手对齐）：
        `observable_equippables` **从来不筛负收益**（比策略面宽）却**从来只填空槽**（比策略面窄）。
        ⇒ 「观察面更笨所以由它得出的结论保守」这个论证**只在前一轴上成立**。
    - ⚠️ **那一位排在②「rollout 推进了几天」之前还是之后，会把结论整个翻过来**（Y3 实测，别照直觉改）：排在②之后 → `free_production` **23/29**、上限折损合计 **2520**，与完全不定价的 `oracle_rollout`（20/29 · 2664）几乎一样；排在②之前（= 现行）→ **3/29** · **192**，而行囊件数合计**反而更高**。病灶：②的上界恒为 `ORACLE_ROLLOUT_DAYS`(12)、是**地平线的副产品**、与①几乎携带同一件事，让它压过一份**永不再生**的资源等于给上限定了价又立刻把价签盖住。留档 `reports/y3_cheapest_tier_is_not_dominant.md`。
    - **策略里零随机**（硬约束 #2）：`decide` 是纯函数，只按确定性规则选动作；随机全部发生在被驱动的真实入口内部。**路线也不硬编码**：`plan_routes` 从**真实网格**算出「最近两格 / 遭遇率最高两格 / boss 环」（内容改了路线跟着改）。
    - **`decide` 刻意不预判「这个动作会不会被挡住」**：挡不挡是真实入口的事，由执行侧观察结果（`StateHash` 变没变）后记账 —— 这样 harness 才是在**验证**力竭闸，而不是替它假设。
  - **吸收态（absorbing state）判定**，两种互斥、各有可机械判定的判据：
    - **`deadlock`**：连续 `STALL_LIMIT`(=3) 次动作**一位状态都没改变**。典型 = D-13 之后的力竭无药档。报出卡死的天数/气血/被挡动作。
    - **`free_production`**：存在一段**连续 ≥ `FREE_CYCLE_MIN_DAYS`(=9) 天**的窗口，窗口内**每个日终 hp 完全相同**、**物品严格增长**、**零服药**、**且至少打过一场仗**。**最后一条是自查时补上的**（首版没有它，实测把满血无遭遇顺风期误判成了吸收态）——判据实质即评审那句「遭遇率调成 100% 也治不了，因为 HP 已经没有可扣空间」：**结构性的免费循环是打了仗还不掉血；没打仗当然不掉血，那只是没被点名**（判 `lucky_streak`，照实报但**不算**吸收态）。
    - 另有较弱信号 `net_nonnegative_tail`（后半程 hp 净变化 ≥0 且物品净增 >0，允许 hp 振荡）：**不是吸收态，但是同一个病在上一层** —— 恢复品掉落速率长期高于失血速率时，「hp 是整局的有限预算」被**药**抵消掉。
  - **确定性**：每条 policy 同 seed **独立跑两遍**，比对 `final_hash`/逐步日志/日终采样/战斗统计/吸收态判定逐位一致，不一致 push_error + exit 1（同 `world_sim_runner` 的双跑比对）。
  - **数值全整数/定点**（硬约束 #3）：速率一律「每千天」定点整数（`值 × 1000 / 实际天数`），显示时经 `fixed3` 折成 `1.333` 这种串，零浮点。
  - **纯逻辑可单测**（`parse_args`/`plan_routes`/`read_ctx`/`decide`/`best_medicine`/`detect_free_production`/`rank_policies`/`fixed3`/`medicine_options`/`equippable_options`/`learnable_manuals`/`oracle_score`/`prices_the_cap`，见 `test_loop_sim.gd` —— **条数以该文件为准，这里不再抄一个会腐烂的数**（D-16 写的「52 条」在 X2/X4/Y2/Y3 之后早已不是实测值，而 `check_docs` 只看 README/ROADMAP 那几份、看不见 lab CONTRACT）；SceneTree 编排（`_initialize`/双跑/写盘）不单测，同 `sim_runner`/`shot_runner` 的 orchestrator 不测惯例。
    - **两道结构门**（`test_loop_sim`）：`test_the_sim_never_resolves_a_battle_itself`（剥注释后源码里出现 `BattleSim` 即红 —— 同 `test_no_screen_holds_a_battle_resolution_entry_point` 的处境：「自己重算一遍」在行为上不可观测）· `test_the_sim_drives_the_real_entry_points`（13 个真实入口调用点少一个即红 —— 「不重新实现循环」的正面一半）。
- **`--shot` 截图工具**（`shot_runner.gd`，SceneTree 驱动脚本，非测试非 core——同 combat_lab 的 sim_runner 惯例，受 check_gd/check_rng 覆盖）：把 skeleton 一屏渲染成 PNG，供 W1 的肉眼验收留档/回归。
  - 跑法（**无 `--headless`**，截图需真 framebuffer）：`godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen <menu|battle|world|qinghe_town> --out <abs.png> [--seed N] [--encounter <名>] [--world-encounter <enc.* id>] [--has-save] [--frames N] [--beat N] [--after-move <tile_id>] [--owned <item.*[,item.*...]>] [--equip <item.*[,item.*...]>] [--learn <item.manual.*[,...]>] [--after-battle <enc.* id>] [--audio-out <absolute.wav>]`。`qinghe_town` 用 `new_game(seed)` 与 `SkeletonMain.town_location_projection` 下推一份互相吻合的 canonical context；空 context 会让 town fail-closed 成纯灰图，因此禁止。
    - `--audio-out` 是显式 opt-in 的 presentation-only Master 总线录音：必须是绝对 `.wav` 路径；缺省时不创建录音 effect、不写 WAV，既有截图路径不变。录音使用 Godot `AudioEffectRecord` 捕获实际总线输出（含 `SkeletonPresentationAudio`），不调解算、不改 report/state、不消费 RNG；写入失败或路径非法 fail-closed。录音在本次 runner 退出前移除 effect，避免重复 invocation 累积。`--beat` 快照不播放 cue，因此显式指定 `--audio-out` 时允许得到静音 WAV。
  - **与运行时共用同一条下推/装配路径（D3，2026-07-26；D-10 扩到 battle 全部三条分支）**：本工具**不再有第二份下推/装配逻辑**——world 分支调 `SkeletonMain.world_context`；battle 的三条分支一律「先拿到一份 `EncounterSetup` → 交 `SkeletonMain.battle_context`」（`--world-encounter` 经 `world_battle_setup`、**无 `--encounter` 经 `menu_battle_setup`**、`--encounter <名>` 直接加载那份固定平衡模板），见 §输出 SkeletonMain「共用下推构造」条目。`context_for` 只负责「把命令行参数翻成一份 state + 目录 + 一份 setup」。
    - **D-10 起「下推一个 seed 让屏自己跑」那条路没有了**（战斗屏不再 resolve），故 `--seed` 现在喂的是 `battle_context` 里那一次 resolve。
    - **无 `--encounter` 的默认战斗改走 `menu_battle_setup`**：截的就是运行时按「新游戏」打的那一场（D3 同源纪律的又一处兑现——D-10 之前这里下推 `{seed}` 让屏加载固定文件，而运行时的菜单战斗从 D-10 起是「模板 + GameState 玩家 + 装备投影」，两边不同源就又是一次分叉）。门 `test_shot_runner.test_context_for_battle_without_encounter_reproduces_the_menu_battle`。
    - **`--encounter <名>` 刻意不注入 GameState 玩家**：它给的是 combat 的固定平衡模板（`units[]` 内嵌玩家快照），W1 靠它对同一屏注入五种打法逐一截图对比——注进去就把那五份 build 冲掉了。故它与 `--owned`/`--equip`/`--after-move` 仍然互斥（`BATTLE_INJECTION_FLAGS`，参数错 exit 2）。
  - **`--world-encounter <enc.* id>`（WT7b；D3 起走共用装配）**：battle 屏走真实出行遭遇装配路径，截下那场出行触发的战斗。**追捕遭遇会像运行时一样换成 `PURSUIT_PLAYER_LOADOUT` flee kit、boss 会像运行时一样换成世界叙事名、已装备物品会像运行时一样经 `augment` 投影进那一场**（D3 之前三者都没有）。与 `--encounter` 互斥（前者优先）。WT7b 留档：`reports/shots/wt7b_world_{start,after_ambush_move}.png`（天数 0→2、到达竹林道、可见度雾提升）+ `wt7b_battle_bamboo_ambush{,_beat40}.png`（装配的埋伏战：陈羽携 GameState loadout vs 2 白莲教众）。
  - **`--owned` / `--equip <item.*[,item.*...]>`（D3）**：预置行囊与装备。**没有它们，世界屏「行装」区永远只能截到空背包**——搜刮是掷骰的，留档不该靠碰运气摆出「背包里有东西」这个状态。**预置走真实结算路径**（`LtLootLedger.grant`/`equip` → `Reducer.apply`，硬约束 #1），不手搓 inventory dict：手搓的背包可能过不了 `LtInventory.is_valid`，而截图的全部意义就是「摆出来的状态与玩家真会遇到的一模一样」。`--equip` **蕴含持有**（ledger 对「未持有就装备」是 fail-loud），槽位取物品自己的 `equip_slot`（同运行时「屏不指定槽」的纪律）。同一 flag 给两次 = 追加；空元素（`a,,b` / 空串）是拼错 → 参数错误 fail-loud（`split` 的 `allow_empty` **必须留 true**，否则空元素被静默丢掉、拼错的参数当作没写）。目录里查不到的 id → **装配失败 exit 3、不产图**（G5 起；此前是 `push_error` 跳过，而 `LtLootLedger.grant` **不查目录**，于是拼错的 id 会成功进 `owned`、再被世界屏「查不到 def 就跳过」滤掉 → 截出一张**空背包的正常图**）。
    - **`--after-battle <enc.* id>`（D-5，2026-07-26 —— 让「带伤 / 力竭 / 死局」这三个世界屏状态第一次截得到）**：**真打一场**并把战果落进注入的 state。**没有它，D-2 的 hp 跨场持久与 D-13 的力竭闸一张图都摆不出来**——在此之前 `shot_runner` 手上只有满血的 `new_game()`。**走运行时逐行同一条路**（`SkeletonMain._enter_world_battle` 的非路由部分）：① `SkeletonGameState.can_act` 力竭前置（D-13）② `SkeletonMain.world_battle_setup`（追捕 flee 换 kit + 装备投影 + 世界叙事名）③ `SkeletonMain.battle_context`（**全 lab 唯一的 `BattleSim.resolve` 调用点，本参数不另调**）④ 追捕遭遇则 `ClLawSim.resolve_pursuit` → `Reducer.apply` ⑤ `SkeletonGameState.advance_after_battle(state, report.outcome)`。**不做的只有两件属于场景树/磁盘的事**：`goto(BATTLE)` 与 `_persist()`（本工具零磁盘副作用）。战斗种子 = 注入 state 的 `next_seed`（同运行时；`--seed` 是**世界流**的种子，不喂这一场——两者混用会让「移动到哪里」与「那一场怎么打」互相牵连）。排在 `--owned`/`--equip`/`--learn` 之后（装备先穿上、秘籍先参悟再打，同运行时）。
    - **为什么必须是注入参数而不是手搓 hp**（D3 纪律的直接推论）：`state.player.stats.hp = 0` 也能出图，但那份 state **真实游戏里不存在**——血是 0，`record` 却是「0 胜 0 负 0 场」、`next_seed` 没动、`defeated` 空着。变异钉 `test_shot_runner.test_after_battle_lands_exactly_what_the_runtime_battle_path_lands`（整份 state 与手跑一遍运行时路径逐字段比对；只断言「hp 变低了」时手搓版同样成立）。
    - 装配失败 / 落账被拒 / **注入的玩家已力竭** → **exit 3、不产图**（G5 纪律覆盖新 flag）。落账成功与否用「`battles_fought` 有没有 +1」判定（`advance_after_battle` 失败时返回原件深拷贝，返回值本身分不出成败，同 `--after-move` 用「人到没到那个 tile」判；**不能拿 hp 判**——打赢且零伤时 hp 本来就不变）。
  - **`--learn <item.manual.*[,...]>`（D-5）**：预置为**已参悟**（经真实 `LtLootLedger.learn` → `Reducer.apply`，写进 `inventory.learned_skills`）。**蕴含 `--owned`**（ledger 对「未持有就参悟」是 fail-loud）。**没有它，G1 那条「秘籍 → 参悟 → 解锁 build」只截得到前半截**——`learned_skills` 在 `new_game()` 里恒为空，三套非起手 build 永远是 disabled 的「需参悟 XX」。参悟**不消耗**秘籍（v1 惰性台账），故「参悟前 / 参悟后」一对图的差异恰好是 G1 的机制本身：秘籍从「参悟」区消失、「已习得」+1、「武学」区对应按钮由 disabled 变可点。品类 / `learn_skill_id` / 已持有三条前置**全归 ledger**（同运行时 `_on_learn_requested`），不可参悟的品类 → exit 3。
  - **`--world-encounter` 现在也守力竭（D-5）**：`context_for` 的该分支在装配前跑一次 `can_act`（= `_enter_world_battle` 的第一行）。**这个洞是 `--after-battle` 自己开的**——在它之前注入的 state 恒是满血 `new_game()`，这道闸守不到任何东西；有了它，「先打一场打空血、再截下一场」就能摆出一场**运行时根本不许开始**的仗（0 血入场 `hp_max` 被夹成 1，开局即死）。
  - **⚠️ 「作恶」与「可去之处」两区目前进不了任何一帧（D-5 实测，改口径）**：本节此前记的解法是「要一张区块俱全的图就少放几件」——**该解法已不成立**。352px 可用高 vs **488px** 内容最小高（G1 加了「参悟」三个节点之后），**空行囊**时「作恶」标题在 y≈312、第一个罪行按钮起于 y≈327 而折叠线在 330：**连空背包都只露得出标题**。正解是给本工具加 `--scroll`，而那需要在 `world_screen.gd` 上开一个摆位公共面（节点路径只留一个来源），**不属 shot_runner 单独可解**。
  - **⚠️ 世界屏内容高于可视区**（`.tscn` 结构那条：内容最小高 398px > 可视 352px，故包在 `ScrollContainer` 里）：预置太多装备会把「作恶」区顶到折叠线以下。实测 `--equip <一件>` 时四区（强敌 / 行装 / 武学 / 作恶）都在首屏内；`--equip <两件> --owned <两件>` 时「作恶」的按钮已被截掉。**要一张四区俱全的图就少放几件**（或后续给本工具加 `--scroll`）。
  - **状态注入 hook**：直接把任意状态摆上屏截下来（不必把游戏导航到那个状态）——`--seed`/`--encounter` 注入战斗（W1 靠 `--encounter` 对同屏换不同打法逐一截图对比）、`--has-save` 让菜单「继续」出现、**`--beat N`（W1）** 让色块回放跳过真时序 `Timer`、直接把 `beats[0..N]` 的持久效果（目前只有死亡变灰）应用完并摆上第 N 个 beat 的飘字（不淡出）——不必猜 `--frames` 对应回放到第几步，精确截到"回放第 N 步"那一刻。**`--after-move <tile_id>`（WT7a）**：世界屏 context 注入一份 `new_game()` 起点 state，经 `SkeletonGameState.move_to` 移动到给定 tile 后的结果（复用 `--seed` 作世界 RngService 种子）；不传 = 停在出生 tile 的起点状态——同一工具跑两次（有/无 `--after-move`）即得移动前/后对照，证明天数推进 + 到达 tile 可见度提升（`reports/shots/wt7a_world_start.png` / `wt7a_world_after_move.png`，WT7a 体验验收留档）。权威 screen 集 = `SkeletonScreen.SCREEN_IDS`（drift 门锁）。
  - **退出码 = 公共面（G5，2026-07-26）**：`0` 出图 / `2` 参数错（含**这块屏根本不消费的 flag**，如 `--screen menu --after-move X`——此前静默丢弃并产一张「正常但没消费请求」的图）/ **`3` 装配或注入失败，不产图、窗口不闪** / `1` 出图阶段 IO 失败。
    - **纪律：任何「装不出来」都必须走 3，不准回落到别的可截状态。** 病灶是 `--world-encounter` 装配失败时静默回落 duel_rival 且 exit 0；同型的还有五条（`--encounter` 文件缺失渲成错误页仍出图、`--after-move` 到不可达 tile 截出**起点**图看着完全正常、`--owned` 坏 id、`--equip` 不可装备品类被 `_apply` 吞掉、参数给错屏）。**共同形状：产物看起来正常，只是不是你要的那个状态** —— 比崩溃难发现得多，而留档素材的全部价值就在「它确实是那个状态」。
    - 由此也补上 D3 那条纪律的另一半：**「走真实结算路径」只保证成功面同源，失败面还得接住**（`LtLootLedger` 对不可装备品类本就 fail-loud 返 null，是 `shot_runner._apply` 把它吞成 push_error 后停在原状态）。
  - **零磁盘副作用**：只实例化屏 + `enter` 注入 + 截图，从不调 SaveManager；输出仅那张 PNG（**失败时一张都不产**）。（**读**盘是有的：内容目录 `data/{tiles,crimes,items,loot}`、遭遇模板——同运行时 `_ready` 加载那几份，只读。）
  - **纯逻辑可单测**（`parse_args`/`context_for`/`resolve_encounter`，见 `test_shot_runner.gd`）；SceneTree 渲染/存盘胶水不单测（需真窗口，同 sim_runner 的 orchestrator 不测），靠「实际跑一次出图」人工验证。
  - **截图是给人看/留档，不是跨机 golden**（GPU 字形栅格化跨驱动有亚像素差异；ADR-0002 §5：精确 golden 只保护确定性冻结层，视觉归人判）。同机同参得同图。**留档位建议**：`reports/raw/shots/`（gitignore，随手截）；W1 要 bless 的少量参考图放 `reports/shots/`（提交，`.png` 已在 `.gitattributes` 钉 binary）。

- **真实 Main 音频捕获 harness**（`presentation_capture_runner.gd`，显式 opt-in、非运行时路径）：仅加载真实 `main.tscn`，在加入 Main 前向 `Master` 总线挂载 `AudioEffectRecord`，`--audio-out <absolute.wav>` 与 `--frames <1..36000>` 始终必填；不传 `--duration-ms` 时，frame 到期保存并 exit 0 的既有行为不变。可选整数 `--duration-ms <1..600000>` 从真实 Main 已实例化、且请求的 ready marker 成功写入后的首个 `_process` 单调时钟样本起算；`--frames` 仍是不可替代的硬安全上限，duration 尚未到期而先撞 frame cap 时必须保存/清理录音后以 `frame_cap_before_duration` exit 1。可选 `--stop-file <absolute.path>` 只在同一 ready 边界后轮询；停止优先级固定为 active stop、elapsed duration、frame cap，所以 stop/duration 同 tick 取 `stop_file`，duration/frame-cap 同 tick 取 `duration`。单调时钟回退、预先存在的 stale sentinel、相对/缺失路径、ready/audio/stop 路径碰撞、Master 不存在、ready 写入失败、空录音或 WAV 保存失败均 fail-closed；成功仍保留 `[capture] real Main frames=...` 行，并另发机器可读 ready/stop/failure reason 行。`--help` 是无录音的成功帮助路径；普通 Main 启动完全不经过该 harness。它不注入 state/seed、不调用 BattleSim、不接管输入、不读写存档；交互由外部真实键鼠工具完成。该 WAV 是原始工程证据，不等同于视觉、人类或 polished acceptance。

## SE2-M4：确定性单件物品市场

### 报价权威与整数性质

- 唯一报价权威为 Node-free、零 RNG 的 `SkeletonMarket`（`RefCounted`）。令物品 `base_value=B>0`、当前格 `market_access=A`、`D=10000`：`bid=floor(B*A/D)`，`ask=ceil(B*(2D-A)/D)`。实现必须用商余分解避免中间乘法溢出；失败返回空报价并 fail closed，不准 wrap/clamp。
- `A=0` 表示无市，`B=0` 表示不可交易；`0<A<=10000` 才有报价。canonical **unit quote 先取整**，M4 quantity 固定为 1；日后批量只能以 unit price 乘 quantity，不得把 `B*quantity` 放进取整分子。
- 任意合法报价满足 `0<=bid<=B<=ask<=2B`；A 增加时 bid 不减、ask 不增；任意两地 `bid(destination)<=B<=ask(source)`，所以同地/跨地往返均不产生正 coin。`A<10000` 时 spread 严格为正；`bid=0` 时卖出拒绝，不允许零价烧掉物品。

### 目录、闸门与原子结算

- BUY 目录只含 `item_type==consumable`、`consume_effects` 非空、无 `illegal` tag 且 `base_value>0` 的 authored `LtItemDef`。SELL 只接受真实持有、无 `illegal` tag、`base_value>0` 的物品；`owned - equipped_ref_count >= 1`，末件已装备物拒绝，M4 不自动卸装。
- `offer(state,item,side)` 是 UI 与 executor 共用的只读资格/报价；`plan(state,item_id,side)` 必须从 authoritative runtime item catalog 重新解析 `item_id`，并经 `SkeletonGameState.assemble_world_grid/find_tile` 从 canonical state 读取规范化后的当前 tile `market_access` 再报价；既不信任 UI 价格，也不接受调用方构造的 `LtItemDef`。世界屏 intent 只传 `side + item_id`。
- `satiety==0` 的派生 run terminal 是交易 total gate；终局买卖全部拒绝且 StateHash/RNG 不动。`hp==0 && satiety>0` 不是市场终局：体力行动虽被 `can_act` 封锁，交易恢复品仍允许。
- 成交计划固定为两个 `WorldDelta`，顺序均为 `[coin_leg,item_leg]`，reason 为 `market_buy` 或 `market_sell`；planner 的精确 DTO 仅为 `{deltas,settlement}`。Main 的纯 `_commit_market_plan` 恰调用一次 `Reducer.apply(plan.deltas)`，整批失败返回 `null`、保持原状态且不让 settlement 逃逸；成功并通过 post-validation 后才由 handler 存档并把 `settlement` 提升为 committed receipt。拒绝或 reducer 失败不得提前回执、存档或推进任何 RNG 游标。
- 对手方是 GameState **外**的抽象宏观池：BUY=`player coin sink + external item source`，SELL=`external coin source + player item sink`。receipt 显式列 `external_coin_{source,sink}` 与 `external_item_{source,sink}`，逐资产满足 `player_delta + external_sink - external_source = 0`；不得声称玩家 GameState 内 `coin` 或 item 自守恒，也不新增 market wallet/stock。

### 世界屏 DTO 与有限性验证

- `SkeletonMain.world_context(...).market` 为只读 DTO：`status/coin/market_access/buy_rows/sell_rows/liquidation_rows/receipt`。M4 的 BUY/SELL 每行精确含同源的 `side/item_id/display_name/unit_price/allowed/reason/owned/equipped_count/sellable_count`，其中 `sellable_count=max(owned-equipped_count,0)`；M6a 的独立行形状见下一节。`receipt` 只在成交后下一次世界投影展示。`SkeletonWorldScreen.market_requested(side,item_id)` 不携价格。
- 世界屏复用既有动态 `%EquipBox` 创建交易状态、回执与单件按钮；不新增 authored scene node。所有中文模板仍只放 `SkeletonBattleLog` 常量表；不创造币制名、商号、人物或汇率等 Lore 事实。
- HP=0、非 run-terminal、无随身恢复品且不可 rally 时，世界屏必须消费 Main 的同一 `dead_end` 投影：若市场仍有可执行交易，气血行使用 `hp_spent_market` 提示“尚可交易筹药”，不得回退到 `hp_dead_end` 的“只能重开”假死局文案；satiety terminal 文案仍具有最高优先级。
- `LoopSimRunner.market_satiety_reserve` 是 promotion verifier，不是 GameState 字段：`satiety + authored food stock + market_satiety_capacity`。capacity 用全世界最佳 authored access 对合法、未装备且非温饽物品作保守清算，再按当前唯一温饱 BUY SKU 的 ask 换算；若目录出现第二个温饱 SKU、报价域溢出或 profile 不唯一，必须返回 unsupported/N_A 并重审，禁止假绿。
- 市场回路窗口只有在同 tile、跨度至少 9 天、真实 `buy/consume/move` 计数均为正，且 `market_sells + market_liquidations > 0` 时才 qualified；M4-only fixture 由 legal sell 满足，M6a fixture 可由 liquidation 满足。`reserve_end < reserve_start` 为 PASS，`>=` 为 FAIL，无 qualified window 为 N/A。该门证明已跑 fixture 的有限性，不声称穷尽所有未来内容或完成数值平衡。
- `commodities` 不属于 M4：raw key 没有 display/base value/tradability contract；`old_coin` 仍只是 commodity key，不得映射成顶层 `coin`。loot table 也不是 BUY catalog。

## SE2-M6a：违禁物匿名出手

### 独立 endpoint、场所与目录

- M6a 复用 Node-free、零 RNG 的 `SkeletonMarket`，但使用独立 side `liquidate`、独立 `liquidation_offer/plan_liquidation`；它**不放宽**普通 M4 SELL，后者继续拒绝所有 `illegal` 物品。
- 唯一场所闸门是 canonical 当前 tile 同时满足既有 `black_market` tag 与 `market_access>0`。tag 授权中性机制入口，access 只进入 M4 bid 定价；任意仅有正 access 的官方镇市、道路或遗迹都不得投影该动作。M6a 不命名场所、买家、受害者、目击者或秘密组织。
- 目录只含 authored `LtItemDef.tags` 带 `illegal` 且 `base_value>0` 的物品；quantity 固定为 1，unit payout 仍为当前场所 `floor(base_value*market_access/10000)`。zero bid、未知/错配目录、无持有、末件装备、coin 溢出、run terminal 均在 delta 前拒绝。
- M6a 是世界作恶动作，除非 `SkeletonGameState.can_act(state)` 为真，否则拒绝。因此 `hp==0 && satiety>0` 的恢复态仍可走 M4 BUY，但不能以 M6a 成为行动出口；`satiety==0` 终局仍是 total gate。

### 同源后果、九条原子批与防重放

- UI intent 仍只有 `side + item_id`。Main 为一次意图生成 canonical `max(crime ledger instance)+1`，planner 从 authoritative item/crime catalog 与 canonical tile/day/state 重算资格、价格和犯罪后果；UI 不得传价格、数量、crime instance 或罪值/热度。
- `liquidation_rows` 每行精确含 `side/item_id/display_name/unit_price/allowed/reason/owned/equipped_count/sellable_count/crime_id/wanted_delta/law_heat_delta/consequence_available`。后两项数值来自同一次 `ClCrimeLedger.commit` 草案的**实际** delta，故 local heat 接近上限时显示钳制后的增量，而不是再抄 authored 常量做 UI 算术。可见但 disabled 的 HP0/末件装备/coin overflow 行仍先生成同源 price/consequence preview；若 instance/ledger state 连后果都无法核定，则 `consequence_available=false`，UI 只写“后果不可核定”而不得把 placeholder 0 冒充真实经济数。普通物品或非场所不进入该数组；authoritative `crime.contraband` definition 整体缺失或错型时整组数组 fail closed 为空。
- 成功计划的精确 DTO 仍为 `{deltas,settlement}`。delta 顺序固定为 `[coin add +bid, inventory.owned.<item> add -1]`（两腿 reason=`illegal_liquidation`），随后原序拼接 `ClCrimeLedger.commit` 的 7 条：wanted points、local law heat、Six Doors faction heat、crime append、tier、bounty、last crime day；总数恰为 9，必须来自同一 pre-state。
- 犯罪事件固定为 `crime_id=crime.contraband`、canonical current tile/day、`witnessed=false`、`victim_faction=null`、authoritative CrimeDef wanted snapshot；后两项只保留既有 CrimeLedger 语义，不宣称谁目击或把黑市 tag 推断成阵营所有权。
- settlement 必含 `pre_state_hash=StateHash.of(pre_state)`。Main 的专用 `_commit_liquidation_plan` 先核 side/item/九条形状与该 hash，再恰调用一次 `Reducer.apply`；旧 plan 对任何已变化 state（包括第一次已成功结算后的 state）必须被拒，不能重放同一 crime instance。整批 apply 后还要通过 `SkeletonGameState.is_valid` 与 coin/item/last-crime postcondition，成功才持久化并提升 receipt；任一资产腿或犯罪腿失败时 StateHash、RNG cursors、存档与 receipt 全不变。
- receipt 在 M4 external source/sink 字段外，记录 committed `crime_id/crime_instance_id/wanted_points/wanted_tier/bounty/law_heat`。当前玩家的 `wanted.bounty` 是责任值，绝不能成为 payout；第三方赏金仍缺 durable claim identity，完全不属于 M6a。

### 长循环验证的诚实边界

- `market_satiety_capacity` 的保守清算资产现在包含两类且均扣除装备保留量：普通合法 SELL 物按全图最佳 authored market access 的 bid，`illegal` 物按**唯一** `black_market && access>0` 场所的 bid。若非法场所不是恰一个、目录/profile 漂移或任一步 int64 溢出，返回 unsupported/N_A；不得在 sim 里另抄 venue/catalog 规则。
- promotion sample 另计 `market_liquidations` 与 `production_events`。市场窗口仍要求同 tile、跨度至少 9 天、BUY/consume/move 都发生，并要求 `market_sells + market_liquidations > 0`；reserve 严格下降才 PASS，相等/上升 FAIL，任一 endpoint unsupported 则 N/A。
- M6a promotion 只证明真实 fixture 的“给定初始库存、窗口内 `production_events==0` 时，匿名出手不会复制资产且 reserve 下降”。当前三件 `illegal` 都有真实 loot-table 消费者，因此它**不证明**全局 illegal supply 有限，也不证明 farm→loot→fence 已封闭或经济已平衡；未来把新掉落接进窗口时必须把生产计入 reserve，并允许 detector 诚实 FAIL。

### 产品视觉证据的边界

- `m6a_visual_probe.gd --case` 的 enabled / HP0 / equipped / receipt 四态，均使用 canonical Reducer / ledger helper 注入地点、持有与气血前提；它们冻结的是 production DTO、文案、布局、disabled 原因与 640×360 framebuffer，**不**声称 probe 从新档玩到该前提。
- `--demo-dir + --save-dir` 必须挂载真实 `SkeletonMain`，让焦点按钮经玩家 `ui_accept` 只发 `side+item_id`，再经过 Main 重报价、九腿单批、持久化、WorldScreen 重建与 save reload。producer 要记录前后/重载 StateHash、RNG cursors 与结构化 aftermath；进程非零、超时、native crash marker、缺帧、错尺寸或双跑逐帧漂移一律失败。
- 演示先展示当前位置/气血/温饱，再展示有焦点的完整后果文案、按下后的正常回顶，最后为证据镜头确定性滚到 committed receipt。最后一步只是摄影机摆位，**不是**产品“成交后自动滚到回执”的承诺；当前玩家仍需向下滚动查看回执。
- 原始证据帧固定 640×360；提交的 GIF 只做 2× 最近邻放大。PNG/GIF 是同机视觉参照、不是跨 GPU golden，也不能替代三名真人理解门。

## 中文文案的落点（硬规矩）

**中文 UI 文案只准放两处**：① `.tscn` 节点的 `text` 属性；② `SkeletonBattleLog` 顶部的 const 文案表。**禁止在函数体里内联中文字面量** —— 缺字门（`test_font_coverage.gd`）只扫得到这两处（外加 `data/` 的 `display_name`），内联的会绕过它 → 生僻字变豆腐块且无人发现。**门不扫 `.gd` 源码**是刻意的：源码里全是中文注释，注释不渲染，扫它会把「注释里写了生僻字」报成红 = 假阳性。**WT7a**：世界屏（`world_screen.gd`）沿用同一纪律——`VISIBILITY_TEXT`（tile 可见度四档中文）与 `day`/`here`/`neighbor`/`no_neighbors`/`world_broken` 几条 UI 模板串同样加进 `SkeletonBattleLog` 的 const 表（`all_display_text()` 已纳入扫描）；类名仍叫 `BattleLog` 是历史遗留，其 const 表事实上已是全 skeleton_lab 共用的文案注册处，非另立第二处。**CL7b**：通缉面板同理——`WANTED_TIER_TEXT`（通缉档位五档中文）+ `UI["wanted"]` 面板模板串加进 const 表并纳入 `all_display_text()`；`world_screen.gd._refresh_wanted()` 所有中文经此 const 查表，零内联。**L9a**：搜刮面板同理——`UI` 里加 `inventory`/`scavenge_ready`/`scavenge_done`/`scavenge_none`/`loot_found`/`loot_none`/**`loot_sep`（连接符「、」——它也是中文字面量，塞进函数体做 `join` 会绕过缺字门，故一并进 const 表）**；`.tscn` 侧只有按钮固定文案「就地搜刮」；掉落物名字来自 loot_lab `data/items/*.json` 的 `display_name`（缺字门扫 `data/` 已覆盖，同世界屏显示 tile/罪行 display_name 的先例）。**D-4b**：「服用」按钮同理——`UI["consume_action"]`（`服用 %s（回气血 %d）`）与 `UI["consume_full"]`（`服用 %s（气血已满）`）进 const 表，`world_screen.gd` 里零内联。**D-2**：气血行同理——`UI["day"]` 改名为 **`UI["day_vitals"]`**（`第 %d 天 · 气血 %d/%d`，键名带上 vitals 才不会有人以为那行只有天数）+ 两条状态提示 `UI["hp_wounded"]`/`UI["hp_spent"]`；`world_screen.gd` 里零内联。**D-18**：匪患披露同理——新表 **`BANDIT_BAND_TEXT`**（粗略档四档中文，已加进 `all_display_text()`，故 G4 的反射门自动扫得到）+ `UI["bandit_hidden"]`/`UI["bandit_exact"]`/改宽的 `UI["neighbor"]`，以及死局屏退出口的 `UI["back"]`/`UI["back_dead_end"]`；`world_screen.gd` 里零内联。**Q-3**：「此地」那一行同理——`UI["here_echo"]`/`UI["echo_spoils_from"]`/`UI["echo_spoils_to"]`/`UI["echo_manual_source"]` 四条模板进 `battle_log.gd` 的 const 表，`world_screen.gd` 里零内联（**地名不进 const 表**：它是 tile 的 `display_name`，权威在 `world_tile_lab/data/tiles/`，缺字门扫 `data/` 已覆盖 —— 同物品名/词条名的既定分工，抄一份就等于内容改名之后屏上还印着旧名字）。**⚠ 一处要照实说**：`test_world_screen` 的 `Q3_EXPECTED_HERE_ECHO` 里有整句中文，**那是 golden 期望值不是第二份 UI 文案**（它一个字都不会被渲染，同 golden replay 的期望串），真正上屏的模板仍只有 `battle_log.gd` 那一份 —— 也正因为 golden 是写死的整句，「改文案不改数据」那个方向的变异才红得起来（两侧都用同一份模板拼，那个方向永远不红）。**W-1**：邻接按钮的脚程那一格同理——`UI["travel_days"]`（`路上 %d 天`）与改宽的 `UI["neighbor"]`（`%s（%s · %s · %s）`）都在 `battle_log.gd` 的 const 表里，`world_screen.gd` 零内联；**那个数不进 const 表**（它是 tile 的 `travel_cost`，权威在 `world_tile_lab/data/tiles/`，同地名/物品名的既定分工）。**⚠ 同 Q-3 那处要照实说**：`test_world_screen.W1_EXPECTED_BUTTONS_AT_BAMBOO` 里有三句整串中文，**那是 golden 期望值不是第二份 UI 文案**（一个字都不会被渲染），而且**必须写死** —— 本组别处的期望值也是拿 `UI["travel_days"]` 模板拼的，模板一改两侧一起变、「改文案不改数据」那个方向永远不红。**⚠ 仍然只有 `battle_log.gd` 有反射门**（STATUS 记着的那条剩余面）：把这些常量加到 `world_screen.gd` 里会整个绕过缺字门，故 D-18 / Q-3 / W-1 的每一条中文都进了 `battle_log.gd` 的 const 表。

## 不负责（显式边界）

- **不含任何玩法规则**：伤害/掉落/关系数值归各 lab。本 lab 只调 resolve、渲染 Report。
- **不做战斗模拟**：战斗渲染 = 播放 BattleReport（ADR-0005 #9）；不在场景树里重算战斗。**D-10 起这不再只是一条纪律**：屏根本拿不到结算入口（context 不带 seed、`screens/` 下 `BattleSim` 零命中、结构门盯着），一场战斗全程只 resolve 一次。
- **不做战中干预**：玩家表达在战前（ADR-0005）；`commands` 是 resolve 的参数、且 T1 未消费。
- **不产内容/不定内容 schema**：本 lab 无 `data/`，不进 content linter 射程。
- **不碰 core、不改其他 lab**：需要什么让对方 CONTRACT 加。

## SkeletonBattleReplay topology projection (QINGHE-BATTLE-BOARD-1)

`project()` consumes explicit version-2 `move` facts and adds `position_updates` to the
corresponding beat. Public setup cells remain `[x,y]`; the combat-private producer state uses
scalar `cell.x/cell.y` leaves so zone and cell commit atomically through existing Reducer ops.
Replay rejects report/event schema v1 and reconciles every consecutive move and final_state
position before publication. The replay remains pure and never resolves, infers, mutates
canonical state, or consumes RNG. Zone labels are localized through
`SkeletonBattleLog.BATTLE_ZONE_TEXT`; topology ids are not player-facing copy.

## 清河镇四海客栈二楼短歇（QINGHE-HOUSING-A3）

- 本切片只有四海客栈 `floor_2` 既有床铺附近一个动作：`投宿歇脚（5 文，恢复 30 气血）`。它是当下短歇，不推进 `current_day`，不产生过夜、租期、房间所有权、坐标持久化或通用住房框架。
- 屏只发零参数一次性意图；可用性 DTO 必须是真正的 bool 且为 true，错误类型不得显示为可执行。隐藏、待删除或已有 journal 弹窗的屏拒绝短歇。Main 必须从 live Town 屏重新核对 `qinghe.sihai_inn/floor_2` 与床铺 action zone，再从 live `GameState` 重算 canonical plan；屏不得提供价格、恢复量或可提交 plan。
- `plan_qinghe_inn_rest` 零 RNG，计划恰含按序两个 `set` delta：`coin = coin-5`、`player.stats.hp = hp + min(30,hp_max-hp)`（先计算剩余上限，避免整数加法溢出），reason/source 固定为 `qinghe_inn_short_rest/skeleton`。终局、`hp<=0`、满血、钱不足、错 tile 或 malformed state 均在产出 delta 前拒绝。
- Main 只接受与 live state 重算结果逐字段、逐 delta 精确一致的闭合 plan；额外/缺失键、过期、篡改、乱序、重复与重放全部拒绝。整批只经一次 `Reducer.apply`，并校验 coin/HP/hp_max/day 后置条件。
- 成功必须先把 candidate 存盘，再提升为 live state 与 transient receipt；存盘失败保留 live StateHash、原 receipt、day 与 RNG cursors。表示保真预检拒绝时所有原槽与 tmp 字节不变；临时写入失败可留下未提交 tmp；轮转开始后的 I/O 失败沿用 core 逐槽恢复协议，不承诺槽名或历史代数逐字节回滚。冷重载精确恢复 coin/HP；建筑、楼层和镇内坐标仍可诚实重置。

## schema 版本

当前 schema_version：2。W0-c 已完成；「完成前可自由破坏」条款已经退役，路由 API 变更须走本页冻结契约流程。

## ADR-0016 skeleton admission（QINGHE-LIVING-VISUAL-V2）

> **Activation status：IMPLEMENTED CANDIDATE / ACCEPTANCE PENDING。** BattleReport v3 producer/replay、既有校场对手的
> `disturb_requested` 路由，以及首名普通居民阿禾／东门茶棚一层的两段 violent transaction 已实现；无罪
> `rival_requested` 与无关 world encounter 继续走 v2。本候选另整合清河专用 roof/floor/accepted-vector movement；其余七名居民、完整生活环与合格素材仍未激活，
> 不能用这一名 carrier、改文案或改名冒充这些后续验收。

### BattleReport v3 纯回放 consumer

- `SkeletonBattleReplay.project(report, arena)` 的新空间入口只接受 combat CONTRACT 的完整、原子校验通过的
  `BattleReport.schema_version == 3` 与 `TacticalMapSpec.schema_version == 2`。它把 `deploy/path/move/obstacle_use/
  contact/technique/obstacle_effect` 投影为 immutable beats；`position_updates` 必须来自 move 引用的
  `executed_positions`，不可从完整 `planned_positions`、goal、technique、动画时长、目标位置或 arena 背景推断。
- v3 首批 position mutation 只认 deploy/reinforce 与 `auto_move|cover_reposition` path 绑定的 move。任何
  `skill_move` action/event、`SkillDef.action_type==move`、move_self/move_target result，或 technique/effect 导致的 position
  update 都必须在第一帧 beat 前拒绝；非位移 attack/control/buff/heal technique 继续正常回放。producer 还须证明该类
  admission 失败发生在 report 发布、state mutation 与 RNG 消费之前；skeleton 不补跑或降级成视觉位移。
- BattleScreen 必须按报告的 deploy position 摆放双方，使 v2 arena 已证明的 `min_opponent_distance` 在原生画面
  可辨；path beat 可把完整 `planned_positions` 作为非承诺路线提示，但角色位置只沿 `executed_positions` 插值，
  且每个 portal 两端转成 global cell 后 Manhattan 距离必须恰为 1。`planned_obstacle_use` 只可显示计划意图；移动到
  use_cell，或已在该格并收到零移动 `cover_acquire` 的 `obstacle_use` 前，不得播放已获 cover 的姿态/图标；之后的
  `obstacle_effect` 还须引用仍 active 的
  use ledger，离位/倒下/离场后立即失效。接触、技能、命中、受击、倒地按 seq 播放。renderer 可以控制 tween、
  镜头、粒子、音频与节奏，但不得改事件顺序、补移动、缩短 path 后提前
  命中、调用 BattleSim/AI/pathfinder/Reducer 或把动画完成作为 gameplay commit 条件。
- hostile technique 前每个目标的本 decision contact 都必须存在；`maintained_in_range` 必须引用最新同向 contact，且
  双方自该事件后没有 position update、仍存活在场、ActionExecutor 本 decision 实际选中 technique 的 footprint 仍覆盖
  目标。若任一条件失效，projector
  必须拒绝伪 maintained；普通连续攻击则按引用链逐次播放新的 maintained beat，不能省略成 renderer 的隐式状态。
- 每个 `animation_cue` 只通过一份 skeleton-owned asset manifest 解析到角色 sprite 动画与 FX；cue 的 producer
  唯一来自 combat `SkillDef` v2（基础攻击来自 combat 保留常量），manifest 只是表现 consumer，不得另按 skill id/
  display name/damage type 写 fallback 规则。`walk`、基础攻击、每个 admitted skill、`hit`、`down` 必须有可见差异；
  缺 cue/asset/frame 时显示明确 engineering placeholder 并把 visual gate 判 FAIL，不能用通用挥砍冒充。
- A11 的 replay vocabulary 是 combat 保留的 `basic_attack` 加七个精确 skill cue；新增映射仅为
  `skill.fist.leiyin_quan → fist_thunder_pulse` 与 `skill.blade.benlei_dao → blade_thunder_strike`。
  `SkeletonBattleReplay.ADMITTED_ANIMATION_CUES` 与 `BattleScreen.SPATIAL_CUE_COLORS` 必须集合相等；两条新 cue 现有
  独立颜色、可见 placeholder node 与 cue ledger，只证明 report consumer 不再静默丢帧，**不构成 sprite/FX 素材准入**。
  `control` / `oneshot` 已在两个 production spatial carrier 上闭合；`breakout_focus` 仍由 combat 在 RNG/state 前拒绝，
  skeleton 不得自行演出或把 legacy flee 投影为 v3。A9 manifest 仍是零 admitted encounter 的历史
  `SOURCE_CANDIDATE`，不得因本 cue 闭合提升状态。
- v2 report 继续只走上文 `QINGHE-BATTLE-BOARD-1` legacy projector。v2/v3 不得共享一个“缺键就猜默认”的入口；
  mixed-version、seq 不单调、auto-move 非 `basic_contact`、target/goal identity 与 report position ledger 不一致、
  range-1 goal binding 漂移、
  planned/executed prefix 不闭合、portal 非相邻、零移动 cover_acquire 的 cell/source/active-ledger 不闭合、
  contact prior/invalidation 不闭合、obstacle active-use 或 modifier 算术不闭合、skill movement、final_state position
  不一致均在
  产生第一帧 beat 前返回 null。

  projector 可以逐 edge 验证四邻接/portal、重算声明 path 的整数成本、核对目标仍存活在场、goal 与 target footprint
  range-1、引用和 ledger，但不得调用 `TacticalMapSpec.best_path`、AI、TargetRules 或任何 planner 来重选 distance/uid
  target、证明 path 最优或重建 counterfactual `obstacle_refs_avoided`。这些 canonical 选择由 combat producer 的
  pre-publication validator 与 producer tests 独占；若 projector 重跑它们，即使不产 RNG，也属于被禁止的 resimulation。

### 普通清河居民的 bounded violent target seam

#### A19 public seed/intent v2 — activated for the closed A-He + Shen pair

本节历史首名居民实现从 A18 commit `8e6abc4d1cbee736d298ba45cc86451884478a32` / tree
`c47886acd969dce600395500929bd2bb4d4e11b6` 延续。当前有界扩展的完整规范为
[`QINGHE_RESIDENT_VIOLENCE_A19`](../../../docs/design/QINGHE_RESIDENT_VIOLENCE_A19.md)。运行时激活只覆盖下述精确闭集，
不授权扫描或默认接通其他居民。

- 精确闭集为 `{npc.qinghe.a_he,east_teahouse_floor_1}` 与 `{npc.qinghe.shen_shuoshu,east_teahouse_floor_1}`；
  整份 mapping 与 seed collection 原子校验，未选行坏数据也拒绝；无默认 target、无扫描生成。
- Main 提供 `violent_target_seeds`，精确两项，按 target/environment 排序。每个 seed 精确八键：
  `{target_id,display_name,environment_key,encounter_id,protected,state_allowed,state_reason,pre_state_hash}`。
  两项共用 Main 的 `StateHash.of(valid_live_state)`，pre_state_hash 必须是严格64位小写hex String；旧七键/单数 fallback 不接受。
- DTO 保留精确十一键 `{target_id,display_name,environment_key,encounter_id,visible,same_floor,reachable,protected,allowed,reason,binding}`。
  `violent_requested(target_id,binding)` 保持两参数。binding 为十输入
  `StateHash.of({target_id,environment_key,encounter_id,player_tile,site,floor,current_day,allowed,reason,pre_state_hash})`。
  Layout 仅核对 seed 与只读 canonical snapshot 的 hash 一致；Main 独立重建 live seed/DTO，先比较 signal binding 和当前 screen DTO，
  再 setup/resolve/save。内部旧 plan prehash 不能替代这个 public stale guard；无新增 counter/nonce/save field/RNG draw。
- Main 在任何 setup/resolver/reducer/crime/save 前，还必须向当前 Town 查询精确 target/binding 的二段授权。Town 查询只读既有
  pending/armed/current-focus/DTO，且仅在第二次真实激活已保持同一目标、binding、可见详情与 allowed DTO 时为真；未武装、仅第一段、
  取消、隐藏确认、移动/切换目标/重建 context 或任一错值均拒绝并释放 latch。此查询不是安全 nonce，也不替代 Main 的完整状态、locality、
  mapping、binding、report 与存盘校验。
- Main helper 必须带显式 target/environment；维持 authored locality、finite/walkable position/pixel_cell、presence/focus/visibility、
  `<52`/四邻可达、can_act/未倒下/protection 与完整 roster/content 校验。E 只 talk，两个明确且非 echo 的 dangerous activation 才发一次 intent。
- 已提交 receipt 仅为历史显示，不锁死第二居民。合法返回后另一个目标或仍可交互的幸存原目标需要新 binding/两段确认。
  旧 binding 在非击倒落账、同日恢复及冷读档后必须拒绝；失败保存保持 state/save/RNG 不变并允许重新两段确认同 prestate 重试。
- named confirm/armed/receipt 仅使用闭集 central name；旧 Journal 四参数 receipt fallback 保持原 arity 但改为中性“居民”，
  battle-role 同样中性。不许借此改 Journal、A18 布局、arena、A-He 内容或新 wanted/战斗系统。
- 完整 real-resolver replay/recovery/cold-load、双目标 consecutive crime、错 target/report、mapping/seed/输入/保存失败反例与
  full/independent gates 均依上述规范执行。精确代码树 `f08ec129e75335215374081c7dac1e00e5d7be59` 的实现者 full GUT
  2884/2884、定向961/961及独立反例5/5已通过；Git/CI/原生多帧/视觉/`HUMAN_ACCEPTANCE`仍分别记账，后者为`NOT_RUN`。

#### Historical first-resident baseline (superseded only where A19 says so)

ADR-0016 取代 ADR-0015 与 PR39 提案的 rival-only 范围上限，但不授权通用 hostility/mood framework。首批只扩到
**一个已存在、非 `npc.qinghe.rival` 的 ordinary resident**；后续每增加一名仍需同样的作者化映射与测试，不能扫
所有 `npc.*` 自动生成战斗。

首名居民与环境已经锁定为 **`npc.qinghe.a_he` / `qinghe.east_teahouse` / `floor_1`**。唯一 mapping key 是
`{npc.qinghe.a_he,east_teahouse_floor_1}`，值固定引用
`encounter.qinghe.a_he_teahouse_assault`、`crime.assault`、`witness_rule=east_teahouse_floor_1_public`、
`protected=false`、`reason=available`。该 witness rule 只有在 Main 已重验 live target、当前日 presence、site/floor、
layout environment、focus、visibility、reachability 与严格 `<52` radius 后才确定性返回 true；不得扫描同场说书人、
外景装饰 NPC 或 sprite。阿禾的 talk 与每日一次茶食继续是独立动作，首段暴力确认不得触发它们。Lin Wan、Lu Qing 与其余
六名 projection 本棒均无映射且必须 disabled；旧 `UNRESOLVED_CANDIDATE` 不再被误读成 Lin Wan 已获选。

- Main 独占一份作者化、全键覆盖的 `violent_target` 映射：
  `{npc_id,environment_key} → {encounter_id,crime_id,witness_rule,protected,reason}`；environment_key 从已验证的
  live `{site,floor,layout environment}` 精确派生，是 skeleton-local token、非新 world identity。映射只能引用现有/
  同棒登记的 encounter 与 canonical crime def；遭遇的 v2 arena 必须表现该 environment 的作者化障碍，不得只换
  backdrop。不得由 sprite、显示名、
  schedule 文案或附近装饰 NPC 推断。Town context 对每个当前 public resident 最多投影一个只读 DTO：
  `{target_id,display_name,environment_key,encounter_id,visible,same_floor,reachable,protected,allowed,reason,binding}`；
  `binding = StateHash.of({target_id,environment_key,encounter_id,player_tile,site,floor,current_day,allowed,reason})`，是 stale guard
  而非安全密钥。
- Town 只在 normal movement/focus 已把该 resident 置为当前、同 site/floor、可见、可达且在声明 interaction radius
  内时展示“两段确认”的 violent action，并只发一次 `violent_requested(target_id,binding)`。屏不传 seed、target
  stats、crime/witness/wanted、BattleReport 或 transaction plan。保护对象、无 encounter 映射、已倒下、玩家不可行动、
  malformed/duplicate DTO 或 pending transaction 必须 disabled 且不得发 signal。
- Main 收到 intent 后从 live state/layout/schedule/mapping 完整重验 screen、tile、site、floor、visibility、reachability、
  radius、`can_act`、target 未倒下、binding 与 encounter/crime 内容。随后只调用既有 battle assembly/resolve 一次，
  得到同一 immutable report 给 candidate settlement 与 BattleScreen；target 的 `angry=true` 是 intent outcome，
  不是可持久 mood。
- 内部 transaction plan 精确绑定 `{pre_state_hash,crime_instance_id,target_id,intent,angry,witnessed,
  witness_rule,crime_id,crime_def_hash,tile_id,site,floor,day,encounter_id,battle_seed,setup_hash,report_hash,battle_context}`；
  `setup_hash=StateHash.of(battle_context.setup)` 与 report/context validator 共同绑定完整作者化环境快照，缺键与同 ID/
  topology 内容替换都必须受控 fail closed。
  `crime_instance_id` 继续使用既有 `crime#NNNNNN` 并兼作 transaction identity；`witnessed` 只能由映射声明的
  deterministic witness_rule 计算。首个街头公共行为必须 authored 为 witnessed；不得随机找证人或扫描 sprite。
- consumer 必须先复验完整 BattleReport/context/seed/hash、angry、witness rule、crime def 与 live pre hash，再构造
  **一条**现有 `ClCrimeEvent`，恰调用一次 `ClCrimeLedger.commit` 和一次 `Reducer.apply`。wanted points/tier、tile
  law_heat、`faction.six_doors` heat 与后续 pursuit/capture 仍只有 crime/law/world authority；Town 不新增 stars、
  私有热度或第二个追捕入口。
- 完整 candidate 先 `SaveManager.save`，成功后才提升 live state、进入 BattleScreen 并保留 one-shot committed receipt。
  保存失败必须释放 pending latch，保持 live StateHash、screen、target 状态、battle seed/count、
  crime sequence、wanted/law/faction heat 与全部命名 RNG cursors 不变；同一 pre-state 重试得同一 report hash 与
  下一枚 crime identity。保存前拒绝与 I/O preflight 失败保持全部原存档槽字节不变；晚期 I/O 失败允许
  core SaveManager 已发生的槽轮转，须证明旧有效状态仍可经 load_latest 冷读恢复，不承诺所有槽原位字节相等。
  duplicate signal、receipt replay、返镇、cold reload 必须被 exactly-once identity 拒绝。
- 无映射、target 离场/换层/不可达、binding stale、protected、target defeated、report malformed、crime mismatch、
  witness false、save fail 或 transaction replay 都是强制负面用例。自愿 rival spar 与本候选的 PR39 targeted disturb 是
  独立动作，不得因 ordinary resident seam 被改成犯罪或重复装配。

### 生活动作的最小闭环与唯一 authority

UI 可以重排，但以下 gameplay 仍只消费既有或同棒版本化 authority；任何成功动作都必须先取得 committed receipt，
再刷新 Town/对应 tab。动画、按钮状态和 toast 不能提交规则。

- **衣**：衣物目录来自 runtime item defs；buy/loot 后进入既有 inventory，穿戴/卸下只走 `LtLootLedger.equip`/
  `consume_deltas → Reducer.apply → _persist` 等已声明入口。显示的属性/status 差值必须从真实装备 candidate 推导，
  不抄第二份数值。无持有、槽位非法、terminal、stale row 与 reducer/save failure 原子拒绝。
- **食**：食物行来自既有 consumable/market DTO，至少一个生产 SKU 可 buy 后 consume。一次食用把库存扣减与
  `hp/satiety` 恢复、以及如有的已登记有限 buff 放在同一 reducer batch；全维已满、库存不足、错 item、无效 buff、
  terminal、溢出或 save failure 不得扣物/显示 buff。buff 必须使用 combat/status authority 已登记语义与 duration，
  不允许 Town 私有计时器或 presentation-only 假 buff。
- **住**：第一批可复用现有 `plan_qinghe_inn_rest`，但 UI 必须在 action 前明示 5 文/30 气血/不推进天数，并在
  committed receipt 后显示结果。后续过夜、租赁、住房所有权必须另行扩 schema/save，不得从“住”字推断已存在。
- **行**：镇内 input 仍只改变 Town-local presentation coordinate，经碰撞/入口验证；玩家 sprite 至少有
  `idle_{down,left,right,up}` 与 `walk_{down,left,right,up}`（可镜像 left/right，但 manifest 必须显式声明）。
  direction 由最近一次 accepted movement vector 决定，idle 保留朝向；碰撞拒绝的输入不得播放位移或穿墙。
  离镇仍只发 declared exit intent 并复用既有 caravan/world travel/save authority。
- **交易**：Town market tab 只显示 Main 的 authoritative M4/M6a offers。buy/sell intent 只带 side/item_id；
  Main 从 live state 重报价、原子 apply/save，成功 receipt 才更新 coin/inventory。UI price、旧 row、重复点击、末件
  装备、钱不足、market gate 关闭与 overflow 均不得进入 transaction。
- **恢复/buff**：药物、食物、茶与短歇可以有不同动画/音效，但 hp/satiety/status/day 的 before/after 必须来自
  committed receipt。任何动画取消/场景切换不能撤销已提交 state，也不能让未提交动作生效。

首批生活验收必须包含：获得/购买并穿上一件衣物、购买与吃下一份食物、受伤后短歇、buy/sell 各一次、镇内方向
移动、离镇 caravan 与 cold reload；逐项包含 malformed/stale/重复/存盘失败反例。没有 canonical buff/durable
housing shape 的能力必须诚实标 `NOT_IMPLEMENTED`，不能靠 icon/文案计数。

### 建筑 exterior/roof/interior cutaway

- 每栋建筑的默认投影是 exterior walls + opaque roof；未通过入口 transaction 的玩家看不到该建筑 interior，
  未进入的其他建筑永远保持完整 roof。roof texture/alpha 不是 locality authority。
- Town 接受 movement 后先由清河专用 layout 验证 declared entrance、collision 与目标 `{building_id,floor_id}`，
  再原子切换 Town-local `{site,floor,local_position}` presentation context；同一 refresh 必须同步 active collision set、
  visible tile layers、NPC presence/focus、interaction zones 与 camera bounds。只有切换成功后才对当前 building roof
  `hide|fade` 并显示对应 interior；fade 只是视觉过程，逻辑 visible/focus set 在切换点一次改变。
- 离开建筑、换楼、Town context 重建或 invalid/away context 必须恢复上一 roof 并只按新 context 隐藏目标 roof。
  其他建筑 interior 不得因相机、透明度或 sprite overlap 透出。local site/floor/coordinate 仍为 presentation state；
  durable building/NPC/event facts 必须从 GameState 重建，不能由 roof 状态保存/恢复。
- 强制测试：exterior 默认 roof 可见；合法 entry 后恰一 roof 隐藏/淡出；同帧碰撞/焦点/楼层切换；exit 恢复；
  两建筑相邻不串 roof；非法入口/墙碰撞/隔层 NPC 不切换；cold reload 回声明入口但 durable facts 不丢。

### 稀疏 HUD、tab/drawer 信息架构与视觉 hierarchy

- 常驻 HUD 只允许：当前地点/时段、核心 vitals、当前 focus 的单一交互 prompt、战斗中关键状态/结果。长战报、
  路线说明、日志、江湖册、inventory/equipment、market、wanted 解释与 settings 必须放入明确 tab/drawer/modal；
  关闭后不占主 gameplay rectangle，也不保留可聚焦隐藏 control。
- 布局必须声明一份原生分辨率 grid/safe area：gameplay canvas 是第一视觉层，HUD 是第二层，交互 prompt/短 receipt
  是第三层，modal/tab 是临时最高层。字体至少分 title/section/body/caption，颜色满足前景/背景/disabled/focus/
  danger/success 的可辨状态；不得用同字号同权重长列表代替 hierarchy，也不得让所有信息常驻。
- 键盘/手柄焦点进入 tab 时落首个可执行项；Esc/Back 优先关闭最上层 modal→drawer→tab，再返回 Town/menu。
  hidden/disabled controls 不得接焦点或 intent。mouse 与 keyboard 共享同一 selected state 和两段确认，不复制规则。
- 战斗主画面优先显示 arena、双方 sprite、path/obstacle/skill FX；详细 BattleReport 在可展开 tab。Town 主画面优先
  显示地图、建筑/NPC/player sprite；journal/market/wanted dense copy 在独立 tab。工程 debug、raw IDs、seed/hash、
  report JSON 默认不可见，只能在明确 debug/evidence mode 出现且不能进入产品捕获。

### base asset kit 与 admission receipt

首批 runtime asset manifest 至少覆盖：地面/道路/水体/墙/门/屋顶/室内 tile；六栋建筑 exterior 与已用楼层 interior/
roof state；衣食住行/交易物品 icon；HUD/tab/button 的 normal/focus/pressed/disabled/danger 状态。战斗角色/技能覆盖
不是“玩家 + 一个 NPC”的样例计数，而是由 manifest 的显式 `admitted_encounter_ids[]` 逐场求闭包：

1. 对每个 EncounterSetup，遍历全部 `units[]`（含所有 wave/reinforcement），取每个 `character.id` 与 loadout；
2. 每个可达 character.id 必须在 `actors{}` 恰有一项，至少解析 `battle_idle`、四向 `move`、`basic_attack`、`hit`、
   `down` sprite/animation；不同 actor 可以共享原始 sheet，但 frame mapping 必须各自闭合且 source receipt 可追溯；
3. 遍历这些 loadout 的全部 slots，解析每个 SkillDef v2 `animation_cue`，再加 combat 保留 basic-attack cue；每个 cue
   必须在 `cues{}` 恰有一项，给出 actor-compatible animation 与独立 FX/时序；被 passive/status 触发但不是主动
   technique 的 hit/status FX 走其已声明 semantic event，不伪造 skill cue；
4. visual-admission/assembler tests 对上述闭包做集合相等；content-linter R10另守全局cue及spatial wave闭包，R8仍只守反向覆盖：缺 actor、缺 wave actor、
   缺 slot skill、未知 cue、重复 cue、
   frame 越界或 cue 只对部分 actor 可播均 fail closed。未列入 admitted_encounter_ids 的工程 fixture 不被本 gate
   误报为 production，但也不得出现在产品菜单/连续证据路径。

素材可以分批准入，但任一 admitted encounter 的闭包缺项必须使对应 visual gate `NOT_RUN|FAIL`，不得以纯色块、文字
占位、只给玩家做 sprite 或让所有技能共用一段挥砍升为 finished。

每个素材包进入 runtime 前必须有同一 consumer 可读的 admission receipt：`source_locator/source_sha256/byte_count/
tool_or_author/provenance/license/decision_question/adopted/rejected/runtime_paths/stop_line`。`source_sha256` 必须是读取
source **exact bytes** 得到的 64-character lowercase hex SHA-256（不是截图感知 hash、文件名或 Git blob hash），byte_count
也须逐字节相等；任一文件均逐项登记，不接受只 hash 目录清单。hash/bytes 不符、license 不明、
runtime path 越租约、缺 consumer 或来自生成草图却声称“最终 gameplay”均拒绝。生成图、mockup、style sheet 与 raw
capture 只是 candidate/reference；只有 exact-head real runtime 多帧才能作 engineering gameplay evidence，Human Acceptance
仍保持 `NOT_RUN` 直到用户/授权真人审阅。

ADR-0016 历史视觉草图的**唯一 prototype receipt location** 固定为
`D:\Documents\Dev\Jianghu-outputs\qinghe-visual-redesign-v1-20260901\PROTOTYPE_RECEIPT.json`。它必须逐项登记该目录下
实际候选图的 absolute path、exact-byte SHA-256、byte_count 与生成 provenance，并把以下三个字段逐字锁定：

- `consumer`: `ADR-0016 SkeletonQingheTownScreen and battle_screen runtime implementers`
- `decision_question`: `Can a sparse gameplay-first hierarchy make Qinghe town cutaway, living actions, and spatial automatic battle readable at native 640x360 without moving rules into art?`
- `stop_line`: `Reference only: do not infer collision or rules, copy unlicensed pixels, call the prototype gameplay evidence, or mark Human Acceptance.`

该 receipt 的历史 baseline 是 PR39 head `d18a28330675242289c506ede2b701f89d4b0765`；它不是本次候选或 main 的运行证据。
prototype receipt 只准回答这一个构图问题，不是 runtime asset admission receipt。采用任何图中像素/派生素材仍须另建上段
runtime receipt；只采纳 hierarchy/palette/composition 也要在 prototype receipt 的 adopted/rejected 中逐项写明。

**原生分辨率比较门**：实现 exact-head 必须从 real runtime 无 debug injection 地输出未缩放、未裁剪的 640×360 PNG
原始帧，至少覆盖 town exterior roof、同建筑 interior cutaway、四向 movement 中间帧、living/market tab、battle 双方
边界部署、`basic_contact` 自动接近的 planned/executed path、主动 cover 路线/零移动取得/到位状态、连续攻击
maintained contact、两项不同
skill cue，并有尝试 skill movement 被原子拒绝且零 beat/state/RNG identity 的负例。独立 reviewer 在 1× 像素下把这些帧与 receipt 中候选的设计意图
并排审阅，并对固定 rubric `gameplay_canvas_dominance / visual_hierarchy / roof_cutaway / sprite_readability /
obstacle_path_readability / skill_cue_distinction / palette_material_coherence / dense_text_is_tabbed` 逐项给
`PASS|FAIL|NOT_RUN` 与 frame path；任一非 PASS 均不得升 finished。此门比较设计意图而非像素相等，prototype 图仍不
计 gameplay proof，放大 GIF/视频也不能替代原始 640×360 帧。

### consumer、验收门与停止线

本节 consumer 依次为：spatial BattleReport replay → ordinary resident violent Main transaction → Town roof/movement →
living action tabs → admitted asset/UI integration。每棒必须给 exact baseline/tree、falsifiable tests、negative cases、
runtime screenshots/multi-frame evidence 与 clean logs，并在消费前重验前一棒 exact report/schema。

停止线：不授权手动战斗、renderer resimulation、通用 LocalMap/NPC hostility/schedule framework、第二套 market/wanted/
save authority、动态 navmesh、第二张 local map、持久 Town coordinate、住房所有权、公堂/监狱、从 tile/sprite 反推规则、
未准入素材或把候选草图/静态图称为 gameplay/Human Acceptance。越线必须新 ADR 与同步 producer/consumer contract。


### A179 普通居民与报告闭合补充

- 普通居民 live locality 同时要求 Town 在场景树内、实际可见、未排队删除且无 journal modal；Town 发送与 Main 接收使用同一 live 查询，弹窗打开会取消第一段确认。隐藏、脱树或待删除的 screen 不得提交交易。
- v3 纯回放在事件结构验证后核对 final-state hash、单位终态 HP/QI、alive/escaped、损失与 casualty/credited-kill 集合；DOT/reflect 的无归属死亡不强造 death 事件。Main 另外把 outcome 的单位 identity/side/起点HP逐项绑定已验证的 EncounterSetup。只重算 plan.report_hash 不足以授权改写持久后果；验证不重模拟战斗。

### A180 bounded roof/movement activation candidate

原 PR43 的六栋默认 opaque roof、声明门/楼梯与单楼 cutaway、accepted displacement 驱动朝向/步帧，均通过既有 Town-local presentation authority 整合。拒绝的位移不推进 walk frame；idle 保留最后已接受朝向。保留 A179 的实时隐藏/弹窗/脱离树/待释放拒绝、阿禾两次确认与既有保存/回放权威。此处只声明待验收候选；新 exact-head 技术及原生复核尚未完成，不继承原 PR43 或 A179 的视觉批准。正式素材、稀疏 HUD、完整生活环、durable town coordinate 与 Human Acceptance 未交付。

E/按钮进出门与楼梯接受位置切换后也由实际 displacement 更新朝向，零位移保留朝向并回 idle；该路径不增加 walk clock。扫掠移动只由 `_move_with_presentation` 推进一步帧，不能在门切换中重复累计。


### A181 生活入口与存档失败边界

Town 市场意图必须重查在树中、实时可见、未待释放及原有 authored locality。Journal 请求必须匹配当前生活页、可用 DTO 行与单次 pending 意图。合法生活页短歇由同步专用入口重查床区；普通 modal 请求继续拒绝。装备、卸下、消耗与普通市场均先保存候选态，成功后才提升 live state。保存失败不改变 live state、RNG 与成功回执；路径预检失败保持旧有效槽字节，晚期 I/O 失败若已轮转则以 load_latest 可恢复旧有效状态为准，不承诺所有槽原位字节不变。

阿禾的普通按钮与 Journal 转发器校验实时 NPC 距离和可用性；Main 保留既有当前 Town 的 canonical 茶事务接口（重计划、保存前不提升），并拒绝隐藏、脱树或待释放的 Town。新增生活页不会取消既有事务正例的调用契约。


### A182 · QingheVisualManifest source-admission boundary (2026-09-12)

- `QingheVisualManifest.load_verified_manifest(path: String = MANIFEST_PATH) -> Dictionary`
  returns a deep-detached source candidate only, or `{}` on rejection.
  `validate_dict(raw: Variant, verify_files: bool = false) -> PackedStringArray` reports invalid
  metadata; `false` checks the complete shape and semantic relations but is not a file receipt.
- This is the original A9 candidate capsule, not a generic asset registry. Its `exact_baseline`
  remains the original A9 provenance snapshot, not the current integration HEAD. The retained
  PixelLab export, PNG, normalized layout, import and PROVENANCE retain their original bytes;
  both rejected image trials remain external historical receipts. No generation or credit use occurs.
- Validate every nested field type before conversion or file access. Numeric metadata must be
  finite, integral and within 0..2147483647; JSON integral floats are supported, while bools,
  numeric strings, fractions, NaN/infinity and oversized integers reject. This prevents frame sum
  and sheet geometry overflow. Missing/unknown fields and malformed frame arrays reject.
- A retained source requires the exact reviewed 21306-byte export SHA-256
  `2c60db996de853a8956cadab82c8b99c9629c3944ef52777285e0844563f5f0b`, one PNG, one layout and
  its matching import descriptor. File verification checks all hashes/lengths/dimensions, lossless
  import source/settings, ZIP member bytes, original character/group and normalized geometry,
  directions and animation rows. Never extract archive members to disk or infer gameplay from pixels.
- `MISSING` actor/skill/environment bindings carry no source, frames or compatibility claim.
  All encounter closures stay unresolved; no runtime encounter can self-admit. At the A182
  baseline, legacy leiyin_quan/benlei_dao cue and saved-loadout-domain gaps remained open.
  A183 separately constrains the saved player domain; the original A9 receipt and remaining
  source/cue/runtime gaps are not upgraded by that constraint.
- The loader has no GameState/reducer/RngService/save or screen interface. No Town/BattleLog
  rendering consumes this capsule in A182; source candidate registration is not runtime adoption.
  Native-size sprite inspection is source evidence only, not gameplay, finished art or Human Acceptance.
- Original retrieval/account/rights limitations in PROVENANCE remain. The official PixelLab terms
  were rechecked on 2026-09-12 (page last updated 2025-11-23):
  https://www.pixellab.ai/termsofservice . This does not independently establish human ownership.


### A183 persisted loadout domain boundary

`SkeletonGameState.is_valid` requires a String exactly in `BUILD_CHOICES` for the persisted player loadout. Every member remains structurally valid independent of the run unlock state; `set_loadout` separately enforces action-time unlock authority through the existing reducer. Unknown, enemy and historical nonmember IDs are rejected, not silently rewritten. Current-version load validates in the skeleton consumer; v6-to-v7 migration rejects an invalid final GameState without modifying its input. Core save/hash/schema and source capsule bytes remain unchanged. This boundary does not claim recovery from every semantically invalid current slot or full gameplay/visual/Human acceptance.


### A184 spatial cue integration boundary

The original A9/A182/A183 receipts remain historical and immutable. A184 separately closes the two SkillDef v2 cue tokens and their replay/UI engineering consumers; it does not admit any runtime sprite/FX package or visual/Human result. The actual-main R10 content guard, strict source descriptor cross-binding and persisted loadout membership remain in force. Legacy reports retain their versioned path, and breakout spatial semantics remain out of scope.

## A17 catalog v2 — adopted public contract, detached A0 before real A1

Published by coordinator after independent review of the exact v2 packet plus A0 staging amendment. Source/program baseline is HEAD `5d7819b1844b42677419d34dfb47d73eb0b3f21a`, tree `9466acae3c9e753e07358e1a4b133caad9f1757d`. This is a docs-only C0: no new catalog implementation, real runtime assets or consumer binding is claimed here. C0/final build Git identities are separate from that source baseline.

The prior combined source-before-any-code order is superseded: A0 implements only the detached new class and synthetic tests, with `APPROVED_CATALOG_SHA256 == ""` and production `load_verified` always rejecting before reads/decode/allocation. Missing source art does not block A0 or C0. A1 installing a real pin, loading/admitting real assets or wiring Town/Journal still needs all 57 bindings, exact derived-byte rights, independent full-source visual review and coordinator adoption. No partial Town binding is allowed.

The older ADR-0016 activation paragraph and A13 STATUS history are not current completion claims: A13 sparse HUD/Journal code exists and A14 adds only the legacy candidate validator. Neither admits coherent Town or battle art. Whole-game/native and HUMAN_ACCEPTANCE gates remain open. Known exact 48-source eligibility has been independently reviewed and coordinator-disposed; no new human-only approval is invented for that subset. New/runtime-derived bytes still require their own exact review.

Provenance: v2 manifest SHA-256 `d0cb124caed524f1d51563a034e02e2156c922636bc7d20efd051afb24e13383`; schema source `315e993371718aa50fb644f923734ce5542b2c60f1c45e2cc695a920809c52f0`; staging amendment `c15a3b5f1d21b4447e8a713a1a9267256e6bcc9eb30d85e907b8c687a4d13f5b`; independent staging PASS `0ddf0ab6f99c2b475304cbccec9a8d3c882c860eac350fab91f0c448479e5075`. The complete normative definitions follow; private output links are not the public API.

## A17 admitted catalog schema v2: frozen producer/consumer contract

Status: COORDINATOR_ADOPTED_SCHEMA; no catalog instance/admission exists. HUMAN_ACCEPTANCE=NOT_RUN. This is the exact Town-only schema chosen by the contract architect, not a writer's optional design suggestion. This C0 publication synchronizes the reviewed schema. The A0/A1 staging section below governs dispatch.

### 1. Versions, scope and trust anchor

The new class is `QingheRuntimeVisualCatalog` (`godot/labs/skeleton_lab/qinghe_runtime_visual_catalog.gd`). Its producer is the coordinator-approved source-pack assembler. Its sole product consumer is `A17_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR`, implemented by `SkeletonQingheTownScreen` and `SkeletonQingheJournal`. It admits zero encounters and no battle/skill/attack/combat/hit/down/encounter/fx file roles. Required player state names ending in `_down` are not file roles and remain legal.

Constants:

- HEAD=`5d7819b1844b42677419d34dfb47d73eb0b3f21a`; TREE=`9466acae3c9e753e07358e1a4b133caad9f1757d`.
- PACK=`pack.qinghe.town.runtime.v1`; ROOT=`res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/`.
- CONSUMER=`A17_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR`.
- QUESTION=`May this exact fully closed Town-only pack bind Qinghe presentation at the pinned A17 baseline?`
- STOP=`Town presentation only; do not admit battle, infer rules, claim gameplay completion, or mark Human Acceptance.`
- CATALOG_PATH=`ROOT/admission/catalog.json` (replace ROOT/ with the exact ROOT string, which already ends in /; no double slash).

Catalog schema identity is `jianghu.qinghe_town_admitted_catalog`, version 2. The v2 version does not alter A14 v1 or imply there was an admitted v1 catalog. A14 `QingheRuntimeVisualManifest` remains a separate unchanged pure source-candidate validator, with no loader. Its exact candidate schema, keys, methods, ordered arrays, hashes/import/alpha checks and tests remain byte-unmodified.

Legacy pins must remain literally:

| Legacy field | Required value |
|---|---|
| schema_id / version | jianghu.qinghe_town_runtime_visual_manifest / 1 |
| classification | RUNTIME_TOWN_SOURCE_CANDIDATE |
| consumer | A14_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR |
| exact_baseline.head_sha | 872f74c41d41224151b001bb7ac94f5b866883f1 |
| exact_baseline.tree_sha | c04f8710f677fe2a0212c29ebeb7762ad7122f0f |
| decision_question | May this exact Town-only pack seed the later Qinghe runtime art integration? |
| stop_line | Do not bind runtime assets, admit encounters, infer rules, or claim gameplay or Human Acceptance. |
| runtime_binding_status / human_acceptance / admitted_encounter_ids | NOT_BOUND / NOT_RUN / [] |

These are the historical source-candidate preimage pins, not the new implementation baseline. The new envelope wraps the exact bytes of a separately prepared, A14-valid candidate; do not replace its old HEAD/tree/consumer/question/stop with A17 values. A candidate's adopted=true source receipt is necessary but not coordinator runtime admission. Never upgrade a historical composition receipt by editing its status.

### 2. JSON rules and exact file graph

All objects below have exactly the listed keys; every key is required, no additional keys. Strings are actual strings, nonempty after trim where described; booleans are actual booleans; integers are finite mathematically integral JSON numbers (matching Godot JSON's integral float behavior), never numeric strings/bools. SHA-256 is lowercase 64-hex of raw file bytes, not Git blob/pixel/perceptual hash; head/tree are lowercase 40-hex. Arrays are ordered. Null is permitted only where explicitly listed. Reject duplicate JSON object keys before dictionary construction, duplicate case-folded paths/IDs, unsafe paths, malformed UTF-8 and JSON nonfinite numbers. A standard JSON parser alone is not the duplicate-key oracle; the implementation must detect duplicates in its tokenizer or preparse pass.

`Ref` exact keys: `{path:string, sha256:sha256, byte_count:positive_integer}`. All `Ref.path` values resolve under ROOT and use lowercase forward-slash ASCII paths; no traversal, backslash, empty segment, double slash, URL decoding, drive path, symlink/reparse path or case alias. Runtime does not fetch any URL. `Baseline` exact keys `{head_sha,tree_sha}`, equal to HEAD/TREE except inside the separately validated legacy candidate.

Fixed graph, without circular hashes:

1. Payload files exist: PNG/import pairs, `source/source_bundle.zip`, `candidate_v1.json`, `admission/source_closure.json`, source/derivation/evidence documents.
2. `admission/subject.json` lists exact payload refs, excluding itself, the three review/decision receipts and catalog. It references legacy candidate and source closure from that list.
3. `admission/visual_review.json` and `admission/rights_review.json` each hash the exact subject and reference evidence already in its payload list. They are independent peer reviews.
4. `admission/adoption.json` hashes that subject and both review files.
5. `admission/catalog.json` hashes subject and all three receipts. It is hashed by the coordinator's implementation trust pin and external sealed delivery manifest, never by itself.

Root membership must equal `subject.payloads.paths + subject.path + visual.path + rights.path + adoption.path + catalog.path`. No extras, including caches, temp files, checksum sidecars or unexpected editor files. `.godot` generated cache is outside ROOT. The outer delivery packet may contain its own FILE_MANIFEST.json and FILE_MANIFEST.sha256 under the separately defined two-sidecar policy; those are not copied under runtime ROOT. This avoids manifest-self hashing and avoids blanket cache exemptions. Review/source `.md`, recipe files and previews used as evidence must be payload refs, not unpinned external dependencies. Source ancestor files may be archive members, which are listed and hashed individually by the closure record.

The implementation pin `QingheRuntimeVisualCatalog.APPROVED_CATALOG_SHA256` is installed only from the coordinator-approved exact hash after independent review/adoption; input/state/save/environment/user options cannot override it. Production load_verified must compare its supplied hash argument with that constant before reading; pure validate_bundle accepts fixture trust pins only for detached tests and never installs a catalog. Hash fields and reviewer names are integrity metadata, not identity credentials: the coordinator must verify independent origin of the two reviews and freeze their bytes before approving the catalog hash. A self-authored fake receipt cannot gain authority merely by containing the right strings.

### 3. Catalog and subject

`catalog.json` exact keys:

`schema_id, schema_version, pack_id, classification, exact_baseline, consumer, decision_question, stop_line, runtime_binding_status, human_acceptance, admitted_encounter_ids, subject_ref, visual_review_ref, rights_review_ref, adoption_ref`.

Required literals: schema identity/version above; PACK; classification=`ADMITTED_TOWN_CATALOG`; Baseline; CONSUMER; QUESTION; STOP; runtime_binding_status=`ADMITTED_NOT_BOUND`; human_acceptance=`NOT_RUN`; admitted_encounter_ids=`[]`. Four refs use the fixed paths above. Never accept candidate fields directly in this object. No admitted catalog with missing receipts or PENDING values is valid.

`subject.json` exact keys:

`schema_id, schema_version, pack_id, exact_baseline, consumer, legacy_candidate_ref, source_closure_ref, payloads`.

Identity/version=`jianghu.qinghe_town_admission_subject`/2; PACK/Baseline/CONSUMER exact. `legacy_candidate_ref.path=ROOT/candidate_v1.json`; `source_closure_ref.path=ROOT/admission/source_closure.json`. `payloads` is a nonempty array of Ref sorted by ordinal path, no duplicates. Both named refs must appear in payloads with all three fields equal. Every ref elsewhere in closure/receipts, except the graph's fixed subject/review/adoption/catalog nodes, must resolve to an equal payload ref. No listed payload may be unreferenced: payload closure is the PNG/import set, source bundle, candidate/closure, recipes, and source/fit/review evidence transitively used by the closure or receipts. Byte-verify the full list before any texture allocation.

### 4. Full source-closure document

Partial art slices use their own work-order source maps and cannot populate this complete document with placeholder hashes. `source_closure.json` exact keys:

`schema_id, schema_version, pack_id, classification, exact_baseline, consumer, coverage_status, human_acceptance, source_bundle_ref, sources, bindings, building_fits, actor_fits, animation_timing, eligibility_evidence_refs, fit_evidence_refs, legacy_visual_exclusions`.

Literals: `jianghu.qinghe_town_source_closure`/2; PACK; `CANONICAL_TOWN_SOURCE_CLOSURE`; Baseline/CONSUMER; coverage_status=`COMPLETE`; human_acceptance=`NOT_RUN`. source_bundle_ref must equal the legacy source receipt's retained source path/hash/count and point to `ROOT/source/source_bundle.zip`. `legacy_visual_exclusions` is exactly `["legacy_rival_spar_surface"]`; it documents unchanged out-of-pack rendering and grants it no new art/battle admission or finished-visual claim. No canonical requirement can be moved into that exclusion.

Each `sources[]` item has exact keys:

`source_id, member_path, sha256, byte_count, media_type, width, height, origin_type, source_locator, tool_or_author, provenance, ancestor_source_ids`.

source_id is unique lowercase ASCII identifier. member_path is a safe relative archive path. byte_count>0; width/height>0 for image/png, both zero for application/octet-stream, text/plain or application/json. origin_type is `PROVIDER_GENERATED|PROJECT_AUTHORED|DETERMINISTIC_DERIVATION`. source_locator, tool_or_author, provenance nonempty. ancestor_source_ids is a unique array of existing source IDs; no self/cycles. Archive members equal sources.member_path exactly, with no encrypted entry, absolute/traversal/case alias, duplicate ZIP name or undeclared member. Original sources, prompts/provider receipts, scripts/recipe inputs and exact-source permission evidence are retained as appropriate; derived and original bytes must not be conflated. Runtime loader verifies ZIP member bytes, identity and geometry; independent rights review verifies provenance and grant meaning. Do not execute an archived recipe in the product loader.

Each `bindings[]` item has exact keys:

`semantic_key, candidate_pointer, source_ids, derivation_recipe_ref, output_file_id, output_region`.

There are exactly 57 items in the order in CANONICAL_SOURCE_COVERAGE.md: terrain six; each building's exterior, roof then its listed floors in six-building order; silhouettes nine; player states eight; living eight; HUD six. Semantic key grammar is `terrain/<category>`, `building/<canonical_id>/<exterior|roof|floor_1|floor_2>`, `silhouette/<actor_id>`, `player_animation/<state>`, `living/<category>`, `hud/<state>`. It is a closed ordered list computed from unchanged A14 constants, not arbitrary strings.

candidate_pointer must be the exact JSON pointer to that item in candidate_v1.json: `/terrain_bindings/i`, `/building_bindings/i/exterior`, `/building_bindings/i/roof`, `/building_bindings/i/interiors/j`, `/silhouettes/i`, `/player_animation/animations/i`, `/living_icon_bindings/i`, `/hud_bindings/i` respectively. `source_ids` is nonempty, duplicate-free and resolves sources. `derivation_recipe_ref` is an equal payload ref to a retained UTF-8 record of exact source regions, transformations, script/config hashes, tooling version and output binding; creator and reviewer must replay it off-line twice. output_file_id/region exactly equal the candidate's file_id/region; for animation derive rectangle `[frame_start*32,row*48,frame_count*32,48]` and file_id from player_animation. No binding can supply an empty region, unknown pointer, absent source, invented semantic alias or unreviewed derived bytes. Every PNG/import in candidate.files must be used by at least one required binding, and all such paths occur in payloads exactly once.

Each `building_fits[]` item has exact keys:

`building_id, world_rect, door_cell, door_world_rect, door_local_rect, door_edge, stair_cell, floors, component_region_origin, component_pivot, scale, roof_required_opaque_rect_local`.

Six entries in exact building order. Values equal the coverage matrix and pinned layout. door_edge=`north|south` exactly as matrix; stair_cell is exact [x,y] for Yunshang/Sihai, otherwise null. component_region_origin=[8,8], component_pivot=[0,0], scale=[1,1]. world_rect=[x,y,W,H]; all its component candidate regions=[8,8,W,H], underlying PNG size=[W+16,H+16]. roof_required_opaque_rect_local=[16,16,W-32,H-32], with every pixel alpha 255 in that area; no opacity-based locality. Every `floors[]` item has `{floor_id,partition_rects_cells,reachable_cell_count}` exactly; partitions and reachable counts equal baseline, in authored order. The floor itself must reflect its ring/door/partition semantics and stair/bed anchors; independent reviewer checks depicted fit, while executable tests compare the layout authority. Fit values never replace/calculate runtime collision or change layout constants.

Each `actor_fits[]` item has exact keys `{actor_id,role,frame_size,pivot}`: nine ordered IDs/roles above, frame_size=[32,48], pivot=[16,44]. Silhouette candidate regions are exactly 32x48. `animation_timing[]` entries have `{animation_id,frame_duration_ms}` in eight-state order; idle duration=0 (one frame), walk duration=120 (at least two frames). Out-of-range, overlap, alias, missing/extra/reordered states fail; candidate itself still passes unmodified A14 validation. `eligibility_evidence_refs` and `fit_evidence_refs` are nonempty duplicate-free payload refs. All referenced evidence is exact pinned bytes, not a filename/PASS label substitute.

### 5. Independent review and coordinator receipts

The following common receipt keys are required in each receipt, plus its own keys below:

`schema_id, schema_version, exact_baseline, consumer, subject_ref, decision_question, stop_line, human_acceptance, reviewed_on`.

Common values are version 2, Baseline/CONSUMER/QUESTION/STOP exact, subject_ref exact same triple as catalog, human_acceptance=NOT_RUN, reviewed_on an ISO-8601 UTC timestamp. Evidence paths are refs under payloads; URLs are descriptive text in rights evidence and never runtime fetch inputs.

Visual receipt identity=`jianghu.qinghe_town_source_visual_review`; additional exact keys:

`reviewer_id, reviewer_role, producer_ids, independence_assertion, verdict, criteria, evidence_refs`.

reviewer_id nonempty, reviewer_role=`INDEPENDENT_VISUAL_REVIEWER`, producer_ids nonempty unique ID list of the actual creators/pack assembler, reviewer_id not in producer_ids; independence_assertion=`INDEPENDENT_OF_SOURCE_AND_RUNTIME_WRITERS`; verdict=`PASS`. `criteria[]` exact entries `{criterion,status,evidence_refs}`, status PASS, in this order: `canonical_identity_closure,footprint_registration,opaque_roof_floor_isolation,sprite_direction_readability,palette_perspective_coherence,sparse_hud_life_readability`. Each has nonempty payload refs to unscaled source-fit evidence. Top evidence_refs is the deduplicated ordinal-path-sorted union. This is full source visual closure, not native runtime gameplay evidence. An S1-only PASS or R3 REFUTE does not satisfy it.

Rights receipt identity=`jianghu.qinghe_town_runtime_rights_review`; additional exact keys:

`reviewer_id, reviewer_role, producer_ids, independence_assertion, status, license, ownership_basis, ownership_limit, source_bundle_ref, source_ids, runtime_paths, reviewed_payloads, evidence_refs, historical_process_disposition_ref`.

reviewer_role=`INDEPENDENT_RIGHTS_REVIEWER`; same distinct-from-producers rule and independence literal. status=`VERIFIED_FOR_PROJECT_RUNTIME`. `license` exact keys `{name,url,reviewed_on,status,grant_summary,restrictions}`; nonempty strings, HTTPS url, ISO date reviewed_on, status same. These values must equal candidate.source_receipt.license field-for-field. Ownership fields nonempty and equal candidate receipt. source_bundle_ref equals closure/candidate. source_ids equals all closure.sources source IDs in their declared order. runtime_paths equals every candidate PNG/import pair in candidate.files order, exactly matching candidate.source_receipt.runtime_paths. reviewed_payloads equals subject.payloads in order, all refs equal. evidence_refs nonempty payload refs. historical_process_disposition_ref must identify the copied coordinator policy disposition; when reusing the 48 audited inputs it must retain SHA `0f1f4f89d5793ef1b965ad89b90d9cd07074c7d4e155e05b3feeeafcec7e25ca` and independent source audit SHA `7d438ab159c60b60c837ed6bb8ff0810d0679e8c0ac3e72a584115025ba63d45` must be represented in evidence_refs. Other sources need their own exact evidence and an equally explicit current-policy basis, not assumed coverage.

The current 48-source PASS plus user authority is sufficient known-input eligibility; no new human-only approval is required. Independent review of full intended sources and exact derived runtime bytes/imports remains mandatory and cannot exist for missing bytes. Grant summaries must limit the claim to supported use/derivation, acknowledge AI/provenance and third-party responsibilities, model-training/endorsement restrictions and personal nonrelease scope. Neither ownership title nor Human Acceptance is certified. Do not ask a runtime loader to decide legal questions; it enforces exact coordinator-reviewed receipts.

Adoption receipt identity=`jianghu.qinghe_town_adoption`; additional exact keys:

`decision_maker_id, adopted, rejected, visual_review_ref, rights_review_ref, runtime_paths, restrictions`.

decision_maker_id=`coordinator/root`; adopted=true/rejected=false; both review refs equal catalog refs; runtime_paths equals rights/candidate ordered PNG/import list; restrictions nonempty. The coordinator is not required to be a human and this is not Human Acceptance. It records adoption of the exact full source visual/rights pair, acknowledges historical receipt limits and any legacy out-of-pack surface, and authorizes only Town presentation.

Reviewers may be the same independent evidence agent for both specialties if genuinely independent of creators/runtime writers; no artificial requirement for a human or two different people. Source creator/runtime writer cannot self-review or self-adopt. Coordinator establishes that fact outside the product; hash pin locks the resulting decision. Any changed subject/resource/evidence requires new subject, reviews, adoption and catalog pin; do not edit a sealed admitted packet in place.

### 6. Public APIs and fail-closed algorithm

Exactly these public static APIs, no GameState/Node/authority input:

`validate_bundle(catalog_bytes: PackedByteArray, approved_catalog_sha256: String, bundle_bytes: Dictionary) -> PackedStringArray`

Pure validator. bundle_bytes is complete `{res_path:PackedByteArray}` including catalog and all graph members; no FS/network/texture allocation/mutation. It checks catalog_bytes matches bundle_bytes[CATALOG_PATH] and approved hash. Wrong types or any error produce nonempty errors in stable order. It invokes unchanged `QingheRuntimeVisualManifest.validate_dict(candidate, true, bundle_bytes)` after exact legacy file verification. There is no disable-verification argument or auto-version fallback. The test-only in-memory bundle is not a way to override production approval.

`load_verified(catalog_path: String, approved_catalog_sha256: String) -> Dictionary`

Production reader accepts only CATALOG_PATH and the implementation's independently installed approved hash; rejects an empty/unknown pin. It enumerates the exact ROOT set, rejects reparse/path aliases, reads files once into detached byte buffers, validates all bytes/schemas/receipts/member closure with validate_bundle, decodes every PNG from those verified buffers, then creates all ImageTexture resources from those decoded buffers (do not reload potentially stale ResourceLoader cache by path). Any missing/changed file, decode/allocation failure or new validation error returns exactly `{ok:false,status:"REJECTED",errors:<nonempty PackedStringArray>,catalog:{}}`. No partial texture catalog escapes and no fallback asset is returned by the loader. Refuse non-export project layouts if exact source/import/receipt bytes cannot be verified; export/PCK support is a separate future contract.

Successful return has exactly `{ok:true,status:"LOADED_NOT_BOUND",errors:[],catalog:<detached Dictionary>}`. Successful catalog exact keys: `pack_id,consumer,implementation_baseline,catalog_sha256,bindings,building_fits,actor_fits,animation_timing,textures,human_acceptance`. bindings is a deep detached copy of the required legacy semantic arrays grouped by exact keys `terrain_bindings,building_bindings,silhouettes,player_animation,living_icon_bindings,hud_bindings`; textures is file_id -> newly decoded Texture2D. All metadata is read-only by contract, returned defensive copies; resources are never mutated by consumers. Use nearest filtering and disabled repeat on the Town/Journal consumer; no smooth transform or fractional scaling. Import exact policy remains lossless mode 0, no mipmaps, fix_alpha_border=true, premult_alpha=false, size_limit=0; every sidecar is separately byte-verified through legacy validation.

Order: catalog pin and strict shape -> subject/ref/closed membership -> every payload byte -> candidate schema/v1 pins -> full closure/fit/ZIP ancestry -> exact visual/rights/adoption receipts -> all PNG decode -> all texture allocation -> return complete detached catalog. Aggregate diagnostic errors within a phase in stable path order; never proceed to allocation after any error.

The screen may atomically install the successful complete catalog into local presentation state only; then and only then mark its ephemeral debug projection `BOUND`. Catalog on disk remains ADMITTED_NOT_BOUND; the legacy candidate stays NOT_BOUND. No state/save/receipt/RNG mutation. On load failure, clear any pending new catalog and use the complete pre-existing engineering renderer with an explicit failed-admission diagnostic and visual gate FAIL, not partial new art plus silent placeholder roofs/icons. A live hot-swap/reload feature is not authorized; each screen construction follows this gate once. Journal receives the same detached successful bundle through new `set_visual_catalog(catalog: Dictionary) -> void` before setup/refresh; invalid/empty catalog restores its legacy engineering view and emits no intent. This local public seam must be synchronized in skeleton CONTRACT.

Town draw behavior: source ground/road selection remains layout-driven; each building uses exact footprint and separately addressed exterior/roof/floor; current valid snapshot alone chooses layer/focus. Suppress old roof/floor/furnishing draw calls for the newly admitted components to avoid double-rendering. New floor art includes its own partitions/stair/bed while the existing interaction/collision authorities remain unchanged. Player row/frame selection uses admitted eight-state metadata, not old 1/2 columns. Living/HUD assets bind only to current DTO/control states and must not make a hidden control focusable or actionable. No loader, draw or animation callback may call a planner, simulator, reducer, RNG, save, market, law or travel authority.

### 7. Required schema oracles (not merely prose tests)

- Unmodified complete legacy candidate fixture passes only A14 v1 and remains NOT_BOUND; direct v1 bytes sent to v2 fail schema_id/version. v2 bytes sent to A14 fail exact top schema/classification. Mixed candidate/admitted keys fail; changing legacy consumer/old HEAD to A17 fails even if outer A17 pins are correct.
- Fully complete v2 synthetic bundle with trusted test pin passes pure validation, no mutation, and complete production resource load succeeds only for a coordinator-pinned real instance. Synthetic fixture PASS is never source/rights/visual admission.
- Catalog/subject/review/adoption baseline or consumer mismatch; wrong subject hash/count; swapping a review from another pack; changed runtime_paths order; wrong source subset; disposition omitted; reviewer is a producer; self-adoption; status PENDING/NOT_RUN/REFUTE; missing criterion/evidence; unknown fields; duplicate JSON keys: each rejects before texture allocation.
- Ordered closure omissions/duplicates/reordering, prototype aliases, missing clinic/Six Doors, missing either second floor, wrong north door/footprint/partition count, 57-count spoof with wrong pointers, geometry changed to fit art, transparent roof interior, identical floor substitution, stale archive/member/recipe/source/PNG/import byte/hash or unsafe path: each rejects. Visual semantics not mechanically provable must be independently REFUTEd; a boolean cannot bypass that review.
- One-frame walk, missing direction, overlap, invalid grid/pivot/role, full A16C sheet claimed from the one-idle eligibility receipt; partial source rights; extra NPC Chen Yu; battle roles/encounters/keys: each rejects.
- Added hidden/cache/sidecar member, missing listed file, case alias, duplicate ZIP member, reparse escape, resource decode/allocation failure: `{ok:false,catalog:{}}`, zero textures installed, old renderer explicit fallback, no state/save/RNG changes.

No implementation gate was run by this outputs-only planning task. The frozen schema gives the runtime writer concrete keys, file graph, public APIs and failure oracle. After this C0, A0 detached validation and unconfigured-production rejection may proceed without final source art. A1 production pin, real source loading and Town/Journal binding remain prohibited until complete source closure, independent source reviews and coordinator adoption.

## Canonical Town source coverage, exact A14 implementation baseline

Authority: `5d7819b1844b42677419d34dfb47d73eb0b3f21a` / tree `9466acae3c9e753e07358e1a4b133caad9f1757d`; `QingheTownLayout` and `QingheRuntimeVisualManifest` read via git show. All ordered arrays below are normative, not unordered set comparisons. HUMAN_ACCEPTANCE=NOT_RUN.

### Current disposition

Full canonical source closure: NOT_CLOSED. Full exact-derived runtime rights: PENDING. Runtime candidate/admission/binding: NOT_CREATED / NOT_ADMITTED / NOT_BOUND. No new raster or runtime resource was created in this planning task.

The sealed R3 packet, manifest SHA-256 `3387b7054b5cb9b2a5d7660c027dd74284297a71f0b6cae60160d5d9ca3d9845`, is REJECTED_REFERENCE_ONLY. Its technical hash/mask checks do not make its source mappings canonical. Its separate raw input files may be eligible only under the independent exact-source audit and coordinator disposition; that does not rehabilitate the R3 composites or visual verdict. R3's nine NPCs plus player are not the canonical nine silhouettes.

Runtime target root `R` below is exactly `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/`. Every planned PNG also requires its exact `<path>.import`; no planned path means that bytes currently exist. All building nominal dimensions equal authored world footprint dimensions. Use eight-pixel transparent gutter, source region [8,8,W,H], PNG dimensions [W+16,H+16], pivot [0,0], unit scale. Per-building exterior and roof are separate files; each floor raster has its own cutaway shell and floor. An opaque roof occludes the entire enclosed local [16,16,W-32,H-32] rectangle at alpha 255, while the file retains real transparent gutter.

### Six buildings / twenty architectural bindings / eight floors

Each prefix below is under `R/buildings/`; suffixes `_exterior.png`, `_roof.png`, `_floor_1.png` and, only where listed, `_floor_2.png` give the exact future paths. Exterior+roof always draw by default; only validated current site/floor replaces those two layers with its own floor raster. No building can borrow another's interior or roof region.

| Order; canonical ID; prefix | World footprint [x,y,w,h] | Door cell; edge; world rect | Exact floors; reachable cells | Existing R3 evidence and unresolved work |
|---|---|---|---|---|
| 0; qinghe.yunshang_cloth; yunshang_cloth | [128,80,208,224] | [14,18]; south; [224,288,16,16] | floor_1=124, floor_2=128 | R3 qinghe.yunshang_clothier is not an adopted alias. Raw clothier facade is eligible input only; canonical semantic adoption, real-size exterior/roof and both floors absent. |
| 1; qinghe.huichun_clinic; huichun_clinic | [432,80,208,224] | [33,18]; south; [528,288,16,16] | floor_1=129 | Missing appropriate clinic family. Food shop and courtyard/home must never be aliases. Needs recognizable clinic function and exact one-floor shell. |
| 2; qinghe.east_teahouse; east_teahouse | [736,64,240,240] | [53,18]; south; [848,288,16,16] | floor_1=162 | R3 exact exterior ID but no canonical floor binding, separate roof or gameplay-scale fit. Appropriate tea-house raw source is not closure. |
| 3; qinghe.sihai_inn; sihai_inn | [160,576,240,240] | [17,36]; north; [272,576,16,16] | floor_1=160, floor_2=162 | R3 exact exterior ID; generic cutaway is not two floors and was visually REFUTED. First work order creates one coherent shell/roof/floor1/floor2 family. |
| 4; qinghe.post_station; post_station | [544,576,240,224] | [41,36]; north; [656,576,16,16] | floor_1=149 | R3 qinghe.caravan_gate is not an adopted post-station alias. Explicit semantically reviewed adoption or new appropriate source plus one canonical floor required. |
| 5; qinghe.six_doors; six_doors | [1088,576,256,240] | [75,36]; north; [1200,576,16,16] | floor_1=174 | Missing appropriate Six Doors official premises. Never rename courtyard/home or food-shop art. Needs recognizable official identity, shell/roof and one floor. |

Exact stairs: Yunshang [19,7], world [304,112,16,16]; Sihai [23,48], world [368,768,16,16]. No other stairs/floor_2 allowed. Exact partitions and floor reachability must be copied as constraints from pinned layout, then verified by exhaustive unchanged `is_solid`/flood tests; art supplies no collision. Stage S closure ledger must list them per floor; Sihai work order already enumerates its exact local rectangles.

No presentation alias is currently adopted. A future source may have an old descriptive filename such as clothier, but its explicit source-to-canonical decision must be independently reviewed, its output paths must use the canonical ID, and it must fit this exact footprint. A label alone cannot change a source's depicted function. Clinic and Six Doors require appropriate actual depicted sources regardless of filename.

### Nine silhouettes (one player plus eight residents)

All nine PNGs are 32x48, pivot [16,44], exact ordered roles below. Runtime path prefix is `R/actors/`. A16C code-native NPC files exist and the 48-source audit covers the listed static files, but stylistic/scale/coherent-family review and runtime-derived hashes remain open. The player entry is the player, not an additional NPC called Chen Yu.

| Order | actor_id | Role | Planned file | Authored canonical site/floor/cell | Current eligible reference, not closure |
|---|---|---|---|---|---|
| 0 | npc.qinghe.chen_yu | player | chen_yu_silhouette.png | live accepted player coordinate | Audit covers A16C npcs/npc.qinghe.chen_yu.png and player/frames/idle_down_0.png separately; choose one explicitly; do not add a tenth actor. |
| 1 | npc.qinghe.liu_yunniang | resident | liu_yunniang.png | qinghe.yunshang_cloth/floor_1/[11,10] | A16C static eligible only |
| 2 | npc.qinghe.lin_wan | resident | lin_wan.png | qinghe.huichun_clinic/floor_1/[30,10] | A16C static eligible only |
| 3 | npc.qinghe.a_he | resident | a_he.png | qinghe.east_teahouse/floor_1/[49,10] | A16C static eligible only |
| 4 | npc.qinghe.shen_shuoshu | resident | shen_shuoshu.png | qinghe.east_teahouse/floor_1/[57,12] | A16C static eligible only |
| 5 | npc.qinghe.liang_sihai | resident | liang_sihai.png | qinghe.sihai_inn/floor_1/[13,42] | A16C static eligible only |
| 6 | npc.qinghe.song_sao | resident | song_sao.png | qinghe.sihai_inn/floor_1/[20,46] | A16C static eligible only |
| 7 | npc.qinghe.zhao_yicheng | resident | zhao_yicheng.png | qinghe.post_station/floor_1/[44,42] | A16C static eligible only |
| 8 | npc.qinghe.lu_qing | resident | lu_qing.png | qinghe.six_doors/floor_1/[78,43] | A16C static eligible only; R3 cart overlap is rejected staging. |

Do not use art to select schedule, presence, identity, locality, focus, targetability or crime/witness rules. The eight layout identities stay eight. Exterior ambient projections are decorative reused presentation, not additional canonical residents. Existing legacy rival spar rendering is an explicitly unchanged out-of-pack surface; this Town catalog does not admit its battle assets or claim all-game visual completion. Evidence must disclose any such legacy visual surface, never silently label it as newly admitted art.

### Player's eight states, not eight frames

Planned sheet: `R/actors/chen_yu_idle_walk.png`, 32x48 cell grid, pivot [16,44]. Exact state order: `idle_down, idle_left, idle_right, idle_up, walk_down, walk_left, walk_right, walk_up`. Idle states each use one explicit frame; every walk state uses at least two non-overlapping frames and has its own explicit metadata. No mirroring/rotation inferred in loader; if a source workflow mirrors, bake it into separately verified derived frames and declare it in the source recipe.

Existing A16C mapping SHA-256 `618ae20042accce85dd3e2f0da10a3c938ee4cc09c88a1684f0d042440d81bc0` describes rows 0-3 (one idle each) and rows 4-7 (four walk frames each), on a 128x384 sheet: 20 frames. Only the used idle_down_0 is covered by the 48-PNG eligibility decision; neither that decision nor R3's one pose admits the other 19 frames/full sheet. Full source/derived byte review, no-overlap/bounds tests and independent 1x animation review are still required. The runtime adapter must consume admitted metadata instead of the old fixed two-walk-column loop. Accepted displacement drives facing/phase; blocked, modal, invalid or zero input settles idle and retains last accepted facing. Walk timing is 120ms/frame, cosmetic only.

### Terrain, living and HUD closure

| Ordered closure | Planned exact runtime bindings | Current evidence and missing step |
|---|---|---|
| terrain, road, water, wall, door, interior | R/terrain/terrain.png, road.png, water.png, wall.png, door.png, interior.png; each binding is one 16x16 region in a 32x32 transparent-padded tile at [8,8,16,16] | A16F water/ground, 13 A16P road tiles and four selected A15 pieces are eligible inputs only. Exact category mappings, full runtime fit and derived pixel/import/rights review absent. Water is presentation-only: do not invent a water collision plane; nonblocked map ground may not be portrayed as an impassable deep-water barrier. |
| clothing, food, rest, travel, buy, sell, hp_recovery, buff | R/life/clothing.png, food.png, rest.png, travel.png, buy.png, sell.png, hp_recovery.png, buff.png; one 16x16 region per padded 32x32 PNG | R3 only used food/rest/travel from A16S. All eight canonical categories must close explicitly; no source eligibility inferred for unused siblings. A buff icon is not implemented buff gameplay. |
| normal, focus, pressed, disabled, danger, success | R/hud/normal.png, focus.png, pressed.png, disabled.png, danger.png, success.png; each 24x24 nine-patch region in 40x40 padded PNG at [8,8,24,24], margins [8,8,8,8] | R3 used only normal HUD plus a few icons. Need six visibly distinguishable exact state assets and unmodified sparse/focus/intent behavior. Other sibling state files are not implicitly covered by the 48-source decision. |

Single-tile starter bindings deliberately do not require a new autotile/map schema. Terrain selection remains the existing layout-derived ground/road/wall/door/interior draw policy. If a reviewed richer bank/road connector family later needs a new public binding vocabulary, it requires another closed schema/version decision; the writer cannot add arbitrary keys or infer topology from images. Buildings remain the first source gap, not a pretext to change the 96x56, 16px map or the following/clamped 640x360 viewport.

Every one of the 57 semantic bindings (6 terrain + 20 architectural + 9 silhouettes + 8 animation states + 8 living + 6 HUD) requires a unique pointer to its legacy candidate binding, original-source ancestry, deterministic derivation record, exact output region and consumer registration. The nine static silhouettes and eight player-animation states are distinct metadata obligations, not seventeen actors. The full A14 ordered arrays must still pass unchanged. A partial Sihai slice records four ready architectural components, not a valid full candidate or admission.

## A191 detached frozen-subject validator integration authorization

Owner: coordinator/root. Input main `3993d2a064a6351d64ee8b851a133b8cdeea8a50`, tree `db918ab5338857d1d919f0c97ed454d36356fd27`. After independent exact review of this addendum, root may integrate and repair only `qinghe_town_environment_schema.gd` and its matching unit test from original PR58 commit `6d8270240a2294e3a5f2de2d62274c6cbbfa53b0`, on this isolated main-derived branch. This is a new bounded integration lease, not an inherited historical C0 writer restart or a new replacement C0 with the old parent.

The consumer is detached validation of the original frozen A38.2 subject only. Preserve original layout HEAD/tree/blob/SHA256 and floor-ledger hash/bytes constants; do not replace them with current main pins. No current Layout invocation, filesystem/resource loader, asset installation, catalog/v3 admission, Town/Journal binding, state/save/reducer/RNG mutation or production success is authorized. Inputs with current layout identity must reject under this frozen validator. The A190 applicability boundary remains in force: current-layout composition or admission requires a new independently reviewed ledger and exact consumer authorization.

Acceptance requires independent code/negative-case review, original valid fixture acceptance, malformed types/closed keys/identity/ledger drift rejection without script errors, unchanged input data, proportionate compilation/static/Python/full regression, and exact diff/consumer review. Tests use isolated user data. Runtime/visual/source/rights/Human Acceptance remain separate; this purely detached scope grants none of them. Shared documentation and Git transport remain root-owned; original packets, commits and other WIP remain unchanged. Any need beyond these two implementation paths returns to contract review before execution.

## A190 adoption applicability — frozen A38.2 schema, not a current-layout release

The following complete A38.2 text is adopted as the frozen schema and historical C0 record from commit `87504c42a5031cd699c423aa09671275cb76ab73`, tree `1529a62da3379349aece092a5aa2b0a26a485c9c`, direct parent `15f0042bc9e8e451f25415ba07ef2456021b2043`. Its original literals, pins, matrices, predecessor rejections and evidence ceilings remain unchanged. This adoption commit is not a replacement C0 with that parent and must not be represented as one.

Current integration input is main `28cfbaa395fcf46d9636f1472b6b4e674b3547c4`, tree `3a972655a0f34310878799b1db7f9e8b5aae63e5`. Its Layout blob is `64294eecb16354bf8d517d040911e59cfcaf72a6`, not the frozen `ccf6dc0706ffc1be6a5934835aebf6abe4353f5d`. The observed diff concerns violent-target seed/fingerprint helpers; unchanged geometry definitions do not waive the explicit head/blob-drift gate. Any use for current-layout composition or admission requires a newly independently reviewed ledger and exact-baseline consumer authorization. No silent regeneration, changed pin, compatible-by-shape shortcut or old approval inheritance is allowed.

Within the preserved block, `LATEST_SHARED_AUTHORITY_AND_WRITER_BASELINE`, "this replacement docs-only C0", implementation order, writer re-pin/restart and handoff language describe that historical C0 only. They are not a current dispatch. This batch neither reissues C0 nor re-pins/restarts a writer, authorizes the existing PR58 validator, admits assets, switches catalog versions, or binds Town/Journal. PR58 remains separately reviewable work; current implementation authorization is not granted here. Historical exact-C0 PASS can be recorded only against its original subject bytes, never as current-layout PASS.

A14/A17 runtime validators, their historical pins and current production-pin state remain unchanged. Future v3 remains unimplemented/unadmitted. Production/source/rights/art, native gameplay, visual and Human Acceptance gates remain separate and unmet by this document. The A38.2 public class and closed schema below retain normative meaning for their frozen subject; the applicability boundary above must travel with any reuse.

## A38.2 Qinghe environment-extension schema — replacement public C0 content

This is the closed schema/version decision required by the richer-bank rule above and the public-authority rule below. It closes only a presentation vocabulary for Qinghe Wang tiles, north/south door connectors, and modular props. It does not change `QingheTownLayout`, the 96x56 map, 16 px cell size, following/clamped 640x360 viewport, collision, reachability, doors, stairs, rest, interactions, state, save, RNG, simulation, market, law, travel, runtime admission, production readiness, native gameplay evidence, or Human Acceptance.

### A38.2 authority, identity, and evidence ceiling

- C0 source parent is exactly A36 HEAD `15f0042bc9e8e451f25415ba07ef2456021b2043`, tree `11dfc932ee3ee824589ddee0b0179160fb511160`.
- Layout authority is `godot/labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd`, Git blob `ccf6dc0706ffc1be6a5934835aebf6abe4353f5d`, SHA-256 `a86aaeefa44a7c0bdeeecbdba7d09b419327cf3e503f6ad7ce96f469707e9fd4`.
- A35 screen HEAD `d07d07175b094995cc3773416af70badc59eb50c`, tree `28b74dc456c29955a69f96d272adee2b87d6183e`, screen blob `61d0ff4f96334ba88573cd4c26fd4facf4f1d476`, SHA-256 `ce91b77567c432d2f320524bef6af622c20aa19de04048eb76e188968a3155ad` is a sibling consumer reference only, not the C0/writer baseline.
- Pack identity remains `pack.qinghe.town.runtime.v1`; root remains `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/`. Resource identity is not schema version.
- Extension instance path is exactly `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/admission/environment_extension_v1.json`; floor ledger path is exactly `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/admission/floor_fit_ledger_v1.json`.
- Extension identity/version/classification are exactly `jianghu.qinghe_town_environment_extension` / `1` / `RUNTIME_TOWN_PRESENTATION_EXTENSION_CANDIDATE`; consumer is `A17_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR`; `runtime_binding_status=NOT_BOUND`; `human_acceptance=NOT_RUN`.
- Decision question is exactly `May these exact Qinghe Town Wang, door-connector, and modular-prop presentation bindings join a newly reviewed complete Town catalog without changing layout or gameplay authority?`
- Stop line is exactly `Presentation assets only; do not infer collision, interaction, state, save, RNG, simulation, runtime admission, gameplay completion, or Human Acceptance.`
- The independently rereviewed A38.2 packet has exact members: `A38_2_SCHEMA_CONTRACT.md` 27921 bytes / SHA-256 `1f107125066d21eb8704e232c50188f8c6789b62636dbd5e1c89174dc211309e`; `ENVIRONMENT_SCHEMA_V1.json` 80697 / `de92b14082b65cd547914d55654415c6be1e81651f86506323e286a11fea9c79`; `FLOOR_FIT_LEDGER.json` 16876 / `7ce68ebbfe9de519f34ae5fad6bdd15171f88cf5d8b8479da32af21b74ac6fd2`; `VALIDATION.md` 5152 / `688bbb2d3cf87efaebf56a773b60416a5aeff581495a1f223a0de1b2407a827f`; `PROCESS_RELEASE.json` 5102 / externally sealed SHA-256 `27c3c7c65bc36042de65a0b32a71ddc680d085dcb0fafabf7767af3444ab40c0`. Exact directory membership is those five names; the release lists itself with null in-file self hash and requires the external hash. Any missing/sixth/case-aliased member, nonself hash/count mismatch, non-null in-file self hash, or absent external release hash rejects.
- Independent A38.2 structural REFUTE PASSed 103 assertions with P0/P1/P2=`0/0/0`: report SHA-256 `6d86237819697ba53bf2d5dd22e4f8f4af4e0fa3de2d347e1a10101bf5e80e60`, machine receipt `3e903265d32f202538df94b8b4e0941bb5ce6d2f6b3ca22c68ee672daa3b6df9`; it checked 228/228 materialized key witnesses and all 160 RFC 6901 pointers. The independent floor/public REFUTE also PASSed with P0/P1/P2=`0/0/0`: report `253b341c73a2b6f573a4c894e1dd187892a98c4c7521ccfdb9681b3be261ff8e`, machine receipt `6c0e9fcccf2199302911eb26ff63af7f51478aae8cfabdb73bad0a2325d924d1`.
- A38.2 supersedes but does not mutate A38.1 release `a8a6fd5fd383f8e759c72c47bbda87db98d7f4b29bd4834ead1d107e79e98e06`. A38.1 and rejected C0 `33c963e33f63dfa568b4135e368eb44fe0578bac` / tree `f31da84a4a9a2efd8045acb5d1253a6dabd52abf` remain evidence only. Their blocking reviews are `af45f73953509d422ac78b61544c1f7f245a012458bfc7d5bcb621f006feb96f` and `7e797603298ad93e6167b37a6580fedebe0d94e35c1e73fb57019b79faee812c`; neither unlocks or grandfathers implementation.

These are contract/review bytes, not production or runtime authority. No planned path asserts that source/runtime bytes exist. Production pixels, palette freeze, recipes, ancestry, art/rights review, coordinator asset adoption, A17 v3 composition, catalog pin, consumer binding, native capture, and Human Acceptance remain separate gates.

### A38.2 exact JSON rules and instance shapes

Every object has exactly the listed keys, every key is required, and additional or duplicate JSON keys reject before dictionary construction. Arrays are ordered. Strings are actual strings and nonempty after trim where required; booleans are actual booleans; integers are finite mathematically integral JSON numbers, never numeric strings or booleans. SHA-256 is lowercase 64-hex of exact bytes; SHA-1 is lowercase 40-hex. Paths are lowercase ASCII `res://` paths under the exact root, with forward slashes and no traversal, backslash, drive path, empty/double segment, URL decoding, case alias, symlink/reparse alias, or network fetch. Null is allowed only where explicitly named below.

```text
EnvironmentExtension = {
  schema_id:string, schema_version:integer, pack_id:string, classification:string,
  consumer:string, asset_root:string, decision_question:string, stop_line:string,
  runtime_binding_status:string, human_acceptance:string,
  layout_authority:LayoutAuthority, floor_fit_ledger_ref:Ref,
  common_import_policy:ImportPolicy, counts:Counts, files:File[22],
  wang_topology:WangTopology, wang_sets:WangSet[5],
  wang_bindings:WangBinding[80], connector_atlas:ConnectorAtlas, props:Prop[28]
}
LayoutAuthority = {head_sha:sha1, tree_sha:sha1, path:string, git_blob_sha1:sha1, sha256:sha256}
Ref = {path:lowercase_safe_res_path, sha256:sha256, byte_count:positive_integer}
ImportPolicy = {compress_mode:integer, mipmaps_generate:boolean, fix_alpha_border:boolean,
  premult_alpha:boolean, size_limit:integer, runtime_filter:string, runtime_repeat:string}
Counts = {runtime_pngs:positive_integer, runtime_import_sidecars:positive_integer,
  semantic_bindings:positive_integer, wang_sets:positive_integer, wang_cells:positive_integer,
  wang_bindings:positive_integer, connector_cells:positive_integer, prop_entries:positive_integer,
  runtime_prop_files:positive_integer, derivation_only_props:positive_integer}
File = {id:lowercase_ascii_identifier, path:lowercase_safe_res_png_path_under_asset_root,
  sha256:sha256, byte_count:positive_integer, width:positive_integer, height:positive_integer,
  alpha_mode:STRAIGHT_WITH_REAL_TRANSPARENCY, import_path:exact_path_plus_.import,
  import_sha256:sha256, import_byte_count:positive_integer,
  role:TOWN_WANG_ATLAS|TOWN_CONNECTOR_ATLAS|TOWN_MODULAR_PROP}
WangTopology = {topology_id:string, id_authority:string, kind:string,
  bit_assignment:{north,east,south,west}, boundary_rule:string, membership_rule:string,
  diagonal_semantics:string, mask_order:integer[16], cells:WangCell[16]}
WangCell = {order:integer, mask:integer, north:boolean, east:boolean, south:boolean,
  west:boolean, atlas_cell:integer[2], region:integer[4]}
WangSet = {order:integer, wang_id:string, category:string, source_master_member_path:string,
  runtime_file_id:string, runtime_path:string, png_px:integer[2], content_region:integer[4],
  cell_px:integer[2], pivot:integer[2], topology_id:string, layer_role:string,
  binding_state:string, selection_authority:string, semantic_key_pattern:string}
WangBinding = {order:integer, pair:WangBindingPair, semantic_key:string}
WangBindingPair = {wang_set:absolute_RFC6901_pointer, topology_cell:absolute_RFC6901_pointer}
ConnectorAtlas = {atlas_id:string, id_authority:string, source_master_member_path:string,
  runtime_file_id:string, runtime_path:string, png_px:integer[2], content_region:integer[4],
  cell_px:integer[2], pivot:integer[2], composition_mode:string, component_rule:string,
  cells:ConnectorCell[4], forbidden_variants:string[7]}
ConnectorCell = {order:integer, connector_id:string, edge:NORTH|SOUTH,
  context:EXTERIOR|INTERIOR_FLOOR_1, atlas_cell:integer[2], region:integer[4], placement_rule:string}
Prop = {order:integer, prop_id:string, source_member_path:string,
  disposition:EMBEDDED_DERIVATION_ONLY|STANDALONE_PRESENTATION,
  runtime_file_id:null|string, runtime_path:null|string, png_px:integer[2], region:integer[4],
  pivot:integer[2], z_index:integer, occlusion_mode:NONE|DRAW_ORDER_ONLY,
  binding_state:DERIVATION_ONLY|BOUND_EXISTING_LAYOUT|CATALOG_ONLY_UNPLACED,
  placements:Placement[], gameplay_authority:NONE}
Placement = {order:integer, site_id:string, floor_id:string, draw_rect_world_px:integer[4],
  source_of_truth:string, interaction_authority:NONE|string}
```

`layout_authority` equals the A36/layout values above. `floor_fit_ledger_ref` equals path `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/admission/floor_fit_ledger_v1.json`, SHA-256 `7ce68ebbfe9de519f34ae5fad6bdd15171f88cf5d8b8479da32af21b74ac6fd2`, byte count `16876`. Import policy is exactly `{compress_mode:0,mipmaps_generate:false,fix_alpha_border:true,premult_alpha:false,size_limit:0,runtime_filter:nearest,runtime_repeat:disabled}`. Counts are exactly `{runtime_pngs:22,runtime_import_sidecars:22,semantic_bindings:100,wang_sets:5,wang_cells:16,wang_bindings:80,connector_cells:4,prop_entries:28,runtime_prop_files:16,derivation_only_props:12}`.

Allowed literals are closed: file roles `TOWN_WANG_ATLAS|TOWN_CONNECTOR_ATLAS|TOWN_MODULAR_PROP`; Wang categories `TERRAIN|ROAD|WATER|WALL|INTERIOR`; layer roles `EXTERIOR_BASE|EXTERIOR_SURFACE|EXTERIOR_DECOR|INTERIOR_BASE`; binding states `DERIVATION_ONLY|BOUND_EXISTING_LAYOUT|CATALOG_ONLY_UNPLACED`; prop dispositions `EMBEDDED_DERIVATION_ONLY|STANDALONE_PRESENTATION`; occlusion `NONE|DRAW_ORDER_ONLY`; door edges `NORTH|SOUTH`; contexts `EXTERIOR|INTERIOR_FLOOR_1`.

### A38.2 exact 22-file graph

`files` uses this exact order, ID, path, geometry, and role. Each actual instance supplies non-placeholder positive byte counts and exact SHA-256 for the PNG and exact `<path>.import`; all 44 paths must be present once in the detached bundle and no extra member is permitted. Every PNG is RGBA8 with real transparent pixels and the common import policy above.

| # | File ID | Exact PNG path | px | Role |
|---:|---|---|---:|---|
| 0 | `wang_terrain_nesw16` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/terrain/wang/terrain_nesw16.png` | 80x80 | `TOWN_WANG_ATLAS` |
| 1 | `wang_road_nesw16` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/terrain/wang/road_nesw16.png` | 80x80 | `TOWN_WANG_ATLAS` |
| 2 | `wang_water_nesw16` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/terrain/wang/water_nesw16.png` | 80x80 | `TOWN_WANG_ATLAS` |
| 3 | `wang_wall_nesw16` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/terrain/wang/wall_nesw16.png` | 80x80 | `TOWN_WANG_ATLAS` |
| 4 | `wang_interior_nesw16` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/terrain/wang/interior_nesw16.png` | 80x80 | `TOWN_WANG_ATLAS` |
| 5 | `connector_door_transitions` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/terrain/connectors/door_transitions.png` | 80x32 | `TOWN_CONNECTOR_ATLAS` |
| 6 | `prop_notice_board_blank` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/notice_board_blank.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 7 | `prop_market_stall` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/market_stall.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 8 | `prop_cart` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/cart.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 9 | `prop_lantern` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/lantern.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 10 | `prop_crates` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/crates.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 11 | `prop_sacks` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/sacks.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 12 | `prop_barrel` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/barrel.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 13 | `prop_fence_post` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/fence_post.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 14 | `prop_tree` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/tree.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 15 | `prop_shrub` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/shrub.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 16 | `prop_sign_yunshang_cloth` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/sign_yunshang_cloth.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 17 | `prop_sign_huichun_clinic` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/sign_huichun_clinic.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 18 | `prop_sign_east_teahouse` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/sign_east_teahouse.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 19 | `prop_sign_sihai_inn` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/sign_sihai_inn.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 20 | `prop_sign_post_station` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/sign_post_station.png` | 32x32 | `TOWN_MODULAR_PROP` |
| 21 | `prop_sign_six_doors` | `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/props/sign_six_doors.png` | 32x32 | `TOWN_MODULAR_PROP` |

### A38.2 Wang topology, sets, and 80 association bindings

`topology_id=town_wang_topology.nesw_4bit_v1`, with `id_authority=CONSUMER_LOCAL_PRESENTATION_KEY_NOT_GLOBAL_CONTENT_ID_OR_TAG`. `kind=ORTHOGONAL_NESW_SAME_SET_MASK`; bits are north `1`, east `2`, south `4`, west `8`; `boundary_rule=OUT_OF_BOUNDS_IS_NOT_MEMBER`; `membership_rule=BIT_IS_ONE_ONLY_WHEN_CARDINAL_NEIGHBOR_HAS_THE_SAME_EXPLICIT_PRESENTATION_SET_ID`; `diagonal_semantics=NONE`. Mask order is exactly `0..15`, row-major in a 4x4 content grid. Each atlas is 80x80 with transparent 8 px gutter, content `[8,8,64,64]`, cell `[16,16]`, pivot `[0,0]`.

| mask | N E S W | atlas cell | region |
|---:|---|---|---|
| 0 | 0 0 0 0 | `[0,0]` | `[8,8,16,16]` |
| 1 | 1 0 0 0 | `[1,0]` | `[24,8,16,16]` |
| 2 | 0 1 0 0 | `[2,0]` | `[40,8,16,16]` |
| 3 | 1 1 0 0 | `[3,0]` | `[56,8,16,16]` |
| 4 | 0 0 1 0 | `[0,1]` | `[8,24,16,16]` |
| 5 | 1 0 1 0 | `[1,1]` | `[24,24,16,16]` |
| 6 | 0 1 1 0 | `[2,1]` | `[40,24,16,16]` |
| 7 | 1 1 1 0 | `[3,1]` | `[56,24,16,16]` |
| 8 | 0 0 0 1 | `[0,2]` | `[8,40,16,16]` |
| 9 | 1 0 0 1 | `[1,2]` | `[24,40,16,16]` |
| 10 | 0 1 0 1 | `[2,2]` | `[40,40,16,16]` |
| 11 | 1 1 0 1 | `[3,2]` | `[56,40,16,16]` |
| 12 | 0 0 1 1 | `[0,3]` | `[8,56,16,16]` |
| 13 | 1 0 1 1 | `[1,3]` | `[24,56,16,16]` |
| 14 | 0 1 1 1 | `[2,3]` | `[40,56,16,16]` |
| 15 | 1 1 1 1 | `[3,3]` | `[56,56,16,16]` |

| Set order | Local Wang ID / category | Source master -> runtime file | Layer / state / selection authority |
|---:|---|---|---|
| 0 | `town_wang.terrain` / `TERRAIN` | `source/terrain/terrain_wang_master.png` -> `wang_terrain_nesw16` | `EXTERIOR_BASE`; `BOUND_EXISTING_LAYOUT`; `QingheTownLayout.is_road(cell)==false on exterior ground cells; building component coverage remains separate` |
| 1 | `town_wang.road` / `ROAD` | `source/terrain/road_wang_master.png` -> `wang_road_nesw16` | `EXTERIOR_SURFACE`; `BOUND_EXISTING_LAYOUT`; `QingheTownLayout.is_road(cell)==true` |
| 2 | `town_wang.water` / `WATER` | `source/terrain/water_wang_master.png` -> `wang_water_nesw16` | `EXTERIOR_DECOR`; `CATALOG_ONLY_UNPLACED`; `NONE_UNTIL_SEPARATE_PRESENTATION_CELL_LEDGER; never collision authority` |
| 3 | `town_wang.wall` / `WALL` | `source/terrain/wall_wang_master.png` -> `wang_wall_nesw16` | `EXTERIOR_DECOR`; `CATALOG_ONLY_UNPLACED`; `NONE_UNTIL_SEPARATE_PRESENTATION_CELL_LEDGER; never collision authority` |
| 4 | `town_wang.interior` / `INTERIOR` | `source/terrain/interior_wang_master.png` -> `wang_interior_nesw16` | `INTERIOR_BASE`; `CATALOG_ONLY_UNPLACED`; `NONE_WHILE_COMPLETE_FLOOR_RASTERS_OWN_INTERIOR_PRESENTATION` |

Each set uses the exact runtime path from the 22-file table, PNG/content/cell/pivot above, the topology ID, and semantic pattern `wang/<category lowercase>/mask_%02d`. `wang_bindings` is exactly 80 association-only records. For binding `b=0..79`, `set_order=floor(b/16)`, `cell_order=b%16`, `order=b`, `pair.wang_set=/wang_sets/<set_order>`, `pair.topology_cell=/wang_topology/cells/<cell_order>`, and `semantic_key=wang/<resolved category lowercase>/mask_<resolved mask as two decimal digits>`. Pointers are absolute RFC 6901 document pointers rooted at the extension instance; URI fragments, relative paths, `-`, and leading-zero indices other than `0` reject. All 80 pairs and keys are unique and in Cartesian order. A `WangBinding` must not copy `wang_id`, category, topology ID, file/path, mask, neighbor booleans, atlas cell, region, pivot, or selection authority; those remain solely on the two resolved nodes. This fixes rejected A38's nonexistent `/wang_sets/*/cells/*` model.

Graph constants are exactly `json_pointer_dialect=RFC_6901_ABSOLUTE_DOCUMENT_POINTER_NO_URI_FRAGMENT`, `json_pointer_base=environment_extension instance document root`, and `json_pointer_array_index_rule=canonical unsigned decimal with no leading zero except 0; '-' append token is forbidden`. Candidate pointer forms are `/wang_bindings/<wang_binding_order>`, `/connector_atlas/cells/<connector_order>`, and `/props/<original_prop_order>`; pair-pointer fields are `/wang_bindings/<wang_binding_order>/pair/wang_set` and `/wang_bindings/<wang_binding_order>/pair/topology_cell`. Candidate order is first `wang_bindings` 0..79, then connector cells 0..3, then props in original order filtered to `STANDALONE_PRESENTATION`.

Wang pixels never define collision, reachability, water/wall blocking, locality, floor, or interaction. All 16 cells in every atlas must be nonempty and pass native 1x repeated-tile seam boards without cracks or smoothing before production adoption.

### A38.2 door connector atlas

The sole connector atlas is `town_connector_atlas.door_transition_v1`, `id_authority=CONSUMER_LOCAL_PRESENTATION_KEY_NOT_GLOBAL_CONTENT_ID_OR_TAG`, source `source/terrain/door_transition_master.png`, file `connector_door_transitions`, exact path above, size 80x32, transparent gutter, content `[8,8,64,16]`, cell `[16,16]`, pivot `[0,0]`, composition `EXCLUSIVE_REPLACEMENT_OF_EXACT_DOOR_RECT`.

| order | Local connector ID | edge/context | atlas cell / region | placement |
|---:|---|---|---|---|
| 0 | `town_connector.door_exterior_south` | `SOUTH/EXTERIOR` | `[0,0]` / `[8,8,16,16]` | replace exact south door rect while exterior+roof is active |
| 1 | `town_connector.door_interior_south` | `SOUTH/INTERIOR_FLOOR_1` | `[1,0]` / `[24,8,16,16]` | replace exact south door rect only on validated `floor_1` |
| 2 | `town_connector.door_exterior_north` | `NORTH/EXTERIOR` | `[2,0]` / `[40,8,16,16]` | replace exact north door rect while exterior+roof is active |
| 3 | `town_connector.door_interior_north` | `NORTH/INTERIOR_FLOOR_1` | `[3,0]` / `[56,8,16,16]` | replace exact north door rect only on validated `floor_1` |

Component rule is exactly `The building component leaves the exact door rect transparent; exactly one connector cell supplies its pixels. Composite evidence, not the component alone, must make the door readable.` Double draw and empty composite both reject. Forbidden variants are exactly, in order, `east door`, `west door`, `open state`, `closed state`, `locked state`, `secret door`, `floor_2 door`. Selection uses validated building, door edge, and current floor only, never pixels.

Exact `placement_rule` strings by connector order are:

1. `Replace the exact south-edge door_world_rect while exterior+roof is active.`
2. `Replace the exact south-edge door_world_rect only on validated floor_1.`
3. `Replace the exact north-edge door_world_rect while exterior+roof is active.`
4. `Replace the exact north-edge door_world_rect only on validated floor_1.`

### A38.2 exact 28-prop vocabulary

All IDs are consumer-local presentation keys, all canvases 32x32 RGBA8, all pivots `[0,0]`, and all `gameplay_authority=NONE`. Props 0-11 are recipe inputs embedded into complete floor rasters and never a second runtime draw layer. Props 12-27 are standalone files above. Unless stated otherwise, region is `[0,0,32,32]`, occlusion `NONE`, and placements empty. The stair rows use region `[8,8,16,16]`, copied native 1:1 without resampling.

| # | Prop / source | disposition; state | runtime / z / occlusion | exact placement authority |
|---:|---|---|---|---|
| 0 | `visual_prop.qinghe.tea_counter` / `source/props/tea_counter.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 1 | `visual_prop.qinghe.tea_table` / `source/props/tea_table.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 2 | `visual_prop.qinghe.bed` / `source/props/bed.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | Sihai floor_2 `[180,607,32,32]`, local `[20,31,32,32]`, embed in floor raster; rest authority layout zone `[164,591,64,64]` |
| 3 | `visual_prop.qinghe.food_table` / `source/props/food_table.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 4 | `visual_prop.qinghe.clothing_rack` / `source/props/clothing_rack.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 5 | `visual_prop.qinghe.clinic_shelf` / `source/props/clinic_shelf.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 6 | `visual_prop.qinghe.medicine_counter` / `source/props/medicine_counter.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 7 | `visual_prop.qinghe.inn_counter` / `source/props/inn_counter.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 8 | `visual_prop.qinghe.stairs_up` / `source/props/stairs_up.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | Yunshang floor_1 draw `[306,114,16,16]`, cell `[19,7]`; Sihai floor_1 draw `[370,770,16,16]`, cell `[23,48]`; interaction each layout `stair_zone(cell).grow(8)` |
| 9 | `visual_prop.qinghe.stairs_down` / `source/props/stairs_down.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | Yunshang floor_2 and Sihai floor_2 at the same respective draw/cell/interaction values |
| 10 | `visual_prop.qinghe.post_desk` / `source/props/post_desk.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 11 | `visual_prop.qinghe.six_doors_desk` / `source/props/six_doors_desk.png` | `EMBEDDED_DERIVATION_ONLY`; `DERIVATION_ONLY` | null / 0 / `NONE` | none |
| 12 | `visual_prop.qinghe.notice_board_blank` / `source/props/notice_board_blank.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_notice_board_blank` / 15 / `NONE` | none |
| 13 | `visual_prop.qinghe.market_stall` / `source/props/market_stall.png` | `STANDALONE_PRESENTATION`; `BOUND_EXISTING_LAYOUT` | `prop_market_stall` / 30 / `DRAW_ORDER_ONLY` | street/exterior `[824,440,32,32]` from `QingheTownLayout.JUNCTION_POSITION-[16,16]`; existing junction/radius remains interaction authority |
| 14 | `visual_prop.qinghe.cart` / `source/props/cart.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_cart` / 20 / `NONE` | none |
| 15 | `visual_prop.qinghe.lantern` / `source/props/lantern.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_lantern` / 40 / `DRAW_ORDER_ONLY` | none |
| 16 | `visual_prop.qinghe.crates` / `source/props/crates.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_crates` / 20 / `NONE` | none |
| 17 | `visual_prop.qinghe.sacks` / `source/props/sacks.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_sacks` / 20 / `NONE` | none |
| 18 | `visual_prop.qinghe.barrel` / `source/props/barrel.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_barrel` / 20 / `NONE` | none |
| 19 | `visual_prop.qinghe.fence_post` / `source/props/fence_post.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_fence_post` / 20 / `NONE` | none |
| 20 | `visual_prop.qinghe.tree` / `source/props/tree.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_tree` / 40 / `DRAW_ORDER_ONLY` | none |
| 21 | `visual_prop.qinghe.shrub` / `source/props/shrub.png` | `STANDALONE_PRESENTATION`; `CATALOG_ONLY_UNPLACED` | `prop_shrub` / 20 / `NONE` | none |
| 22 | `visual_prop.qinghe.sign_yunshang_cloth` / `source/props/sign_yunshang_cloth.png` | `STANDALONE_PRESENTATION`; `BOUND_EXISTING_LAYOUT` | `prop_sign_yunshang_cloth` / 15 / `NONE` | street/exterior `[216,272,32,32]`, door `+[-8,-16]`; interaction `NONE` |
| 23 | `visual_prop.qinghe.sign_huichun_clinic` / `source/props/sign_huichun_clinic.png` | `STANDALONE_PRESENTATION`; `BOUND_EXISTING_LAYOUT` | `prop_sign_huichun_clinic` / 15 / `NONE` | street/exterior `[520,272,32,32]`, door `+[-8,-16]`; interaction `NONE` |
| 24 | `visual_prop.qinghe.sign_east_teahouse` / `source/props/sign_east_teahouse.png` | `STANDALONE_PRESENTATION`; `BOUND_EXISTING_LAYOUT` | `prop_sign_east_teahouse` / 15 / `NONE` | street/exterior `[840,272,32,32]`, door `+[-8,-16]`; interaction `NONE` |
| 25 | `visual_prop.qinghe.sign_sihai_inn` / `source/props/sign_sihai_inn.png` | `STANDALONE_PRESENTATION`; `BOUND_EXISTING_LAYOUT` | `prop_sign_sihai_inn` / 15 / `NONE` | street/exterior `[264,560,32,32]`, door `+[-8,-16]`; interaction `NONE` |
| 26 | `visual_prop.qinghe.sign_post_station` / `source/props/sign_post_station.png` | `STANDALONE_PRESENTATION`; `BOUND_EXISTING_LAYOUT` | `prop_sign_post_station` / 15 / `NONE` | street/exterior `[648,560,32,32]`, door `+[-8,-16]`; interaction `NONE` |
| 27 | `visual_prop.qinghe.sign_six_doors` / `source/props/sign_six_doors.png` | `STANDALONE_PRESENTATION`; `BOUND_EXISTING_LAYOUT` | `prop_sign_six_doors` / 15 / `NONE` | street/exterior `[1192,560,32,32]`, door `+[-8,-16]`; interaction `NONE` |

Only the market stall and six signs are layout-bound. The other nine standalone props remain catalog-only/unplaced until a separately reviewed exact presentation placement ledger exists. A prop may never add collision, price, loot, rest, schedule, witness/crime, interaction, state, or save meaning.

Every field of all twelve nonempty `Placement` records is normative:

| Prop order / ID | Placement order | Site / floor | Draw rect | Exact `source_of_truth` | Exact `interaction_authority` |
|---|---:|---|---|---|---|
| 2 / `visual_prop.qinghe.bed` | 0 | `qinghe.sihai_inn` / `floor_2` | `[180,607,32,32]` | `FLOOR_FIT_LEDGER order 5; embed into sihai_inn_floor_2` | `QingheTownLayout.sihai_inn_rest_zone=[164,591,64,64]` |
| 8 / `visual_prop.qinghe.stairs_up` | 0 | `qinghe.yunshang_cloth` / `floor_1` | `[306,114,16,16]` | `FLOOR_FIT_LEDGER order 0; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review` | `QingheTownLayout.stair_zone([19,7]).grow(8)` |
| 8 / `visual_prop.qinghe.stairs_up` | 1 | `qinghe.sihai_inn` / `floor_1` | `[370,770,16,16]` | `FLOOR_FIT_LEDGER order 4; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review` | `QingheTownLayout.stair_zone([23,48]).grow(8)` |
| 9 / `visual_prop.qinghe.stairs_down` | 0 | `qinghe.yunshang_cloth` / `floor_2` | `[306,114,16,16]` | `FLOOR_FIT_LEDGER order 1; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review` | `QingheTownLayout.stair_zone([19,7]).grow(8)` |
| 9 / `visual_prop.qinghe.stairs_down` | 1 | `qinghe.sihai_inn` / `floor_2` | `[370,770,16,16]` | `FLOOR_FIT_LEDGER order 5; copy the declared 16x16 source region at native 1:1 with no resampling; recipe requires independent review` | `QingheTownLayout.stair_zone([23,48]).grow(8)` |
| 13 / `visual_prop.qinghe.market_stall` | 0 | `street` / `exterior` | `[824,440,32,32]` | `QingheTownLayout.JUNCTION_POSITION-[16,16]` | `QingheTownLayout.JUNCTION_POSITION and existing market radius` |
| 22 / `visual_prop.qinghe.sign_yunshang_cloth` | 0 | `street` / `exterior` | `[216,272,32,32]` | `yunshang door_world_rect.position+[-8,-16]` | `NONE` |
| 23 / `visual_prop.qinghe.sign_huichun_clinic` | 0 | `street` / `exterior` | `[520,272,32,32]` | `huichun door_world_rect.position+[-8,-16]` | `NONE` |
| 24 / `visual_prop.qinghe.sign_east_teahouse` | 0 | `street` / `exterior` | `[840,272,32,32]` | `east_teahouse door_world_rect.position+[-8,-16]` | `NONE` |
| 25 / `visual_prop.qinghe.sign_sihai_inn` | 0 | `street` / `exterior` | `[264,560,32,32]` | `sihai door_world_rect.position+[-8,-16]` | `NONE` |
| 26 / `visual_prop.qinghe.sign_post_station` | 0 | `street` / `exterior` | `[648,560,32,32]` | `post_station door_world_rect.position+[-8,-16]` | `NONE` |
| 27 / `visual_prop.qinghe.sign_six_doors` | 0 | `street` / `exterior` | `[1192,560,32,32]` | `six_doors door_world_rect.position+[-8,-16]` | `NONE` |

### A38.2 exact floor-fit ledger and authority boundary

Ledger top-level keys are exactly `{schema_id,schema_version,status,pack_id,authority,coordinate_system,closed_counts,global_invariants,floors,admission_gates,negative_cases,evidence_ceiling,human_acceptance,handoff_token}`. Identity/version/status are `jianghu.qinghe_town_floor_fit_ledger` / `1` / `PROPOSAL_READY_FOR_INDEPENDENT_REVIEW`; pack is unchanged; `human_acceptance=NOT_RUN`; handoff token is `A38_FLOOR_FIT_LEDGER_READY_FOR_INDEPENDENT_REVIEW`. `authority` keys are exactly `{a35_head_sha,a35_tree_sha,a35_role,a36_head_sha,a36_tree_sha,a36_role,a26_head_sha,a26_tree_sha,layout_path,layout_git_blob_sha1,layout_sha256,town_screen_path,town_screen_git_blob_sha1,town_screen_sha256,town_screen_role,skeleton_contract_git_blob_sha1,skeleton_spec_git_blob_sha1}`. A26 is `fcad939aa0c027f88629960aaed996bb709b76cd` / tree `fca720bf474b287c5ede77ddc91066fbacdea12b`; screen path is `godot/labs/skeleton_lab/screens/qinghe_town/qinghe_town.gd`; source-baseline contract/spec blobs are `e89c808136965feaee7eac893bc48b886b8d578c` / `9fd9397870c37756224a9e7563b2b8adec835894`. The exact role literals are `a35_role=SIBLING_SCREEN_UI_CONSUMER_REFERENCE_ONLY_NOT_WRITER_BASELINE`, `a36_role=LATEST_SHARED_AUTHORITY_AND_WRITER_BASELINE`, and `town_screen_role=A35_SIBLING_CONSUMER_REFERENCE_ONLY_NOT_PRESENT_IN_A36_WRITER_BASELINE`.

`coordinate_system` keys are exactly `{cell_size_px,map_grid_cells,map_px,world_cell_rect_formula,component_local_cell_formula,rect_order,ordering}` with `[16,16]`, `[96,56]`, `[1536,896]`, formulas `[cell_x*16,cell_y*16,width_cells*16,height_cells*16]` and `[world_x-footprint_x,world_y-footprint_y,width_cells,height_cells]`, rect order `x,y,width,height`, and ordering `BUILDINGS order, then each building floors order, then partition array order`. Closed counts are `{building_count:6,floor_count:8,partition_rect_count:16,stair_floor_assignment_count:4,rest_bed_assignment_count:1}`.

`global_invariants` has exactly these ten keys and values:

```json
{
  "collision_owner": "QingheTownLayout.is_solid and its exact BUILDINGS constants",
  "art_is_collision_authority": false,
  "floor_ring_rule": "Every interior floor has a one-cell solid footprint ring; only floor_1 door_cell is an opening.",
  "floor_2_buildings": ["qinghe.yunshang_cloth", "qinghe.sihai_inn"],
  "stair_buildings": ["qinghe.yunshang_cloth", "qinghe.sihai_inn"],
  "bed_buildings": ["qinghe.sihai_inn"],
  "stair_draw_offset_px": [2, 2],
  "stair_draw_offset_is_gameplay_authority": false,
  "floor_pixels_may_change_collision": false,
  "floor_pixels_may_create_interactions": false
}
```

Floor shape is exactly `{order,building_id,floor_id,footprint_world_cells,floor_runtime_path,door,partitions,stair,bed,reachable_cell_count}`. Door is `{world_cell,edge,floor_role,world_rect_px,component_local_rect_px,connector_id}`. Partition is `{order,world_cells,component_local_cells,world_rect_px,component_local_rect_px}`. Stair is `{state,world_cell,component_local_cell,authority_world_rect_px,component_local_rect_px,consumer_draw_offset_px,consumer_draw_rect_world_px,interaction_zone_world_px,prop_id}`. Bed is `{state,visual_rect_world_px,component_local_rect_px,interaction_zone_world_px,prop_id}`. Absent stair/bed values use `state=NONE` with all other fields null; floor-2 doors are `SOLID_BOUNDARY` with null connector.

| # | building/floor; footprint; exact floor path | door cell/edge/role; world/local px; connector | ordered partitions world -> local cells | stair | bed | reachable |
|---:|---|---|---|---|---|---:|
| 0 | `qinghe.yunshang_cloth/floor_1`; `[8,5,13,14]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/yunshang_cloth_floor_1.png` | `[14,18]` south ENTRY_EXIT; `[224,288,16,16]` / `[96,208,16,16]`; `town_connector.door_interior_south` | `[15,6,1,4]` -> `[7,1,1,4]`; `[15,11,1,5]` -> `[7,6,1,5]` | `STAIRS_UP` `[19,7]/[11,2]`; authority `[304,112,16,16]`; draw `[306,114,16,16]`; zone `[296,104,32,32]` | NONE | 124 |
| 1 | `qinghe.yunshang_cloth/floor_2`; `[8,5,13,14]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/yunshang_cloth_floor_2.png` | `[14,18]` south SOLID_BOUNDARY; `[224,288,16,16]` / `[96,208,16,16]`; null | `[13,10,2,1]` -> `[5,5,2,1]`; `[16,10,2,1]` -> `[8,5,2,1]` | `STAIRS_DOWN` same cells/rects | NONE | 128 |
| 2 | `qinghe.huichun_clinic/floor_1`; `[27,5,13,14]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/huichun_clinic_floor_1.png` | `[33,18]` south ENTRY_EXIT; `[528,288,16,16]` / `[96,208,16,16]`; `town_connector.door_interior_south` | `[34,11,2,1]` -> `[7,6,2,1]`; `[37,11,2,1]` -> `[10,6,2,1]` | NONE | NONE | 129 |
| 3 | `qinghe.east_teahouse/floor_1`; `[46,4,15,15]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/east_teahouse_floor_1.png` | `[53,18]` south ENTRY_EXIT; `[848,288,16,16]` / `[112,224,16,16]`; `town_connector.door_interior_south` | `[53,5,1,4]` -> `[7,1,1,4]`; `[53,10,1,4]` -> `[7,6,1,4]` | NONE | NONE | 162 |
| 4 | `qinghe.sihai_inn/floor_1`; `[10,36,15,15]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/sihai_inn_floor_1.png` | `[17,36]` north ENTRY_EXIT; `[272,576,16,16]` / `[112,0,16,16]`; `town_connector.door_interior_north` | `[17,39,1,4]` -> `[7,3,1,4]`; `[17,44,1,6]` -> `[7,8,1,6]` | `STAIRS_UP` `[23,48]/[13,12]`; authority `[368,768,16,16]`; draw `[370,770,16,16]`; zone `[360,760,32,32]` | NONE | 160 |
| 5 | `qinghe.sihai_inn/floor_2`; `[10,36,15,15]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/sihai_inn_floor_2.png` | `[17,36]` north SOLID_BOUNDARY; `[272,576,16,16]` / `[112,0,16,16]`; null | `[18,39,1,4]` -> `[8,3,1,4]`; `[18,44,1,3]` -> `[8,8,1,3]` | `STAIRS_DOWN` same cells/rects | REST_BED visual `[180,607,32,32]`; local `[20,31,32,32]`; zone `[164,591,64,64]` | 162 |
| 6 | `qinghe.post_station/floor_1`; `[34,36,15,14]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/post_station_floor_1.png` | `[41,36]` north ENTRY_EXIT; `[656,576,16,16]` / `[112,0,16,16]`; `town_connector.door_interior_north` | `[35,42,6,1]` -> `[1,6,6,1]`; `[42,42,2,1]` -> `[8,6,2,1]` | NONE | NONE | 149 |
| 7 | `qinghe.six_doors/floor_1`; `[68,36,16,15]`; `res://labs/skeleton_lab/assets/qinghe_town_runtime_v1/buildings/six_doors_floor_1.png` | `[75,36]` north ENTRY_EXIT; `[1200,576,16,16]` / `[112,0,16,16]`; `town_connector.door_interior_north` | `[75,40,1,4]` -> `[7,4,1,4]`; `[75,45,1,5]` -> `[7,9,1,5]` | NONE | NONE | 174 |

`stair.state` accepts exactly `STAIRS_UP`, `STAIRS_DOWN`, or `NONE`; `UP` and `DOWN` are forbidden aliases. World/local pixel rectangles are exact 16x conversions. `STAIRS_UP` rows use `visual_prop.qinghe.stairs_up`; `STAIRS_DOWN` rows use `visual_prop.qinghe.stairs_down`; the bed uses `visual_prop.qinghe.bed`. Exhaustive unchanged `is_solid`/flood tests retain `[124,128,129,162,160,162,149,174]`. Stair authority is the 16x16 cell and `[2,2]` is draw-only. The Sihai bed local `[20,31]` is deliberately non-grid and must not be rounded. Art depicts this ledger but never replaces or recalculates collision, transition, reachability, door, stair, bed/rest, focus, or save authority. Any A36/layout blob drift requires a new independently reviewed ledger.

The ordered six `admission_gates` strings are exactly:

1. `Every scalar and ordered rectangle must equal QingheTownLayout at the pinned layout blob.`
2. `Every world/local/pixel rectangle conversion must recompute exactly at 16 px per cell.`
3. `Exhaustive is_solid/flood tests must retain reachable counts [124,128,129,162,160,162,149,174].`
4. `Only Yunshang and Sihai may have floor_2 or stairs; only Sihai floor_2 may bind REST_BED.`
5. `Floor art must depict the ledger but cannot change or become the collision, transition, reachability, or rest authority.`
6. `Any authority head/blob drift requires a newly reviewed ledger; no silent regeneration or best-effort fallback.`

The ordered eight `negative_cases` strings are exactly:

1. `reorder, merge, split, omit, or add a partition rectangle`
2. `convert the stair +2,+2 draw offset into a gameplay cell or interaction anchor`
3. `round the Sihai bed's [20,31] component-local pixel anchor to a 16 px cell`
4. `depict a functional floor_2 door even though the ring is solid there`
5. `add stairs or floor_2 to any other building`
6. `add a rest bed to Yunshang or any floor other than Sihai floor_2`
7. `change geometry or reachable counts to fit final art`
8. `infer collision, door, stair, bed, focus, interaction, or save state from pixels`

The exact floor-ledger evidence ceiling is `Machine-checkable design ledger copied from exact current layout and renderer only. It does not prove any production raster exists, fits visually, is admitted, is bound, or has Human Acceptance.`

### A38.2 binding graph and public APIs

Candidate binding order is exactly `/wang_bindings/0..79`, then `/connector_atlas/cells/0..3`, then `/props/<original_order>` for the sixteen standalone props, giving `80+4+16=100` unique nodes. Connector semantic keys are `connector/<connector_id after town_connector.>`; prop semantic keys are `prop/<prop_id after visual_prop.qinghe.>`. Every pointer resolves once and every semantic key is unique.

The public class is `QingheTownEnvironmentSchema`, a pure `RefCounted`, with exactly:

```gdscript
validate_floor_ledger(ledger: Variant) -> PackedStringArray
validate_bundle(extension_bytes: PackedByteArray, floor_ledger_bytes: PackedByteArray, bundle_bytes: Dictionary) -> PackedStringArray
```

`validate_floor_ledger` enforces exact shapes, types, order, counts, constants, rectangles, conversions, door/stair/bed facts, reachable counts, authority pins, and evidence ceiling without mutating input. `validate_bundle` parses strict UTF-8/JSON with duplicate-key detection; verifies floor bytes against the extension ref; requires exact 22 PNG + 22 import detached `PackedByteArray` members; verifies IDs/paths/counts/hashes, PNG geometry/alpha, import policy, topology, 80 pair pointers, 100 binding graph, connectors, props, and ledger; and returns stable ordered errors. Missing/wrong-type members reject before decode. Neither API may use Node, filesystem, network, texture allocation, `ResourceLoader`, GameState, RNG, reducer, save, runtime root, catalog pin, consumer binding, mutable state, or disk fallback. No verification-disable option, schema coercion, unordered-set substitution, partial success, per-file fallback, or input mutation exists.

A complete synthetic fixture proves only this validator. It never proves source existence, art quality, rights, admission, binding, gameplay, capture, or Human Acceptance.

### A38.2 compatibility and future all-or-nothing v3

- A14 v1 is byte-unchanged and validates only the original 50 PNG / 50 import / 57 semantic-binding candidate. Do not append extension keys/files or alter historical pins, arrays, methods, or tests.
- A17 catalog/schema v2 is byte-unchanged and fail-closed: it rejects every extension member as an unexpected root file. No extension file may be installed beneath the root while v2 is authoritative; no v2 packet is edited or relabeled.
- A future synchronized A17 v3 may compose exactly one unchanged valid A14 v1 candidate and one valid environment-extension v1: 72 PNGs, 72 imports, 157 semantic bindings (`50+22`, `50+22`, `57+100`). This is only a possible future contract input, not v3 implementation/admission authority.
- There is no automatic migration. V3 needs a new exact subject and payload graph, full ancestry/recipes, independent exact-byte visual and rights PASSes, coordinator adoption, nonempty catalog pin, and separately leased atomic consumer switch. Any changed asset, recipe, ledger, source, review, adoption, baseline, or pin invalidates the subject; sealed packets are never edited in place.
- Installation/draw replacement is atomic. Any error preserves the complete old engineering renderer with explicit failed-admission diagnostic. Where v3 binds these surfaces, old starter/furnishing/sign/market layers are suppressed; old and new never draw together. Catalog versions add no GameState/save field or migration.

### A38.2 reject oracle, ownership, and implementation gate

Reject unknown/missing/extra/duplicate/reordered/case-aliased/unsafe keys, paths, IDs, files, and pointers; malformed JSON/UTF-8/nonfinite numbers; bad hashes/counts/imports/PNG dimensions/gutters; dangling/relative/fragment/noncanonical/wrong-kind/duplicate/reordered/non-Cartesian Wang pointers or mismatched derived keys; copied Wang authority; wrong bits/cells/regions; diagonal semantics; smoothing/resampling; door double-render/empty composite/unsupported variants; unplaced draws; derivation-only props as a second layer; stair/bed rounding; art-derived gameplay; v1/v2/v3 mixtures; old/empty pins; self-review; missing sources/recipes; or promotion of A32/A37/synthetic/raw evidence into production/gameplay/Human proof.

Ownership stays separated: `QingheTownEnvironmentSchema` owns closed validation only; asset authors own pixels/masters/recipes/native 1x evidence; independent art/rights reviewers own exact-byte fit/provenance review; the coordinator owns adoption/pinning; A17 owns future catalog composition/admission; Town/Journal own presentation-only consumption; `QingheTownLayout` alone owns collision/doors/stairs/bed/reachability.

Implementation order is mandatory: exact A38.2 PASS (recorded above) -> this replacement docs-only C0 from exact A36 parent -> external record of real C0 parent/commit/tree and raw Git-blob hashes -> independent exact-C0 PASS -> coordinator re-pins/restarts a writer from accepted C0 -> only then may it modify exactly `godot/labs/skeleton_lab/qinghe_town_environment_schema.gd` and `godot/tests/unit/test_qinghe_town_environment_schema.gd`.

All other files remain read-only, including A14/A17, Town/Layout/Journal, assets, contracts/status/shared docs after C0, registries, project files, UID residues, and Git/PR transport. No generated `.uid`, production root, catalog pin, receipt, or asset may be staged. Existing untracked code created against A36 has no authority and must not be represented as C0-derived; it remains frozen until an accepted-C0 writer independently re-evaluates and replaces or repairs it under the new pin.

Stop line: contract/schema validation only. No runtime or production asset exists or is admitted/bound by this C0; no source/art/rights/native gameplay/Human Acceptance claim is made. `HUMAN_ACCEPTANCE=NOT_RUN`.

## A17 A0 — remove unnecessary source-to-parser serialization

Owner: coordinator/root. Status: COORDINATOR_ADOPTED_AFTER_INDEPENDENT_PASS, not a writer dispatch. This narrowly amends the dispatch order of the sealed canonical v2 packet, not its schemas, source closure, source quality, rights, binding or Human Acceptance gates.

Source program baseline: branch `codex/qinghe-town-runtime-asset-admission-a14`, HEAD `5d7819b1844b42677419d34dfb47d73eb0b3f21a`, tree `9466acae3c9e753e07358e1a4b133caad9f1757d`.

Inputs:

- v2 packet manifest SHA-256 `d0cb124caed524f1d51563a034e02e2156c922636bc7d20efd051afb24e13383`; main report `785725a50f4c7c53c4552bb296c73990090046d84edad54ca0b54a71697d8b62`; admitted schema `315e993371718aa50fb644f923734ce5542b2c60f1c45e2cc695a920809c52f0`.
- Independent v2 REFUTE report SHA-256 `400957594487a95f6d87798cb24cf8e9afff9f01dfc812c3ba55a6d67090330a`: P0=0/P1=0/P2=1. Sole remaining finding R1 is an avoidable dependency, not a source-admission defect.
- Explicit user full execution / anti-idle / asynchronous authority. Unknown WIP remains protected. No human gate is bypassed or fabricated.

### Exact supersession

The combined Stage A source-before-any-implementation wording in v2 main sections 2, 4 and 7 and the final sentence of schema section 7 is replaced by the following two steps. All other v2 requirements remain in force. The old sealed packet is preserved byte-exact; this addendum and its independent review are explicit co-authority for the new staging decision.

1. **A0 detached infrastructure, now executable after contract adoption and C0.** Documentation, pure bundle validation, deterministic negative fixtures and unconfigured-production rejection do not depend on final art. They may proceed in a clean isolated branch while outputs-only sources continue independently.
2. **A1 real admission/loading/binding, still blocked by exact full sources.** Installing a real production approval pin, creating/admitting/importing a real runtime source root, wiring Town/Journal, obtaining a successful real resource load or claiming binding still requires all 57 canonical semantic bindings, an unmodified-A14-valid candidate, exact derived bytes/imports, independent full-source visual and rights review, coordinator adoption and a verified approved catalog. A0 does not grant any A1 path or authority.

### C0 public synchronization

Independent PASS is recorded above; coordinator may create the fresh branch/worktree already named by v2 from exactly the source program baseline and commit exactly:

- `godot/labs/skeleton_lab/CONTRACT.md`
- `godot/labs/skeleton_lab/STATUS.md`

The public contract must embed the full normative v2 schema/keys/graph/APIs/legacy pins, canonical fit matrix and this A0/A1 split; a link only to private output files is insufficient. STATUS must say A14 is source-validation infrastructure, not bound art, and distinguish A0 code readiness from A1 source readiness and native/Human Acceptance. C0's real commit/tree/parent are recorded only after creation. Its parent is exactly 5d7819b; code/assets remain byte-identical to that parent. No invented C0 hash or dirty root baseline is permitted. Shared docs/PR/Git transport remain coordinator-owned.

### Future A0 writer lease

Proposed branch: `codex/qinghe-town-runtime-visual-integration-a17`.
Proposed worktree: `D:\Documents\Dev\Jianghu-wt-qinghe-town-runtime-visual-integration-a17`.
Before actual dispatch coordinator records the exact clean C0 HEAD/tree/parent, live remote refs, all-worktree census, four-path whitelist, owner and output root. No branch/path is assumed fresh without a live existence check.

Immutable role: runtime implementer. One objective: implement the frozen v2 detached catalog validation API and fail-closed unconfigured production entry point, with complete synthetic bundle and adversarial tests. Consumer: later A1 Town art integrator; no screen currently consumes the class.

Exact code lease, and no other tracked paths:

- `godot/labs/skeleton_lab/qinghe_runtime_visual_catalog.gd`
- `godot/labs/skeleton_lab/qinghe_runtime_visual_catalog.gd.uid`
- `godot/tests/unit/test_qinghe_runtime_visual_catalog.gd`
- `godot/tests/unit/test_qinghe_runtime_visual_catalog.gd.uid`

Exclusive logs/evidence: `D:\Documents\Dev\Jianghu-outputs\qinghe-a17-a0-detached-validator-20260903\**`.

Real `assets/qinghe_town_runtime_v1/**`, Town, Journal, existing A14 validator/tests, all existing tests/assets, layout, core/sim/reducer/save/RNG, contracts/status/shared docs, registry/IDs, battle, main handlers and PR refs remain read-only. No general boundary exception or extra helper module is granted. Tests may create only clearly synthetic ephemeral fixture bytes/outputs under the leased test/log roots, never a production catalog, approval record or user save.

### Hard A0 boundary and negative cases

- `APPROVED_CATALOG_SHA256` is exactly the empty string in A0. `load_verified` checks the production pin and fixed path before filesystem read, PNG decoding or texture allocation, and therefore always returns `ok=false`, `status=REJECTED`, nonempty errors and an empty catalog in this stage. No caller argument, option, state, environment, test fixture or hidden setting may override the constant.
- Implement `validate_bundle` as a pure detached byte validator per v2. Synthetic fixtures may use a computed fixture trust pin only for this pure method. They do not install resources or establish source/rights/visual adoption. No production success/load/bind test may be marked PASS before real sources exist.
- Before invoking unchanged A14 validation, preflight **every** candidate PNG/import/retained-source path and require a PackedByteArray in the supplied bundle. A14's fallback FileAccess path must be unreachable from the pure wrapper, including missing or wrong-type overrides naming a real on-disk file. Reject without consulting disk; do not repair a missing bundle by reading files.
- Detect duplicate JSON keys before dictionary construction. Preserve exact v1/v2/mixed-schema, closed key/type/order, pin, ref/byte-count/hash, payload/archive membership, path/case alias, ancestry/recipe, geometry/roof/animation, independent review/adoption and source-closure oracles from v2.
- `implementation_baseline` in a future successful catalog means the source/program Baseline 5d7819b/9466aca. C0/final Git identities remain separate build evidence. A0 cannot return a successful production catalog.
- Tests prove stable errors, no mutation of supplied bytes/dictionaries, full synthetic-positive validation, all malformed/missing/stale/reordered/aliased/mixed/self-authored-review negatives, and empty-pin/path/argument rejection. They must retain all existing A14 tests byte-exact and passing.
- Source absence cannot block the above detached checks. A missing schema decision, impossible API, failed test or need for a protected edit does block this writer and must be returned with the smallest concrete reproduction, not worked around by weakening a gate.

### Verification and handoff

Record C0 baseline and exact changed path hashes. Run new targeted tests plus unchanged A14 admission tests; then check_gd, RNG, lab boundary, content, clean import/project, full GUT and public docs/status gates as applicable. Use isolated test saves; record command/version/exit/stdout/stderr and final exact HEAD/tree. A source or screen test deliberately not runnable in A0 is NOT_RUN, not synthetic PASS. Independent code QA remains required before integration.

Handoff token: `A17_A0_DETACHED_VALIDATOR_5d7819b1844b42677419d34dfb47d73eb0b3f21a_READY_FOR_INDEPENDENT_REVIEW` or `_BLOCKED`. Writers may commit locally only after coordinator preflight instruction; they may never push, create/update PRs, merge, rewrite history or expand their path lease. Coordinator consumes final exact artifacts before Git transport.

Full Town source closure remains NOT_CLOSED. Real catalog NOT_ADMITTED/NOT_BOUND. Current partial S1 generation failure remains preserved and is not reopened by this staging amendment. Component-based future source assembly needs a fresh independent work order. HUMAN_ACCEPTANCE=NOT_RUN.

## A187 integration of detached A0 on current main (2026-09-13)

The original A17 C0/A0 paragraphs above preserve their historical source baseline and staging record. PR50 now integrates the detached implementation onto actual main `5624d13b8081dbdcfe0d01bd456d84aeff9bca1e`; this does not install an approved catalog or dispatch the historical writer lease. The A14 code/tests are unchanged from that current main, including A186 strict nested types and overflow rejection. References above to byte-unmodified A14 mean no catalog-owned edits to that dependency, not removal of independently integrated A186 repairs. Historical schema identities and source pins stay literal. The positive compatibility test reads the candidate JSON bytes supplied to the detached bundle, not GDScript StringName fixture keys. Production approval remains empty and all A1 source, binding, visual and Human gates remain open.

## QINGHE-SCENE-FIRST-COMPOSITION-A18 — projection-only amendment

The coordinator adopts composition/palette only for consumer `A18_QINGHE_SCENE_FIRST_UI_IMPLEMENTER`
(`SkeletonQingheTownScreen` / `SkeletonQingheJournal`). Source baseline is A17
`268f0ff91fb28a8c1064aa370be40db2ed778325` / tree `b55d5b885207dfe7be005a797b0115a9676c5122`;
these two screens and the three leased tests are byte-equivalent to the A14 source used by the proposal.
No new gameplay authority or general UI/admission framework is introduced.

### Explicit supplemental receipt, not replacement or pixel admission

The original ADR-0016 receipt at
`D:\Documents\Dev\Jianghu-outputs\qinghe-visual-redesign-v1-20260901\PROTOTYPE_RECEIPT.json`
remains immutable ancestry (SHA256 `b0a56111f692878e94d9647c7354e65f8a9b509ccb29ba1400601874f0989f5e`).
For this Town composition only, the sole narrow exception to its unique-location clause is the supplemental
`D:\Documents\Dev\Jianghu-outputs\qinghe-a18-ui-adoption-20260903\A18_COMPOSITION_ADOPTION_RECEIPT.json`,
SHA256 `60d2a0b7d558c5a04fb3d711d6e2b1dcb7d9b5528ce8a4a3e88a9739af473727`.
It pins old receipt, V2 manifest/HTML, independent closure review and architect proposal by exact bytes/hash,
plus source baseline, consumer, adopted/rejected elements and decision question. The separate writer lease pins
the coordinator-only contract/copy commit's resulting HEAD/tree before implementation.

Adopt: scene dominance; separate location/vitals; bounded near actions; jade/ink exploration against parchment
Journal; muted-gold primary/focus and cinnabar danger; the existing seven categories. Reject all reference bitmap
or derivative pixels, system fonts, mock icons/frames, sample vitals/time, `住一晚`, floor-1 innkeeper rest,
invented shop/food/buffs, inferred collision/sprites/schedules, and any battle-screen redesign.
Receipt stop line: `Composition/palette reference only. No reference bitmap, derivative pixels, font, frame, icon, gameplay rule, collision, schedule, overnight service, runtime evidence or Human Acceptance is admitted.`

### Geometry and display invariants

Targets use unscaled 640×360 coordinates. The earlier A13 full-width strip/two-row geometry is superseded only
by these explicit projection targets; fact completeness, purity, safety and the 15% persistent cap are unchanged.

| Surface | Required rectangle (x,y,w,h) |
|---|---|
| Location | (8,8,200,44) |
| Vitals | (400,8,232,44) |
| Existing Menu + Journal dock | (544,320,88,32) |
| Short contextual hint | (8,332,352,20) |
| Ordinary near card | (8,164,256,160) |
| Long/armed temporary detail | (112,72,416,216) |
| Existing recovery exception | (8,140,624,184) |
| Seven-category Journal | (36,28,568,304), category rail 96px |

All painted/control persistent chrome including shadows must fit safe area (8,8,624,344), union≤34560px (15%).
The four persistent target rectangles total28864px (12.53%) before extra painted overflow; this is a budget,
not evidence of a measured pass. At most three persistent text rows; no receipts, hashes or wanted detail dump.
Ordinary card has one primary and at most two secondary full-width action rows; 8px insets, labels/summary
at least12px, action rows32px. Long cost/danger/reason text is fully exposed in the separate temporary detail
before intent, with bounded vertical scroll and a fixed visible action footer; never truncate meaningful facts.
Recovery keeps its two inline remedies and Journal overflow. Journal retains one vertical scroll surface per
Life/Ledger page, no horizontal overflow, full recent-three committed receipts and complete64-character hashes.

Use only already admitted Fusion Pixel font at12px integer multiples and existing frame/icon/focus textures
byte-for-byte. Palette changes are local screen properties, not a global theme/project/display/font/asset edit.
Reference colors: exploration #1d2b27; parchment #ddd1af; paper text #2b3a30; gold #d2b778; danger #502f28.
Normal/hover/pressed/disabled/focus/danger remain visually distinct. Test actual Control bounds after layout.

### Behavior and authority preservation

- Existing `_primary_local_action()` remains authoritative for the projected primary. Existing E/controller/mouse
  routes, signals and payloads stay one-shot; hidden/off-floor/unreachable/stale/pending/disabled controls emit nothing.
- Violent first press only arms the existing binding, next explicit confirmation emits the existing intent.
  Full danger text is visible; cancel/context change discards arm. No automatic confirmation, new hostility,
  battle assembly or primary promotion. Long/armed layers disable underlying controls, including background E,
  mouse and focus. Escape/Back closes only the top layer without Town movement/Menu/gameplay leakage.
- Rest remains only the declared floor-2 bed zone in `qinghe.sihai_inn`:5文, at most30气血, no day advance.
  Before intent show all three facts from central `SkeletonBattleLog.QINGHE_TOWN_TEXT.qinghe_inn_rest_quote`
  with live authoritative availability. Full HP, HP≤0, no money, terminal, wrong site/floor/radius, pending and
  malformed contexts still reject. Floor1 is talk/guidance, not rest or a new inn shop.
- Life consumes Main's existing equipment/inventory, tea, short-rest and market projection only. No new food,
  buff, SKU or service is created. Nonlocal actions retain a visible disabled reason. Market emits only side/item_id;
  Main remains the pricing/transaction/save owner. Refresh or opening a tab never reprices, applies or persists.
- Tabs remain exactly角色/衣装/行囊/生活/出行/账簿/设置, one selected state. Preserve active-tab opening focus,
  semantic enabled-action refresh/fallback, actual opener restoration and no hidden focus theft. Tab cannot
  escape the top modal; closing it restores the underlying layer, then the original opener.
- All projection-only changes leave StateHash, save bytes, named RNG cursors, day, local position, last accepted
  facing, roof/floor/NPC focus state and gameplay signal count unchanged. Movement/collision/roof logic is not leased.

### Lease, verification and stop line

Writer may modify only Town/Journal and `test_qinghe_town_ui_p0.gd`, `test_qinghe_town_screen.gd`,
`test_qinghe_town_living_actions.gd`. The coordinator's A18 frozen-v1 regression-repair amendment also leases
`test_skeleton_main.gd` narrowly: update the two declared-caravan-exit and one short-rest persistence tests to
exercise the already-adopted pre-intent complete-cost detail/explicit confirmation. Assert no state/save/signal
change before that confirmation and retain every existing transaction, HP/coin/day/RNG, return and cold-reload
assertion after it. This does not lease `main.gd`, the density suite, or weaken any gate. Ordinary doors/stairs and
the existing scavenge/cold-instance/rival E route must retain their existing activation behavior; a long location
name alone must not introduce a confirmation before a free door/stair transition. Disabled/nonlocal Journal
callbacks must emit no intent, even via direct button signal emission; keyboard focus in long lists must remain
inside the visible scroll region. The original five-file frozen-v1 and its failed/full/independent evidence are
preserved; the repair starts only after the reviewer releases its fixed-source read lease, under a new six-path
snapshot/addendum. Coordinator owns shared docs/central copy/Git. No Main/layout/core/save/RNG/
battle/global theme/project/asset/UID/catalog/registry edits. Missing dependencies require a concrete handoff, not expansion.

Test geometry for idle/ordinary/armed/long/recovery/all seven tabs; long names/cost/danger/disabled reasons;
wrong locality/floor, empty/malformed/pending DTOs, duplicate/echo input, violent first/cancel/stale/replay,
modal background click/E/Tab, hidden refresh,60+ market rows/12+ long receipts/full hash, no/disabled medicine,
recovery overflow, rejected wall/floor movement and save rollback. Rerun unchanged roof/movement and resident
violence suites, then frozen exact-byte targeted/full GUT/static/import gates and separate independent review.

After exact implementation-head lock, a separately leased native operator must capture unscaled/uncropped original
640×360 PNGs from real runtime without debug injection: roof-on exterior, entry cutaway, innfloor1 talk,
floor2 pre-rest quote, long/disabled/armed context, Journal pages/full Ledger, scene-return focus, accepted movement
intermediate frames and exit roof restoration. Natural unreachable cases remain NOT_RUN. All earlier ADR-0016
battle/sprite/obstacle/skill and continuous-loop evidence gates remain unchanged; logical JPEGs and browser mockups
are not substitute frames. Independent1× visual review and authorized Human Acceptance are still required.
HUMAN_ACCEPTANCE=NOT_RUN. No art/production admission or finished-visual claim is granted by A18 code/tests.

## A188 integration of A18 on current main (2026-09-13)

A18 source baselines above remain historical composition receipts. Integration starts from actual main `8e2f126be34850a5397c63498d45c01966612686`; all later A171–A187 safety and source/asset limits remain in force. Journal focus keys (`living:tea`, `living:rest`, `travel:exit`) are presentation identities; the consumed domain intent remains exactly `tea`, `rest`, `exit` or `market:side:item_id`. A layout refresh never grants another intent. Both the eligible site exit button and a synchronously consumed Journal exit intent use the same live-locality and offer recheck before emitting. Hidden, detached or queued Town/Journal/actions reject; metadata geometry or an existing modal is not authority.

Updated historical positive tests first expose the actual action and full short-rest quote through focus/scroll, then retain the original price/HP/save/intent assertions. The E exit regression now proves first-E zero mutation followed by explicit cost-footer confirmation; free door/stair behavior remains unchanged. Malformed rest availability keeps the nearby service visible but disabled and emits no intent, consistent with A18 unavailable-fact disclosure. Native exact-head capture and independent1x review remain required; engineering gates alone are not merge or visual/Human acceptance.

## WORLD-QINGHE-GROUND-V4

Qinghe presentation uses PixelLab ground crops over 5x5 atomic cells per revealed landmark. Each cell uses the world camera and grid coordinates, with softened perimeter alpha. Opaque landmark plates and procedural terrain silhouettes are retired; transparent buttons retain accessible route names and confirmation behavior. Unknown locations receive no specific terrain texture. Runtime coordinate swaps remain authoritative for placement. The atlas is reusable source artwork with a recorded PixelLab job and checksum.

## WORLD-UI-WUXIA-V5

The world screen uses a reusable asset-backed presentation theme. PixelLab panel, tab and quiet-bar textures may style fixed HUD, map chrome, tab selection, recovery/build overlays and the intent footer. Active page uses cinnabar; location and primary headings use warm ivory; secondary facts use muted jade/ivory. The map remains the largest surface. Styling and tab switches may not alter projection data, focus semantics, action availability, travel confirmation, StateHash, save data or RNG. Text remains the accessible action surface; decorative textures have `mouse_filter=IGNORE` or live inside existing controls.

## WORLD-MAP-LOD-V6

The 77x62 atomic grid is one continuous world at every zoom. `world`, `region`, and `detail` are presentation LODs selected only from camera zoom; they do not route to another map, replace `_model`, create ids, or change authoritative edges. The Qinghe focus control only centers this camera on the authored starting cluster. Reset and zoom-out restore the whole-world view.

Each atomic cell may read `SkeletonWorldTileGenerator.profile(cell)` to render its deterministic road, water, settlement, and landmark summary. A 9x7 presentation group may receive a stronger boundary so several cells read as a region. Every cell remains eligible for the same generated 76x26 dive, and several such regions constitute the world; Qinghe is the first curated region rather than a separate template boundary. These cues remain projection-only and may not grant travel, reveal a redacted landmark, consume RNG, or write state/save data.

## WORLD-MAP-WOOD-V7

Atomic cells use pointy-top geometry whose width equals the horizontal pitch and whose height times 0.75 equals the vertical pitch. The renderer owns only each cell's east and south edges, so a shared boundary is drawn once at every zoom. Selected cells may still receive a complete highlight outline. This geometry is presentation-only and does not redefine atomic-cell lookup or dive identity.

Qinghe town is the visual metropolitan anchor at `QINGHE_REGION_CENTER`; its ground field spans 7x7 atomic cells. The six existing Qinghe landmarks remain within a 16-cell presentation radius and use 5x5 fields as satellite settlements, villages, roads, and sites. Their authoritative ids, input coordinates, edge set, visibility, action availability, travel costs, and settlement logic are unchanged.

Dark world and HUD variants must retain source provenance and deterministic rebuild scripts. Navigation icons supplement the existing text labels; they may not replace accessible names, change tab order, or create another action surface. Palette, icon, and texture changes remain outside StateHash, save data, RNG, and gameplay projection.

## WORLD-MAP-MINIMAL-V8

The map surface is a 628x356 rectangular full-screen canvas with no globe mask, fixed top status header, map-title chrome, or footer. The four page selectors remain the same controls and focus order, but render as icon-only buttons in the upper-right. Camera controls and Back render as icon-only buttons in the lower-right. Every icon-only control must retain an explicit tooltip and accessibility name; dynamic Back copy lives in both properties.

Route, rival, and current-intent prose lives in the compact lower-left `LogDialog`. It may cover the presentation surface but must not become an authority for travel, battle, state, save, or RNG. Map view keeps exactly one authoritative route action surface. Non-map page content is selected by the existing tabs and may remain scrollable behind the icon menu.

The continuous PixelLab atlas is sampled linearly over the rectangular canvas. A 77-column by 62-row atomic-cell field supplies low-contrast interaction geometry and deterministic detail LOD; it must not replace the continuous mountains, rivers, coast, fields, and settlement texture with independent biome mosaics. The V8 atlas and five camera/navigation icons require PixelLab job, object, seed where applicable, and SHA-256 receipts.

## ATOMIC-ENCOUNTER-TEMPLATES-V1

`SkeletonEncounterTileCatalog` is the skeleton-owned presentation registry for authored local encounter maps. Its first four entries cover bamboo road, ruined temple, Blackwind foothill, and abandoned escort yard. Each entry selects a distinct PixelLab high top-down field map and admitted actor sprites, places named actors, and exposes spatial narrative, scavenge, or battle hotspots. Field maps use dense irregular vegetation, paths, buildings, debris and activity pockets as their visual grammar; side-view scenic backdrops are not the encounter-map standard. These `tile.*` keyed entries are presentation templates rather than new content identities or a replacement tile schema.

`Main.encounter_context` must derive the shown template from the live player tile. Entering a location, refreshing it, and accepting an action rebuild the live catalog entry; unknown, forged, stale, or cross-tile action ids reject before state, save, or RNG changes. Narrative hotspots produce transient copy only. Scavenge delegates to the existing tile loot/cooldown transaction. Battle hotspots may name only an `enc.*` trigger already authored on that tile and delegate to the existing trigger loader, encounter assembler, battle result, loot, and return flow. The encounter screen never mutates canonical state itself.

This layer adds no day arithmetic, resource formula, encounter probability, combat setup, canonical local position, save field, or named RNG stream. The current four maps are reusable layout/art examples for later population; adding a fifth requires a valid backdrop, actor placement, at least one noncombat exploration action, and tests binding any battle action back to the tile's authoritative `encounter_tables`. Existing PixelLab assets keep the provenance recorded in their source asset directories.

## WALKABLE-ENCOUNTER-SITES-V2

Each encounter template also declares `world_size`, `player_spawn`, and closed rectangular `blockers`. The screen renders that oversized local canvas through a clipped viewport, moves the admitted player sprite with WASD or directional input, prevents swept foot-point traversal through blockers or map bounds, and clamps a transient camera to the world edges. Hotspots remain visible landmarks, but narrative, scavenge, and battle controls are enabled only while the player is within the shared 58px interaction radius; `E` invokes the nearest available action.

Local position is presentation continuity rather than world state. Main may retain it while the current site refreshes a receipt or temporarily enters battle, but must clear it on site enter/exit and must never write it into `GameState`, saves, world deltas, or RNG. Before dispatch, Main requires the current screen to confirm the requested live action is spatially available in addition to rebuilding the tile template. A known action id sent from outside its interaction radius therefore fails through the same stale/forged gate without state, save, or RNG changes.

`shot_runner --encounter-walk dx,dy` is a rendering-only evidence control admitted solely for `encounter_tile`; it invokes the product screen's swept movement method after ready and does not inject position into context or state. A zero, malformed, non-finite, blocked, or wrong-screen request fails without producing a misleading frame.
## ENCOUNTER-NPC-PATROLS-V3

- Encounter actors are authored data. Every actor has one unique name, a `neutral|hostile` role, an in-bounds start position, an in-bounds patrol loop, a non-negative speed, and an awareness radius. The first patrol point equals the start position.
- Patrol advancement is deterministic transient presentation state. It consumes elapsed seconds only; it does not read `RngService`, write a save, consume loot, or resolve combat.
- Every battle hotspot names one hostile actor. The hotspot follows that actor's lower body, so the visible engagement affordance and Main's proximity revalidation use the same live position.
- Hostile awareness changes tint and concise footer feedback only. Awareness never emits `encounter_action_requested`; combat still requires the player to move within the smaller interaction radius and explicitly press the marker or `E`.
- Main remains authoritative for all encounter effects. The screen emits only a closed authored action id, and Main rebuilds and validates the current template before narrative, scavenge, or battle routing.

## OUTER-LEAF-ENCOUNTER-SITES-V4

- `tile.qinghe.mass_grave` and `tile.qinghe.stone_buddha_cliff` use the same encounter-site contract as the four inner Qinghe cells. They add no tile, route, encounter, loot, resource, save, or RNG identifiers.
- Their field maps are dedicated 256×144 PixelLab PixFlux assets with recorded job, seed, and SHA-256 provenance. Runtime scales them with the existing nearest-neighbour encounter layer; actor sprites and action markers remain separate presentation nodes.
- Mass Grave binds battle to the existing `enc.qinghe.grave_robbers` trigger and scavenging to its existing `grave_soil`/`old_coin` pools. Stone Buddha Cliff binds battle to `enc.qinghe.stone_arhat` and scavenging to its existing `incense`/`stone_chip` pools.
- Each site supplies authored blockers, two actors, deterministic patrols, narrative investigation, resource scavenging, and an explicitly activated hostile engagement. Main continues to rebuild the current template and route every effect through the existing authorities.

## OUTER-LEAF-HIGH-DETAIL-FIELDS-V5

- Mass Grave and Stone Buddha Cliff replace their 256×144 PixFlux fields with reviewed 688×384 PixelLab Pro masters. Their `world_size` is exactly 688×384, preventing non-native enlargement from turning authored texture into large mosaic blocks.
- The accepted masters carry distinct material texture for soil, stone, timber, roof tile and foliage; directional key light, readable ambient shadow, contact/occlusion shadow and atmospheric depth are baked presentation. Runtime adds no light-derived gameplay state.
- Actor, patrol, blocker and action coordinates are re-authored against the accepted compositions. The old outer-leaf PNGs and imports are removed from the current tree rather than retained as unreferenced disposable assets.
- Tests pin exact texture/world dimensions and continue to bind battle and scavenging to existing encounter/resource authorities. PixelLab model, job, seed and SHA-256 remain recorded beside the assets.

## CORE-ENCOUNTER-HIGH-DETAIL-FIELDS-V6

- Bamboo Road, Ruined Temple, Blackwind Camp and Abandoned Escort Yard now use the same reviewed 688×384 PixelLab Pro standard as the two outer-leaf sites. All six templates render one source pixel per logical world pixel.
- Each core field retains its site identity and receives a distinct light treatment: filtered wet bamboo light, cold temple dawn with braziers, teal camp dusk with firelight, and post-storm escort-yard daylight with warm interiors.
- Blockers, player spawn, actors, patrols and action hotspots are re-authored against each accepted composition. Existing tile, resource, encounter, loot, save and RNG authorities remain unchanged.
- The four retired 256×144 core PNGs and imports are removed from the current tree. Tests pin every template to the shared 688×384 native source/world contract.
