# ADR-0029: Bound serialized realtime checkpoint decoding

Status: Accepted, 2026-10-10. Scope: `rtcp1:` realtime checkpoints at the RT codec boundary.

## Context

The codec previously base64-decoded and deserialized an arbitrarily long checkpoint string before checking its schema, state hash, and content pins. A hash-valid world save can still contain a very large pending checkpoint. AC-22 asks for an explainable oversized-payload rejection while keeping the committed save intact and avoiding object loading.

An isolated Godot 4.6.2 measurement of 79 opening and live samples from the nine current RT content directories found a maximum of 58,400 raw bytes and 77,874 encoded characters for an eight-actor battle. This measurement informs a conservative limit; it is not a promise that future content always stays below it.

## Decision

An `rtcp1:` checkpoint may contain at most **1,048,576 raw bytes**. Its entire prefixed base64 representation may contain at most **1,398,110 characters**. The codec rejects an encoded string over the limit before base64 decoding, and rejects decoded bytes over the raw limit before Variant deserialization. Encoding refuses to emit an invalid or over-limit checkpoint. The decoder uses Godot's object-disallowing `bytes_to_var` API and never calls `bytes_to_var_with_objects` for checkpoint input. Rejections return a diagnostic and no restored battle state.

This tightens compatibility: a pre-existing valid checkpoint above the limit will no longer restore. Current measured content is about 18 times smaller than the raw limit. The checkpoint schema, RNG streams, world save envelope and settlement writer remain unchanged. The owning save remains intact when a pending attempt fails checkpoint inspection; rejection does not authorize a new game or fabricate a result. Increasing this limit later requires an explicit compatibility review and resource measurement.

## Checks and limits

Focused codec tests cover the size boundaries, malformed payloads, invalid hash/pins, unknown schema and object-bearing bytes. A cold Main/save test checks rejection without overwriting an occupied slot. The limit bounds checkpoint deserialization, not arbitrary JSON save-envelope parsing by `SaveManager`. B01 production world entry and Resume remain held for approved source geometry and setup.
