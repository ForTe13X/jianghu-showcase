# C01 Qinghe Causeway visual review

**State:** the approved v2 pixel-art backdrop is integrated into the exact C01 Qinghe scenario as presentation art. The mood concept, layout diagram, and v1 tile study remain review references; none of them is a loadable map or gameplay evidence.

## Review images

- [Mood concept](qinghe_causeway_mood_concept_v1.png) — newly generated concept image for stone, water, shrine, bamboo, and lighting direction. The image is atmospheric; it does not define the exact C01 grid.
- [Exact layout blueprint](qinghe_causeway_layout_blueprint_v1.svg) — 8×7 orthographic blockout traced from `rt.scenario.rt10_2v3`.
- [Rendered layout preview](qinghe_causeway_layout_blueprint_v1.png) — PNG preview of the vector blueprint.
- [Aseprite tile proposal](qinghe_causeway_aseprite_tile_proposal_v1.png) — editable 16px-cell environment art proposal. It is still review-only and is not imported by Godot.
- [Aseprite arena proposal v2](qinghe_causeway_arena_proposal_v2.png) — updated orthographic 16px-cell pass with low-contrast stone seams, exact pillar blockers, water margins, bamboo, shrine lantern, and exit gate. See the [v2 review note](C01_ASEPRITE_TILE_PROPOSAL_V2.md).

The blueprint preserves the current gameplay geometry: pillars at `(2,1)`, `(3,3)`, and `(4,5)`; exit at `(7,0)`; hero at `(1,3)`; companion at `(1,5)`; blade at `(5,3)`; archer at `(6,1)`; and netter at `(6,5)`. Dashed lines show route ideas only. The existing scenario treats all non-blocked cells as walkable, so water, bamboo, graves, and the shrine stay decorative and clear of those cells until their gameplay collision is specified.

## Reference review

These are user-provided local videos. Frames were sampled directly from the files; the temporary contact sheet and extracted stills are outside the repository.

| Reference | Sampled at | Directional observation |
|---|---:|---|
| `D:\Documents\Dev\Videodown\【对战日常-录像】洛克人EXE6-年初中级对练-Pt.661.mp4.mp4` | 00:58 | Compact chip selection and a distinct combat grid make preparation and battle state easy to separate. A later sample at 03:00 did not decode in FFmpeg. |
| `E:\OpenVideoDownloader\Medieval Cemetery Sandbox - Graveyard Keeper 2-(1440p60).mp4` | 10:00, 95:00 | A lived-in rural scene can carry small readable points of interest while keeping the main path open. |
| `E:\OpenVideoDownloader\Stoneshard - (Open World Medieval Mercenary RPG) [2025 Update]-(1440p60).mp4` | 10:00, 98:20 | Clear separation between dark, information-dense panels and lighter outdoor terrain; an open clearing supports route reading. |
| `E:\OpenVideoDownloader\The Leijia Village Mystery & Lou Fuzhao Boss Fight ｜ Wandering Sword Playthrough 09-(1080p60).mp4` | 07:10, 43:20 | Chinese village architecture and a tactical grid can coexist with readable character and threat signals. |
| `E:\OpenVideoDownloader\ZERO Sievert ｜ Full Game No Commentary-(1080p60).mp4` | 30:00, 300:00 | Overhead terrain, map edges, and object silhouettes remain legible under combat and inventory UI. |
| `E:\OpenVideoDownloader\Living World Sandbox RPG - Tales of Kathay-(1440p60).mp4` | 07:30, 45:00 | Uneven tree lines and open clearings give route choices within a continuous top-down landscape. |
| `E:\OpenVideoDownloader\One Page Design Philosophy - One Of The Most Important Videos For Game Developers-(1080p30).mp4` | 05:10, 26:00, 46:40 | Sampled slides show a one-page design framework and the “Eight Kinds of Fun” diagram. The C01 translation emphasizes challenge, fellowship, expression, and discovery through space, companion behavior, card order, and optional environmental details. This is a still-frame review, not a transcript of the full talk. |

The reference details inform an original Qinghe roadside scene. No source frames, game sprites, logos, or UI were copied into the concept.

## Art provenance and next gate

The mood concept was generated for this review on 2026-10-06 and copied byte-for-byte from the Codex generated-image output. Its source is not a runtime asset. The SVG is authored from the current scenario geometry. No Godot scene, tile, collision rule, or player-facing route changed in this visual pass.

The Aseprite proposal is a new, editable pixel-art study authored for this review. The 160×144 canvas places an 8×7 grid of 16×16 encounter cells at offset `(16,16)`, leaving a 16px decorative border. The in-grid stone pillars occupy `(2,1)`, `(3,3)`, and `(4,5)`; the exit arch occupies `(7,0)`. Water and bamboo stay outside the encounter grid. The file has four layers: `Terrain`, `Stonework`, `Waterside & foliage`, and `Ruins & exit`. The PNG is a nearest-neighbor 4× review export. The source is the Aseprite drawing session (Aseprite MCP Pro 1.2.2 with Aseprite 1.3.18.6); no video frames, game sprites, logos, or third-party assets were copied.

The v2 art was approved for a presentation-only C01 integration. Its original 160×144 PNG is at `godot/labs/combat_rt_lab/assets/c01_qinghe/causeway_arena_v2.png`; nearest-neighbor project filtering enlarges the 16px art cells to the existing 80px board cells. The board view enables it only for `rt.scenario.rt10_2v3`, and the canvas also requires the exact existing 8×7 terrain rows. The art adds no blockers or walkability: the rules and collision facts still come from the scenario. See the [Archived Godot viewport capture](../../ARCHIVED_GENERATED_MEDIA.md#media-55174354f61a15af), [capture route](../../../godot/reports/next_stage/c01_qinghe_capture_runner.gd), and [capture manifest](../../../godot/reports/next_stage/c01_qinghe_arena_v2_capture.json).

The capture uses the live Godot viewport after a GDScript evidence runner selected the first three draft offers through their wired UI signals, confirmed the draft, waited 90 frames, and saved the viewport image. This is synthetic scene setup and presentation evidence; it is not ordinary-input proof, a human playtest, or a completed encounter. Godot MCP's screenshot request timed out, so the runner used `Viewport.get_texture()` from inside the game. A later read-only Blender Lab MCP 1.0.3 connection smoke passed on `127.0.0.1:9876`; it was not used to create this 2D tile study. The bridge runs in an isolated Blender 5.2.2 background session and is not an installation in the interactive Blender user's profile.

The v2 art now passes the bounded C01 visual integration check with unchanged blockers `(2,1)`, `(3,3)`, `(4,5)` and exit `(7,0)`. Character sprite scale, ordinary-window input, full encounter readability, and a completed battle still need gameplay review. A Blender blockout is reserved for a concrete prop-scale or lighting question.
