# Detached physical pursuit candidate V1

This opt-in candidate answers one question: after an existing delivered response case, can the actual officer find and physically reach the player using source terrain? It is **not connected to Main, the civil clock, ACT admission, saves or law**. The current live Town4 search behavior remains unchanged.

## Candidate decision

- Sight requires the same site/floor, a straight cardinal line of at most six cells, valid source edges and no intervening resident body. There is no diagonal vision or vision through walls, floors or doors.
- Each decision permits at most two occupied-path cardinal edges. Neighbors are considered north/east/south/west; equal paths retain that deterministic order. The actual player and all source residents occupy their cells.
- A sighting updates the candidate last-known address. Without sight, the officer follows only that address, never the unseen player's new location. Reaching a legal neighboring cell begins a search; one further decision without sight exhausts this candidate search.
- Actual adjacent sight stops movement and produces `contact_ready`. This is a contact **proposal**, not permission to start combat. Terminal candidate phases do not repeat contacts.

The candidate decision index is not canonical elapsed time. Ordinary needs, schedules, kitchen accounting, day/minute, response jobs, crimes and RNG do not advance. Only a detached officer row and candidate tracking are projected; its authored routine goal is retained and its continuation rebuilt from the accepted endpoint. This projection cannot be adopted into the live world without a joint time/occupancy/reducer owner.

## Public seam

`QingheCivilPursuitPlan.begin(life, jobs, job_id, geometry)` accepts a source-valid Life3 and selected Job1 in `approaching` or `arrived`, with its delivered report/self-defense descriptor. It returns copied candidate life/tracking, events, an empty contact proposal, input hash pins and a diagnostic.

`advance(life, jobs, tracking, geometry, player_pose)` validates the complete current source and explicit integer player bookmark before computing a candidate decision. Success returns the same result fields. Failure returns no adoptable candidate. Inputs are unchanged and outputs do not alias them. Tracking binds the current Life image, jobs and geometry; changing those inputs requires a newly admitted candidate.

`rederive_contact_proposal(life, jobs, tracking, geometry, player_pose, proposed)` recomputes the preview from its retained actual preimages and requires exact proposal equality. It returns only `{ok, contact_proposal, diagnostic}`; it does not authenticate a World case or permit adoption.

Hashes detect stale/different inputs; they do not authenticate a caller-created tracking history. The helper cannot validate a criminal case or receipt because it does not receive the owning World. A future live consumer must independently reconstruct and replay the lineage, validate the original crime/receipt, claim the same job through the owning reducer and disk CAS, and allocate any battle through the existing named RNG stream.

## Compatibility and next consumer

No existing schema, active6/7/8, receipt5/6/7, Save18, RNG serialization, SourceV1/V2/V3, world job or legacy consumer changes. The candidate does not close/delete its original job or repeat its crime.

Renewed ACT needs a distinct pursuit source/protocol: the real officer may initiate combat without a new player offense, and all actual nearby bystanders must retain their identities and bodies. The old V3 four-person new-assault/report sequence cannot represent that event. Live begin/checkpoint/return/settlement, neutral participation, repeated escape and recovery remain unimplemented here. The blueprint and native projection are design/engineering evidence, not manual controller or balance acceptance.
