# Bamboo V88 action gate

**Verdict:** bounded **pass** for all nine catalog interactions on the same opt-in V88 Bamboo candidate. Each action was reached by ordinary movement and E through `SkeletonMain`, in an isolated fresh save, with V87 field contact and V88 district edge installed. The normal Bamboo scene, Main, canonical state and RNG implementations were not edited. This closes the earlier gap where V88 had only movement/collision evidence and `field_forage` had evidence on the separate V87 candidate. It does **not** promote V88 to the normal scene or approve the wider art pass.

## Authoritative inventory and V88 evidence

The action definitions are in `labs/skeleton_lab/encounter_tile_catalog.gd`; the nine live anchors are in `labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn`. District catalog coordinates use the district origin `(680,384)`; the table gives world anchor coordinates in the scene. The harness checks each live anchor's ID, label, kind and actor binding against the catalog on every initial mount and remount.

| ID | Kind | World anchor | Earlier separate-version action evidence | Assembled V88 action evidence |
| --- | --- | ---: | --- | --- |
| `talk` | Narrative | `(922,590)` | V73 herbalist | [MP4](talk_v88.mp4), [approach](approach_talk_v88.png), [receipt](result_talk_v88.png), [log](talk_v88.log) |
| `explore` | Narrative | `(1134,534)` | V75 pavilion | [MP4](explore_v88.mp4), [approach](approach_explore_v88.png), [receipt](result_explore_v88.png), [log](explore_v88.log) |
| `forage` | Scavenge | `(874,632)` | V78 south ecology | [MP4](forage_v88.mp4), [approach](approach_forage_v88.png), [receipt](result_forage_v88.png), [log](forage_v88.log) |
| `engage` | Battle | `(1126,574)`, moving scout | No Bamboo E capture found | [MP4](engage_v88.mp4), [approach](approach_engage_v88.png), [Battle](result_engage_v88.png), [log](engage_v88.log) |
| `trail_clue` | Narrative | `(988,182)` | V85 north road | [MP4](trail_clue_v88.mp4), [approach](approach_trail_clue_v88.png), [receipt](result_trail_clue_v88.png), [log](trail_clue_v88.log) |
| `wild_forage` | Scavenge | `(510,944)` | No Bamboo E capture found | [MP4](wild_forage_v88.mp4), [approach](approach_wild_forage_v88.png), [receipt](result_wild_forage_v88.png), [log](wild_forage_v88.log) |
| `field_forage` | Scavenge | `(1774,518)` | V87 field contact | [MP4](field_forage_v88.mp4), [approach](approach_field_forage_v88.png), [receipt](result_field_forage_v88.png), [log](field_forage_v88.log) |
| `wild_engage` | Battle | `(1620,858)`, moving bandit | No Bamboo E capture found | [MP4](wild_engage_v88.mp4), [approach](approach_wild_engage_v88.png), [Battle](result_wild_engage_v88.png), [log](wild_engage_v88.log) |
| `hidden_cache` | Scavenge | `(1790,1000)` | V82 cache spur | [MP4](hidden_cache_v88.mp4), [approach](approach_hidden_cache_v88.png), [receipt](result_hidden_cache_v88.png), [log](hidden_cache_v88.log) |

The older captures above demonstrate the action on older candidate versions; they were not counted as a V88 pass. [V87 review](../bamboo_v87_field_contact/REVIEW.md) covers the east field and its `field_forage` action. [V88 district review](../bamboo_v88_district_edge/REVIEW.md) covers collision and traversal, with no new E action. The table's right column is the final-scene action evidence.

## Checks and capture

- All nine action scenes extend [one driver](capture_action_v88.gd), which extends the complete V88 installer. Each scene starts a fresh `SkeletonMain` save, stages the Bamboo tile, goes through World→Encounter, checks nine catalog/scene anchors, follows existing route curves and waypoints with movement input, tracks moving actors where needed, and presses physical E. Pre-action movement keeps canonical state and world RNG unchanged.
- Narrative actions show the exact catalog detail, preserve state/RNG, match the saved state, and remount the full V88 candidate after E.
- Scavenge actions require the shared Bamboo source and available cooldown before E; afterward they show a resource receipt, commit valid changed state, advance the tile cooldown, match the saved state and remount V88. The four sources share the tile's canonical resource authority; the harness does not create independent pools.
- Battle actions enter the catalog encounter `enc.qinghe.bamboo_ambush`, retain the Encounter return target, carry a nonempty resolved report, increment `battles_fought` and `next_seed` by one, save the valid result, and return by ordinary focused Enter on the Battle Back control. The remounted Encounter again has all nine anchors and the saved state.
- Godot 4.6.2 Compatibility Movie Maker recorded nine AVIs at fixed 60 FPS. They were converted to H.264 MP4, probed at 1280×720, fully decoded without error, and paired with native Godot approach/result screenshots. The nine final runs exited 0 and their logs contain no `ERROR:` or `SCRIPT ERROR`. Total recording: **3,897 frames / 64.95 seconds**. Frame counts, durations and SHA-256 hashes are in [the manifest](evidence_manifest_v88.json). Native result frames were visually inspected, along with decoded mid-route frames for the north clue, roaming bandit and hidden cache.

The first `talk` attempt used a diagonal waypoint `(1056,608)` and stalled at foot `(999.996,608.609)` before interaction. The final route uses the clear northward waypoint `(978,608)`, then follows the moving herbalist anchor. Its final E was pressed at foot `(954.022,594.255)` with the live anchor at `(931.247,593.809)`; the final movie/log replace that diagnostic attempt.

## Reproduce

Run each `capture_<id>_v88.tscn` with Godot Movie Maker. For example, from the standalone project root:

```powershell
$godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe'
& $godot --path . --rendering-method gl_compatibility --write-movie 'docs/design/art_trials/bamboo_v88_action_gate/explore_v88.avi' --fixed-fps 60 --scene res://docs/design/art_trials/bamboo_v88_action_gate/capture_explore_v88.tscn *> 'docs/design/art_trials/bamboo_v88_action_gate/explore_v88.log'
```

Use the same path pattern for the other eight IDs. Check exit code and `V88 ACTION PASS <id>` before treating a recording as passing. MP4 conversion uses `ffmpeg -i <id>_v88.avi -c:v libx264 -crf 18 -pix_fmt yuv420p -movflags +faststart -an <id>_v88.mp4`.

## Limits

These are nine independent actions on the **same V88 scene candidate**, each in a fresh Main session/save. They do not demonstrate all nine chained in one session; the canonical scavenge cooldown would prevent four first-day scavenges in one uninterrupted run. The harness stages the Bamboo tile in Main before World→Encounter; it does not test natural Town travel or cold Continue. The Battle screenshot captures entry and the saved result while the battle replay is at its first round, not a separately watched full replay. Existing V88 sampled collision evidence remains a sampled gate, not whole-map proof. Macro art/material approval and normal-scene promotion remain open.
