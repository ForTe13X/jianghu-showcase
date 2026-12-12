# V3 connected west-guard thrust — source candidate

This source trial uses the accepted PixelLab guard `721c66de-a39c-4571-a51f-431ae9c82e77` in its west view. The local native idle is [`west.png`](../../../../../../godot/labs/combat_rt_lab/assets/rt18_causeway/guard_directions/west.png), SHA-256 `c1e129e8eed0c4463dabad30c5d538c55fb7d8674a9e820a8e77421c2a599952`. Its eight native frames were copied unchanged into the opt-in playable RT18 causeway V2 presentation preview; this folder remains the PixelLab source and provenance record.

The exact PixelLab workbench drawing is `76deba0b-4f7e-4d1b-a495-81a57254cd27`, revised from `0bb9018b-adf4-41a1-bc29-85a28c76ad84` through `90d0e131-9803-494e-8eab-362912397a96`. The [recipe](recipe.json) and [layer archive](layers.npz) are unmodified service exports. The 64×64 canvas holds the unscaled native 48×48 sprite at offset `(8,8)` to give the westward point room. Native pivot `(24,44)` maps to review-canvas `(32,52)`. The boots, hat, face, shoulder base and costume palette stay registered. A separate lower arm, hand, wooden shaft and steel point are drawn as a connected silhouette through the action; the first and last frames use the accepted idle.

| Phase | Frames, zero-based | Duration |
| --- | --- | ---: |
| Idle | 0 | 120 ms |
| Raise / ready | 1 | 100 ms |
| Pull back | 2 | 100 ms |
| Thrust / contact | 3–4 | 60 + 90 ms |
| Recoil | 5 | 100 ms |
| Lower | 6 | 100 ms |
| Idle | 7 | 120 ms |

Total: 8 frames, 790 ms. PixelLab [full sheet](full_sheet.png) is 256×128 (four 64×64 columns); [GIF](animation.gif) is 64×64. The [native frame folder](native_48/) contains lossless, unscaled 48×48 PNG crops. [`extract_native_frames.py`](extract_native_frames.py) creates those crops and [`manifest.json`](native_48/manifest.json) records individual hashes and durations. PixelLab clears hidden RGB under fully transparent pixels, so the sheet's idle images are visibly and alpha identical to the local source but not byte identical. Native frames 0 and 7 copy the original PNG byte for byte. Visible source pixels and alpha were checked equal before that export.

At 4× and 10× review, V3 reads as a pullback and westward thrust, with the forearm/hand over the shaft and no V2 detached blade. A first pass left an isolated dark pixel below the shaft; the final guarded revision removed it on action frames. PixelLab `lint` then reported 0 errors and 0 warnings. `motion` reported a zero-pixel loop seam and the intended contact hold at frames 4–5 in one-based notation. The full sheet and enlarged arm/weapon crops were inspected. Native 1280×720 recordings at 30 and 60 FPS now show the opt-in west thrust in the playable causeway; the 60 FPS first exchange shows recovery poses through 4.10–4.20 s before idle by 4.25 s. The observed guard uses a basic attack with 10/3/15 windup/active/recovery ticks, rather than the guard card's 10/1/0 profile. **Physical presentation, multi-direction attacks, human art review and rights approval remain open.** The GIF and native recordings support that review. This is a stronger candidate than rejected V1/V2, pending the broader production-art and rights gate.

Original export SHA-256: sheet `702c9b20a64ff880a2dfd4a07dd09a065f392ef0fd553b9cdaa4eabb44717ce5`; GIF `f5992f3408dc49eace9604d4127929676210f59ed9f63756b9b30077d7507a43`; recipe `920270ce0023448c67ce5fbaa21ecdb23f0346860780a5fe59837ba5eb6cb4a4`; layers `7495e39622bac555e1d62be8125b4b6b4f2da713e705f90deee533db9bde90ce`.
