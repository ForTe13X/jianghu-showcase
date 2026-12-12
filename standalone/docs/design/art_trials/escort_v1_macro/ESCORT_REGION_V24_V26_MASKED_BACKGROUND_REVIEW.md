# Escort V24–V26: masked ImageGen background trials

Date: 2026-10-03. These scenes inherit V22's opt-in connected forest and V19's ground, Bézier routes, props, actors and seven action anchors. None changes the normal Escort scene, approved 688×384 source PNG, blockers, Main action dispatch, save or RNG code. PixelLab was not called.

## Composition contract

The [roof matte](ESCORT_NORTH_ROOF_MATTE_REVIEW.md) is an editable 688×384 source-coordinate SVG plus a binary PNG. White pixels identify background that may be replaced; black protects original art. The mask has 20,780 white pixels and makes all local rows `y>=174` black. World coordinates are `(680+u,384+v)`. Its PNG SHA-256 is `DD901A070A10ECDB9E372F04B240940304B2578D787AD0388347939F69006B3F`; the approved source PNG retains SHA-256 `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782`.

`escort_backdrop_matte_v24.gdshader` samples the mask with nearest filtering. It shows the original source where the mask is black and reveals layers below where the mask is white. V24 shows the existing transparent ImageGen forest and terrain under that window. V25 adds the ImageGen environmental painting as a separate 1679×937 source scaled to the yard's exact 688×384 footprint, at z `-10` behind the protected source sprite at z `-9`. The source was initially rejected as a **full-scene replacement** because ImageGen redrew the courtyard; V25 reuses only its environmental pixels through the authored matte. The copied pilot asset SHA-256 is `3B8D94E161F1BDFB8BBAE044C47CC8EF7497FDC9406A4080D2A1C9587E18DCC2`. V26 adds an irregular top/side/bottom alpha feather to that pilot background layer.

## Native evidence

| Trial | Same 1280×720 north camera | Same whole-map camera | Observation |
| --- | --- | --- | --- |
| V24 | [north](escort_macro_candidate_v24_north.png), SHA-256 `26047039A249E707765A12D957BB4E4B79A276057FFDB01BA4C1C1C1DF5FCEBB` | [full](escort_macro_candidate_v24_full.png), SHA-256 `DCB20AC599D3BB0A7E931CB10AC1255068FBD6A2CC825F29558D29A0C703C6E2` | The matte keeps architecture, but transparent forest leaves plain brown terrain exposed behind portions of the roof. |
| V25 | [north](escort_macro_candidate_v25_north.png), SHA-256 `53A6EC11AC0B1363E720AAE839F1B745344C3E718638D7FC001444C46B140626` | [full](escort_macro_candidate_v25_full.png), SHA-256 `A9FCC0F31DAA079FF3B8B5FB3C23E4A9A19C664AEE050E0218CEFA36B3B83461` | Opaque generated landscape fills the window, but the full painting forms another visible 688×384 rectangular sheet. |
| V26 | [north](escort_macro_candidate_v26_north.png), SHA-256 `2A04828057BB23C5929155259F9A7A5EAA324AA8B83C95A28B812787BF018F15` | [full](escort_macro_candidate_v26_full.png), SHA-256 `09964DD175D4ED706504D38CBBDB87637F447C6F64F62677039939BAB8E41708` | The outer rectangle is softer, but a brown band, pale central roof-side panel and generated/art-scale mismatch remain visible. |

Each final image came from an eight-frame Godot 4.6.2 Movie Maker AVI at 60 FPS. All six final runs exited 0; `v24_capture_*.log`, `v25_capture_*.log` and `v26_capture_*.log` contain no `ERROR:` or `SCRIPT ERROR`. Godot MCP Pro opened V24, V25 and V26 in the standalone project; its V26 tree contained both forest and pilot background nodes and its editor error scanner returned zero current errors. An initial V25 capture was discarded after its newly added child was absent in the loaded scene; the final scene tree/captures above were rechecked after correcting the TSCN source.

Read-only RGB comparison against the aligned V19 north capture found zero differing pixels in protected central screen rectangle `(350,420)..(930,700)` for V24, V25 and V26. This sample verifies the building/action-area crop and does not establish equality of every protected source pixel under the scene's pre-existing edge fades.

## Verdict and next art decision

**Reject V24–V26 as finished macro art.** The binary matte is a usable protection contract, and V26 is visually closer than V24/V25, but a generated whole-courtyard reinterpretation—even used only as a background—does not supply a native-scale extension that meets the forest, roof and outer grass in one continuous material/perspective system. The source image clips the high roof at its own top border. The next art source should be a dedicated background-only strip authored for world `x710..1360, y264..542`, with its lower boundary designed to meet the matte and a roof-cap solution that does not redraw approved roof pixels. Stop local fade adjustments here. V19 remains the ground-ownership diagnostic, V12 the route-proven opt-in candidate, and normal Escort remains unchanged. No gameplay recording was made for these rejected visual candidates.
