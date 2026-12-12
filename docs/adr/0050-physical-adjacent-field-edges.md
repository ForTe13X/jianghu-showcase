# ADR-0050 — Physical adjacent field edges

Status: accepted scoped implementation, 2026-10-19.

## Context

The owner distinguishes long-distance caravan travel from walking between
adjacent scenes, using Stoneshard as the local-transition reference. Exploration
already advances the accepted unified civil clock. Charging another full travel
day when a body reaches the boundary would double-count the walked journey.

## Decision

The first physical pair is Bamboo Road's east edge and Eastern Fields' west
edge. Their source ports are explicit reciprocal metadata in the existing
nineteen-hex region. No automatic conversion from six axial neighbors to four
screen directions is allowed. Both scenes remain cardinal and retain current
runtime artwork. Source road extensions use foot-centered paths; body origins,
entry poses, facing and lane bounds are separately explicit.

The screen emits only the source port ID after a collision-accepted outward
boundary attempt. Main independently validates its live emitter, actual pose,
fresh templates, reciprocal port, real grid adjacency, actor/companion/pending
state and current offer. Existing SaveManager CAS publishes the complete arrival
candidate and cloned RNG before the receiver derives its source entry pose.
Failure keeps the source world, pose, resources and RNG and requires release
before retry. After a successful short fade, a direction already held inward
continues ordinary walking/running. Opposing/tangent input and true modal/focus
holds retain release rearm. The fade never commits gameplay.

`SkeletonGameState.local_edge_travel_offer` and `cross_local_edge` are separate
public entry points. They admit exactly one real adjacent hex, add zero days and
zero daily satiety cost, and retain existing entered-tile encounter draws,
visibility promotion and arrival pursuit priority through the shared travel
implementation. The exploration clock spends time while walking and pauses
during the transition without discarding its partial minute. Genuine menus,
focus loss and other pauses retain their existing clock policy.

## Compatibility and limits

- Existing `TravelResolver.quote/travel` and `travel_offer/move_to` retain their
  destination travel costs, daily tick order and existing RNG traces. A local
  offer is identified by its separate API, with the existing closed TravelOffer
  schema; it must not be fed to macro execution as a replacement quote.
- No new RNG stream, tile identity, save version, persistent pose or reseeding.
  Existing world/crime streams and exactly-once saved arrival ownership remain.
- Receiver pose/facing is session-local. Cold Continue restores the saved world
  and uses the existing field spawn; it does not restore a persistent edge pose.
- Other field contacts, Town gates and macro Journey remain their existing
  compatibility routes. This pair does not complete long-distance itineraries,
  all nineteen scene edges, new building art or the broader world overhaul.

## Verification

Source/collision, screen and Main tests cover reciprocal ports, wrong edges,
blocked lanes, duplicate/held/stale intents, modal guards, failed writes, an
external CAS winner, arrival encounters, cold Continue and clock continuity.
Detached rules tests pin zero additional time against retained macro charges.
Promotion requires strict import/compiles, affected tests, full unit regression
and native ordinary synthetic-input evidence. These are distinct from human
controller feel, final art approval and performance measurement.
