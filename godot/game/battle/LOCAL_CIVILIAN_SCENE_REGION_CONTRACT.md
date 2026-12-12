# Local civilian scene region

`JianghuLocalCivilianSceneRegion.extract(complete_town_geometry, site_id, floor_id,
player_source_cell, resident_source_cell)` returns `{ok, geometry, diagnostic}`.
Failure returns `ok=false`, empty geometry and a nonempty diagnostic. This pure
helper does not change the existing whole-plane extractor or its no-crop promise.

Policy `town_local_region_32x24_margin4_v1` validates the complete public Town
geometry with `QingheTownLifeCatalog.compile_geometry` before selecting a plane.
Plain data only, depth at most16; cyclic containers, malformed records, partial
sources, wrong planes, overlapping/noninteger/blocked/out-of-plane starts fail.
The two actual starts must have a cardinal route **inside the selected region**;
the helper neither relocates them nor finds a route through another plane.

## Deterministic selection

- A plane no wider than32, no taller than24 and at most768 cells is kept whole.
- Otherwise select `min(32, source_width)` by `min(24, source_height)`, centered
  on the actual participants' inclusive bounding box. Half-cell ties choose the
  smaller coordinate; clamp the rectangle to the complete plane's source bounds.
- Require four source-available cells of margin around the participant bounding
  box: intersect that expanded box with source bounds before checking the fit.
  Source-edge starts need no cells beyond the source boundary. Failure to fit
  refuses admission; no larger window, relocation or alternative search occurs.

Schema1 geometry contains `selection_policy`, `selection_kind` (`whole_plane` or
`participant_window`), full `source_geometry_id/hash`, selected `site_id/floor_id`,
complete `source_bounds`, `selected_bounds`, `origin`, `width/height`, row-major
terrain (`.`/`#` only), every selected source blocker as a relative `blocked_cells`
entry, explicit `height_policy:"flat_h0"`, independent zero `height_rows`, exact
original/translated `starts.player/resident`, `source_links`, and
`boundary_neighbors`. Terrain and blockers preserve all actual source solids
within the rectangle. Source hash covers the complete supplied source, including
unselected planes. Returned nested records are detached from source, inputs,
other records and repeated extractions. Equal inputs give equal DTOs/hashes.

## Links and boundary metadata

`source_links` retains actual directed **door** records in source order when the
link is incident on the selected plane and every endpoint belonging to that plane
is inside the rectangle. The cross-plane endpoint remains its complete original
address; it is not a local RT cell. No door is synthesized at a crop border.
Stair metadata is not included by this policy and no RT stair is inferred.

`boundary_neighbors` contains each legal same-plane cardinal pair from an open
cell inside the rectangle to a source-walkable neighbor outside it. Enumeration
is row-major by inside cell, then north/east/south/west. Each record contains
relative inside `cell`, cardinal `direction`, and full source `from/to` addresses.
Both endpoints are checked with the compiled source's public `address_valid`.
There are no pairs beyond actual source bounds or through real source solids.
Whole-plane selections consequently have no boundary neighbors.

These records grant **no escape, door traversal, physical wall or combat-boundary
meaning**. A versioned source/admission policy must separately decide legal
disengagement and terminal return. `#` always means a real selected source solid;
the absence of cells outside this DTO must not be presented as an invented wall.

## Authority and limits

This DTO is not an RT scenario. The caller must select a ruleset whose board limit
admits its area and author any actual cover, terrain costs, blocker tops, heights,
stairs or lightness. H0 is a declared extraction policy, not source elevation.
Participant identity, canonical pose authenticity, combat profiles, hostility,
crime, RNG, seed/attempt allocation, replay/save/settlement and physical return
remain with their owning source/transaction/Main modules. No SceneTree, file,
save, RNG or canonical-state write occurs. This helper currently consumes only
validated Town geometry; continuous fields need their own public source adapter.
