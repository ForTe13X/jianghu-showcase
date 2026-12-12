# ADR-0041: Source-backed Qinghe hex region and compound local maps

Status: accepted and implemented (2026-10-14); regression and both native routes passed on2042; final one-line navigation guard verified separately on3bea. Exact evidence scope is recorded in current STATUS.

## Context

The owner wants a larger enterable hex region. Bamboo roads, Buddha cliffs, temples, foothills, escort bureaus and cemeteries are explorable locations inside substantial local maps. A hex does not represent one mandatory landmark class. The seven-cell presentation in ADR-0040 provides the existing compatibility baseline; it does not establish six-neighbor world travel or compound local maps. The [whole-region concept and square-on local-map study](E:/Jianghu/design_review/hex_region_expansion_20261014/README.md) guide composition only.

## World source and compatibility

`WorldQingheHexRegion` authors `region.qinghe.hex19_v1`: a radius-two axial region containing 19 canonical cells and 42 undirected contacts. `WorldGrid` accepts explicit `hex_axial_6_v1` topology; absent topology retains the historical square-four neighbor order. Existing tile IDs remain, while the new profile projects their source coordinates into axial space and adds twelve geographic containers. Main supplies source graph edges to WorldScreen and WorldMapPanel; the panel cannot create edges from pixel contact or distance.

Production new games use `SkeletonGameState.new_hex_game`. The historical `new_game` and `state_defaults` initializer remain frozen for old consumers and early save migrations. Save envelope v12 adds an identity v11 migration: it preserves the exact old state, world hash, RNG cursors, pending checkpoint and receipt bytes. In particular, an active4 world cannot acquire a topology key while its frozen revision hash is live.

`plan_qinghe_hex_expansion` can compute a detached candidate for a recognized seven-cell world only when no battle is pending. Existing tile gameplay fields, player, inventory, resource/cooldown ledgers, receipts and named RNG cursors survive; only existing coordinates change, twelve source tiles are inserted, and the topology/region identity becomes explicit. The existing reducer dictionary-transition API authorizes exact old records or absent new slots. Main compare-and-saves this candidate after a safe load or drained settlement, before publishing the expanded state. A failed save retains the prior live state and durable winner. Pending Continue keeps its old geography; a later successful settlement permits the separate expansion transaction.

Fresh hex Blackwind has an authored 6500 bandit activity instead of the historical dead-end certainty; upgrades preserve the saved value. New-only cells supply exploration/resources/narrative while realtime combat sources are authored. They do not clone a legacy battle to fill a hex. An actual Mass Grave arrival trigger in the hex profile uses the existing source-backed ordinary realtime allocation and session; historical square arrivals retain their existing consumer.

Eastern Fields and South Fields have authored finite pantries: their existing saved grain stock gates a guaranteed-only table containing two existing shaobing. Normal scavenge drains the source pools and shares the parent cooldown across local spots; it gains no invented day or satiety cost. Exhausted grain cannot select or accept the food recipe, and no food is granted at initialization. The existing loot stream is serialized without random draws for this guaranteed-only recipe. The content checker permits only the declared exact item/table pair with bounded positive stock, zero renewal and both real source referrers; other guaranteed restorative recipes remain prohibited.

## Local composition and interaction

Field hexes project 3072×2048 compound local maps, with several named places, connected alternative paths, authored solid footprints, native district art and a small enterable room. Local definitions may include route paths, region blockers, additional districts, reusable props, location bounds and interiors. Location IDs are scoped by their parent hex. Local visibility and labels do not commit persistent discovery facts.

`SkeletonEncounterTileCatalog.template_for` and `action_for` accept the live parent tile definition. A map can reuse scenery without acquiring another tile's resource pool or encounter. Main reconstructs the same live template, checks the active local area and proximity, and independently validates the encounter against the parent source. All gathering spots share the existing parent tile cooldown/resource authority.

The encounter screen owns transient exterior/interior identity, player position, collision, patrols, camera and local overview. A/E interacts, B leaves through a nearby room door or returns from the exterior, and View/Tab toggles a local overview. Overview blocks local walking and interactions. An interior narrative remount preserves the validated area and player position. Door transitions and camera changes spend no world time, save bytes or RNG.

The normal camera reserves the header/footer area for the complete sprite and interaction markers. Restored header focus gives A/Enter the visible button's meaning; cardinal movement releases that focus and walks without simultaneously navigating the HUD. Room floors use native atlas cells, and solid exterior banks receive continuous native scenery. These are presentation changes, not new height or movement rules.

Runtime scenery reuses the provenance-tracked PixelLab encounter and Town v3 assets at native scale. Generated concept pixels are not runtime assets. Feet-based ordering and local scenery fading keep bodies readable; authored solid footprints receive visible architecture or prop bases. Local landscape height remains presentation unless explicitly supplied by a gameplay source; battle retains its separate realtime terrain contract.

## Evidence

Required checks cover actual six-neighbor travel/discovery; 19 source-backed entries; exact old-writer v11 cold migration and pending recovery; failed expansion CAS; collision-backed walking between locations; door return positions; real input and narrative remount; source-action refusal; and unchanged world/RNG/save state during local navigation. Native 640×360 and 1280×720 capture must include continuous paid travel through new cells and multi-location exploration. Tests, synthetic device events, human input and visual inspection are recorded separately in current STATUS and the E: evidence packet.
