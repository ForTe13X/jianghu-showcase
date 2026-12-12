# ADR-0046: Unified journey entry and source-bound resident ACT

Status: Accepted for implementation, 2026-10-17.

## Why

The owner requests a complete game entry, living residents and reusable transformation of the current environment into the latest realtime battle board. Training-first entry and the tea-only flat grid no longer express the current game.

## Decision

- `godot/project.godot` opens SkeletonMain. Its owned Menu is the only save-aware front door: Continue/New are primary, detached training is secondary. The old launcher is a compatibility forwarder. This supersedes ADR-0020's training-first entry choice; its realtime default and historical consumer boundaries remain.
- Menu is a projection; Main alone reads and adopts saves. Training uses three closed IDs and no world allocation. Pending/future saves keep their existing holds. Missing files and unreadable files are different UI states.
- The new local resident source takes actual Town geometry, plane, player cell and named resident pose. A deterministic bounded street region retains real solids and contact metadata; small interiors retain their full plane. The region is not a second world or a fabricated arena.
- Active6 / receipt5 / envelope16 are explicit new unions. Active5 / receipt4, legacy source definitions, RNG stream serialization and historical pending saves retain their meanings. Source rebuilding, command replay, law ownership, checkpoint CAS and exactly-once settlement remain required.
- First legal attack authorization records assault even on a miss. New resident profiles are authored provisional content; occupation does not invent a skill. Eight named Town residents are supported; presentation-only street crowds and field sprites do not gain canonical identities by inference.
- Life schema2 / Town child3 add four named people with existing real homes, doors, stairs and workplaces. Loading an envelope preserves bytes; explicit nonpending continuation adoption preserves all four existing residents, clock and kitchen. New production games initialize eight.
- Cardinal X/Y, ground depth0.75 and upright sprites present actual Town materials and props. Visual wall volume does not fabricate source gameplay elevation. Latest draft/order, attack previews, phase labels and overhead cards reuse the realtime presentation interfaces.
- Idealized images guide hierarchy and materials only. Runtime pixels remain separately traced production art. PixelLab quota exhaustion leaves an explicitly disclosed directional-idle gait fallback for ungenerated residents.

## Verification

Implementation is not promotion. Compile, strict affected and full regression, old-save recovery, source/exit integrity, native640/1280 visual inspection and a subtitled narrated in-game walkthrough must run before runtime delivery. Synthetic input does not establish physical-controller feel.
