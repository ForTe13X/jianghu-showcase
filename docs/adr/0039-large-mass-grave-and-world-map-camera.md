# ADR-0039: Large Mass Grave source and macro-to-region world camera

Status: accepted for the current owner-directed implementation (2026-10-13).

## Context

The first ordinary realtime Mass Grave route proved source-backed 1v2 entry, replay, save, loot and a return to World, but its 3×6 board was too small for the intended spatial fight. The World screen also exposed a whole-China atlas and dense controls at a scale where the active Qinghe routes were unreadable. The owner directed a larger, more complex actual battle scene and a complete camera/viewport overhaul, using Tactics Ogre's terrain composition and Wandering Sword's regional framing as references. The game remains realtime, cardinal and controller-first.

## Decision

Fresh Mass Grave attempts use the separate `d01_mass_grave_source_v2` producer and a source-pinned 18×12 board. Central grave gate, western raised stone stair route and eastern bridge/mud route are genuine walkable alternatives with authored blockers, H0/H1 contact and terrain-specific movement time. Existing actors, skills, decks, resources and source roles are rebuilt from the current world. No lightness ability is inferred for Chen Yu. The large scene visualizes these facts through an unrotated 2.5D tile grid, follows the actor locally and retains the small overhead prepared-card stack. The scene does not write the battle or world.

Old `d01_mass_grave_source_v1` active4 attempts, checkpoint payloads and receipt2 settlements keep their exact identity, content and 3×6 scene. A strict source/mapping/ruleset/scenario tuple selects the producer for recovery and replay verification; fresh admission alone selects v2. Save envelope, RNG streams and ordinary settlement policy do not change.

The World screen enters at a broad macro map, then uses a continuous camera move to focus Qinghe and reveal its local landscape across the whole clipped map viewport. Zoom out/reset reverses the same relationship. The micro landscape is a full-viewport level of detail, never a rectangular inset over the macro atlas. Both levels share the authoritative seven-site graph, current position, routes, discovery/fog and action permissions. Camera focus, zoom and pan are view-local state; returning to macro view changes no world fact, named RNG cursor or save byte. Region art is independently authored from the idealized concept storyboard; labels, routes and fog remain code-owned overlays. The regional painting is not a source of travel or discovery facts.

## Evidence and limits

Source geometry, replay and UI tests plus native 640×360 and 1280×720 framebuffer reviews are required before claiming the new route/visual presentation. Full regression is required because the world ledger and Main source dispatch changed. A scripted movie demonstrates exercised inputs and one observed trajectory; it does not certify physical-controller feel, long-term balance or performance. Exact results and limitations are recorded in `godot/game/STATUS.md` and the E: validation/evidence packet.
