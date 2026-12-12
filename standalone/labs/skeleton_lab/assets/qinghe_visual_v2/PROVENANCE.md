# Qinghe visual v2 source-admission capsule

This folder is the bounded `QINGHE-VISUAL-ASSET-ADMISSION-A9` source capsule. It is
not a finished art kit and does not change either Town or battle-screen rendering.

## Adopted source candidate

The project-configured authenticated PixelLab account exported character
`8b161a4d-3f5f-409a-add1-2c00d53eade5`; no generation, credit use, or paid action
occurred in A9. The exact 21,306-byte response is retained as
`source/pixellab_qinghe_p0_traveller_idle_spritesheet.zip` and is the reproducible
preimage for the source-level SHA-256 receipt. Its metadata records the Jianghu-specific
creation prompt, but does not expose a reliable character-creation date. A9 independently
records only the 2026-09-02 retrieval/export. The derived PNG supplies eight idle rotations
and four six-frame directional walk rows at 32x32; the adjacent normalized layout JSON
freezes the exported cell and animation interpretation.

The authenticated account could export this account-scoped character, but PixelLab's
export does not expose a human account identity. That is recorded as an ownership-chain
limit: this capsule is engineering provenance, not independent legal adjudication.

PixelLab Terms of Service were reviewed on 2026-09-02 at
<https://www.pixellab.ai/termsofservice>. The coordinator records commercial and
non-commercial output use and modification as permitted, subject to the Terms and
Open RAIL-M restrictions, including no model-training use. This is an engineering
license review, not legal advice.

The candidate answers only this consumer question: may this exact directional player
movement sheet proceed to runtime integration review for the handcrafted Qinghe Town?
The stop line is strict: do not wire it into a screen, call either battle encounter
art-complete, or claim gameplay/Human Acceptance until the manifest closes every named
actor, skill cue, environment, UI, provenance, import, and exact-head evidence gate.
The closure also records a shared-state blocker rather than hiding it: current
`SkeletonGameState.is_valid` accepts any nonempty saved `player.loadout_id`, so exact
runtime closure cannot be claimed until state/setup entry constrains that domain to
the four canonical `BUILD_CHOICES`.

## Rejected references

Two image-generator trials (`5cb63fdb...` and `50b3ed5c...`) are recorded in the
manifest as rejected for runtime use. Both produced a 4x7 composition rather than the
requested 4x8 sheet; the second also redrew the source during background extraction.
They remain reference-only and are not copied into this repository. Their hash/byte
fields are explicitly `EXTERNAL_REJECTED_ONLY` historical receipts, not executable
evidence; only the adopted PixelLab source retains an exact source receipt here.

## Evidence ceiling

The manifest classification is `SOURCE_CANDIDATE`, its admitted encounter list is
empty, every encounter binding is forced `MISSING`, and `HUMAN_ACCEPTANCE` remains
`NOT_RUN`. The adopted source receipt hash/bytes, retained file hashes/bytes,
dimensions, animation bounds, provenance fields, license decision, exact reachable
loadout/skill gaps, actor-state requirements, unresolved encounter closures, and
fail-closed stop line are executable data checked by the A9 unit suite.
