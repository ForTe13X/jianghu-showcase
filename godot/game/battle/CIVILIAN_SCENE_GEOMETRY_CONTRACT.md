# Civilian scene geometry — detached extraction

`JianghuCivilianSceneGeometry.extract(source_geometry, site_id, floor_id,
player_source_cell, resident_source_cell)` returns `{ok, geometry, diagnostic}`.
Failure returns `ok=false`, an empty `geometry` and a nonempty diagnostic.

The parent supplies the complete public `QingheTownLayout.life_geometry()` DTO;
the helper never imports a screen. It checks plain data and delegates whole-source
validation to `QingheTownLifeCatalog.compile_geometry`, using only its public
`is_valid` and `address_valid` methods. A partial single-plane source is invalid.
The plain-data check rejects nesting deeper than16, including cyclic containers.
Site/floor IDs must be nonempty strings and each start an exact two-integer Array.
The starts must be distinct, walkable and cardinally connected inside that plane.
There is no relocation, cropping, cross-floor routing or fixture fallback.

Success is a plain serializable schema1 DTO with:

- `source_geometry_id` and the canonical hash of the complete supplied source;
- `site_id`, `floor_id`, original `source_bounds` and their two-cell `origin`;
- full-plane `width`, `height`, row-major `terrain` (`.` floor, `#` blocked),
  every relative `blocked_cells` entry, and independent all-zero `height_rows`;
- `starts.player/resident`, each with original `source_cell` and translated `cell`;
- `source_links`: every original directed link incident on this plane, in source
  order, preserving its ID/kind and both complete site/floor/source-cell addresses.

Coordinates translate by subtracting the original bounds origin. Every source
solid remains blocked, including table, partition and wall cells. H0 is an explicit
extraction policy, **not** a claim that the Town source authors combat heights.
Door/stair links are metadata only: they authorize no escape or RT stair, and no
crop border becomes an exit. No cover, traversal cost, blocker height or lightness
ability is inferred. The helper's explicit ceiling is4096 cells; positive integer
dimensions are individually bounded before area multiplication. Larger whole
planes fail before terrain construction or flooding. Admission must separately
check its actual ruleset's board limit, which may be smaller.

Returned arrays/dictionaries are detached from inputs and independent nested
records; caller mutation cannot corrupt another extraction or the source cache.
Same complete source/plane/starts produces equal output and source hash.

This helper computes geometry only. Participant identity, source authenticity,
stats/builds, admission, hostility, crime/witnesses, outcomes, rewards, attempts,
replay, save/return compatibility and exactly-once settlement remain with their
owning modules. It performs no RNG, file/save, SceneTree or canonical-state write.
It does not establish realtime world integration or visual/native acceptance.
Cell-only geometry proves no within-cell pixels, facing, camera, participant
identity or return placement. This DTO is not an `RtScenarioDef` and its H0 matrix
is not a complete RT elevation payload. A later caller constructs only admitted
scenario fields and selects a flat policy or authors actual blocker heights.
