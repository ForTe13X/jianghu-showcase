# Bamboo ↔ Escort Journey painting V1: native review

**Integration update:** the scoped selection is now in the normal Journey scene. See [normal integration and production capture](NORMAL_INTEGRATION_2026-10-03.md). The trial evidence and limits below describe the opt-in review that preceded it.

**Verdict (2026-10-03): admit the painting for the disclosed Bamboo Road ↔ Abandoned Escort Journey pair.** The exact 608×208 panel is a clear macro improvement over the current procedural fallback at the game's 1280×720 view. Its earth road remains open at both horizontal edges and under the separate 32×32 caravan throughout the route; the left bamboo mass grades into the right farmland, wall and partial roof without crowding the road. The reverse view mirrors correctly. The opt-in scene and source remain in this trial folder pending normal integration; no normal Journey file was changed by this trial.

## Evidence and limits

Godot 4.6.2 Movie Maker rendered all six aligned static UI scenes at **1280×720, 60 FPS**, 8 frames each, exit 0 and empty stderr. The screenshots are frames extracted from those Godot recordings:

| Gate | Native image | Observation |
| --- | --- | --- |
| Current normal fallback | [baseline_mid_v1.png](baseline_mid_v1.png) | Olive field and thin path; no authored Bamboo/Escort landmarks. |
| Painted caravan at road start | [candidate_start_v1.png](candidate_start_v1.png) | Bamboo-side entry and 32×32 caravan keep road clearance. |
| Painted caravan at center | [candidate_mid_v1.png](candidate_mid_v1.png) | Bamboo/field transition stays legible behind the separate caravan. |
| Painted caravan at road end | [candidate_end_v1.png](candidate_end_v1.png) | Cart and roof stay on the shoulder, behind the caravan's lane. |
| Mirrored return | [candidate_reverse_v1.png](candidate_reverse_v1.png) | Escort→Bamboo orientation and road exit remain coherent. |
| Hidden destination | [redacted_v1.png](redacted_v1.png) | **Synthetic static context** with `target_redacted=true` shows procedural terrain, not the candidate. This is a selector check, not a claim that a live run reached that hidden context. |

The [6.95-second Main-host H.264 recording](main_roundtrip_v1.mp4) has **417 frames at 1280×720/60 FPS**, Godot exit 0 and empty stderr ([stdout log](main_roundtrip_v1.stdout.log), [stderr log](main_roundtrip_v1.stderr.log)). It uses ordinary menu, Town gate, World map, Journey movement and Continue input on a valid Main state. Representative frames: [forward around x11](main_roundtrip_sec_02.png), [forward around x29](main_roundtrip_sec_03.png), [reverse around x12](main_roundtrip_sec_05.png), [reverse around x30](main_roundtrip_sec_06.png). Those frames were inspected: the separate caravan remains on the road in both directions, with no frame-visible obstruction from bamboo, wall, cart or roof.

The live path is New Game → Town west gate → Bamboo → disclosed Bamboo→Escort Journey → saved Escort arrival → disclosed Escort→Bamboo Journey → saved Bamboo arrival. The first live Escort target was **already disclosed** (`target_redacted=false`), so the redacted check above remains synthetic. The forward quote was satiety 60→20, and the Escort return offer at 20 satiety was marked `terminal_on_arrival=true`; therefore the evidence driver **explicitly staged satiety 100 in its isolated save and persisted it** before the reverse quote. The reverse quote was 100→60. This proves a valid Main-host reverse Journey under that disclosed supply fixture; it does not prove a no-restock natural round trip. Both Journey observations moved the caravan `(4,6) → (19,6) → (36,6)` using right input, with canonical state hash, saved state, and world RNG cursors unchanged during each observation. Both Travel Continue actions committed valid saved arrivals. No travel, state, save or RNG authority lives in the painting overlay.

## Art comparison

The authored panel is [journey_bamboo_escort_608x208_v1.png](journey_bamboo_escort_608x208_v1.png), built by deterministic near-uniform nearest-neighbor resize from the [ImageGen source](imagegen_source_2143x734.png). [PROVENANCE.md](PROVENANCE.md) records the prompt, three accepted references, and SHA-256 hashes. The candidate is opaque, exact 608×208, and has no baked caravan, UI or text. The accepted Qinghe→Bamboo and Bamboo→Temple Journey panels each use 39 and 43 distinct RGB colors; this candidate has 67,102. Its foliage, grass and stone are visibly finer and more color-rich at 2× than those existing panels. This is a real style difference, though it did not obscure the route, UI or caravan in native review. A future Aseprite palette/cluster cleanup may improve consistency, but that is an art refinement, not a blocking visual or route defect for this pair.

## Integration contract

Select this art only for disclosed `tile.qinghe.bamboo_road` ↔ `tile.qinghe.abandoned_escort` contexts. Keep all other Journey pairs, and any `target_redacted=true` context, on the existing selector/fallback. Mirror on return. Draw the existing 32×32 caravan separately; constrain its *presentation* row to 5–7 and follow the painted road's 0–16px vertical bend across x, as demonstrated by [journey_paint_overlay_v1.gd](journey_paint_overlay_v1.gd). Keep Main's TravelOffer → TravelResolver → Reducer, save and RNG behavior unchanged. After normal integration, run the focused Journey selector/authority tests and capture one normal (non-opt-in) Main-host route in both directions. The trial screenshots and MP4 prove the opt-in candidate, not that final integration.
