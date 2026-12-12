# Cliff west canyon wall and curved shelf V19

Status: opt-in macro candidate, 2026-10-01. The normal Cliff scene, catalog, action anchors and canonical state/RNG authority are unchanged.

## Source and composition

The V18 land-use blueprint identified a missing **wall behind the west shelf**, not a local rock-lip prop. `make_cliff_west_wall_source_v19.py` built one 512×384 contextual source for world x320–832,y576–960. It preserves approved V4 west-wall pixels, the original Cliff master, and the matching V15 southwest pixels. Its custom L-shaped mask covers the missing west corner and lower wall. PixelLab inpaint job `32c74b68-bed6-4b17-8d43-48e70236114a`, gallery asset `50059923-ab64-5218-9dd6-bcc9c0a802ba`, generated `cliff_west_wall_outpaint_v19.png` (SHA-256 `808DDD9A42F4AEBB701EF6B5ACC83949A61C3B1F1DEB75559DB765A7AB1EE4AC`). `verify_extract_cliff_west_wall_v19.py` counted 95,193 changed pixels in the 95,232-pixel mask and **zero outside**. It exports only masked pixels, with alpha fading at outer world bounds, to `cliff_west_wall_cutout_v19.png` (SHA-256 `A4BD5F05FAE7A4BC27DABD94A10A2D8D4D277E0BAB45346462181C7E58B2E117`). The blueprint/source are generation references, never runtime textures.

`cliff_west_wall_pixellab_v19.tscn` instances the cutout behind the walkable shelf at native world scale. `cliff_region_west_wall_v19.tscn` inherits the opt-in V16 curved shelf topology, matching textured paving footprint and coarse void blockers, then adds this wall. The V16 curve alone was rejected; V19 evaluates the **wall plus curved shelf together**. No new actor, prop or action anchor was added. Godot MCP Pro opened the V19 PackedScene and compiled the lower capture script; normal Godot rendered the native and full views.

## Visual decision

The aligned `cliff_west_wall_v19_before_after.png` and `cliff_west_wall_v19_native.png` were inspected. The former flat dark band is now a continuous slate canyon wall, with a less rectangular shelf back edge. `cliff_west_wall_v19_full.png` shows a larger west canyon mass. Moving frames from the guard clip were also inspected. The long repeated flagstone shelf, hard front/lower boundary, sparse surrounding vegetation, upper route silhouette and broad void remain visible. V19 is a stronger macro candidate but fails whole-region production-art admission.

## Same-scene gameplay evidence

All seven distinct Cliff catalog action IDs were captured by ordinary movement and E on **this one V19 PackedScene**. Each file is normal-render H.264, 1280×720 at 60 FPS. `cliff_v19_action_contact.png` collects inspected receipt/Battle frames. The source `.avi`, `.log`, receipt PNG and MP4 for each capture are in this folder.

| Action | MP4 | Frames | SHA-256 | Focused check |
| --- | --- | ---: | --- | --- |
| `talk` | `cliff_talk_v19.mp4` | 129 | `858C342F52DED30EFAD57D9DA54A85AD067F64E70302C005B0B88DD08E2EC60C` | Exact monk narrative; unchanged state/RNG; V11/V14/V19 art after refresh. |
| `explore` | `cliff_explore_v19.mp4` | 169 | `F4097BC176F06063CE8839B06090D5094B851F50165DEE7B63A694FC34B1F7CF` | Exact niche narrative; unchanged state/RNG; art after refresh. |
| `forage` | `cliff_forage_v19.mp4` | 264 | `F2E55B8CB1610BEB07A2AD43914F95A11DF1D2898E6EC67C90DD16AF911C933D` | Upper incense resource receipt, valid state/cooldown and matching save; art after refresh. |
| `trail_clue` | `cliff_clue_v19.mp4` | 466 | `35B564F9526CFC76752DC713D986574844A4BE8A08AC8DF647D78A142D0B248F` | Exact outer inscription; unchanged state/RNG; art after refresh. |
| `engage` | `cliff_arhat_battle_v19.mp4` | 217 | `A367C7238FA3A4104BF27F577D50BC78C8E2D329C9C48DF99CE4EADC8B292296` | Upper arhat E enters valid declared same-tile Battle. |
| `wild_forage` | `cliff_crevice_forage_v19.mp4` | 1,177 | `D2302B5E379A636FD7D6C3170CFCCBCD0577FA510BC9363932F12CF225843455` | Crevice resource receipt, valid state/cooldown and matching save; V8/V19 art after refresh. |
| `wild_engage` | `cliff_guard_battle_v19.mp4` | 858 | `FDCAC819AE7C34BBDE7A481A5982A66D8B2F571F3FD00A252CF3CFCCDC6623E1` | West guard E enters valid declared same-tile Battle after bridge crossing. |

The guard run also stopped at the bridge upper/lower void probes after 24.31/22.35px and at **one** west-rim probe after 60.32px before returning to the guard. This proves those sampled crossings, not the complete perimeter. Its approach kept state/world RNG unchanged. Both Battle captures retain the known overlapping header; the guard process logged an ObjectDB leak warning on exit. These clips prove E binding/entry, not clean Battle presentation or teardown.

## Remaining gate

V19 is not mounted by the normal Cliff map. Before doing so, resolve the repeated shelf material and front edge, upper route cap/face, sparse terrain around the composition and rooted vegetation where the shelf permits it. Audit the full rim, roof/bridge/prop collision and occlusion at multiple player routes, then run cold Continue and the broader regression on the admitted normal scene. The candidate's seven E recordings are substantial same-scene coverage but do not prove those broader gates.

**Later shared Battle presentation follow-up:** `docs/design/BATTLE_HEADER_BACKDROP_V2_REVIEW.md` records a dark first-row backing and a fresh 858-frame V19 guard-to-Battle clip. It improves title contrast in the captured window while leaving the Battle exit leak warning and broader UI gates open. The seven MP4 hashes above describe the earlier V19 action suite and are unchanged.
