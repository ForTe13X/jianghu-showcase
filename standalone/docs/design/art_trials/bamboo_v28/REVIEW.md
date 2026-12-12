# Bamboo Block 1 terrain base trials (V28)

Contract: [base-first assembly V28](../../QINGHE_BAMBOO_BLOCK1_BASE_FIRST_V28.md). All trials are native `640×360` PixelLab images. Pro trials 01, 02 and 04 use palette/detail/shading guidance from source job `b98afbf3-d88d-4c24-bb6b-9061c70e5825`; trial 03 uses Pixen. These are review art, not runtime assets.

## Trial 01 — rejected

- PixelLab job `2996340d-39e4-4744-b33e-ce0db6701109`; Creator asset `3f89834d-91bf-54d4-a382-f84f3d95cbb7`.
- File: `terrain_base_trial_01.png`, `640×360` opaque RGBA, SHA-256 `AE52F29CCAF0A1118DB5693A0AEB3FDBFFEEF93EF514C946A51C59929EE42E0A`.
- The path dissolves into a large bright clearing near the north border, so the required north-south path is not continuous. The stream dominates the eastern ground and leaves too little open damp clearing. No tree or bamboo object is visibly baked in, and the muted palette is usable as a reference.
- Decision: reject for Block 1 terrain. Do not place it in the playable encounter or isolated runtime preview.

## Trial 02 — rejected for terrain use

- PixelLab job `91b1833d-6c27-4fe3-808f-86f72923caf4`; Creator asset `dd9b30f4-4acc-5b19-8f72-a96abf8acfdd`.
- File: `terrain_base_trial_02.png`, `640×360` opaque RGBA, SHA-256 `7ECC1A11F55B18F8A084D33C861846A56150DFB0697076587D6D1297BDA06942`.
- The narrow west path now reaches both frame borders, and the water is a slim far-right stream. A conspicuous raised rock/wood and vegetation cluster remains baked around `(425,220)`, and the dark patch around `(220,145)` looks like an isolated stamped island rather than quiet ground contact. The base-first contract requires both to be part of separate object layers or integrated low ground.
- Decision: reject as production terrain. The path and water proportions are a useful composition reference for a further PixelLab pass, but this bitmap does not enter the isolated runtime preview or normal encounter.

No Block 1 terrain has passed the visual gate yet. The accepted V27 canopy remains only a depth trial over the old baked backdrop; a clean ground base and separate vegetation are still required before any encounter integration.

## Exact repair of trial 02 — rejected

PixelLab Pixel Workbench imported job `91b1833d-6c27-4fe3-808f-86f72923caf4` as image `95b0d68f-d609-49d6-bb6b-749b9240900b`. Two exact `copy_region` edit passes produced image `f8ddb337-c654-4b19-8ca1-7627f00a09b1`. Saved file `terrain_base_trial_02_patch_rejected.png`, SHA-256 `785C480DE29145372A2479356FEA43DE0DBAC46D26D0CC45BCBE498A37D4D981`. The raised object is gone, but native-scale review shows hard rectangular borders around both replaced areas and a repeated moss cluster. The repair fails the same ground-continuity gate and stays out of runtime.

## Trial 03 — rejected

PixelLab Pixen job `d8688d78-57f4-4aba-a73a-4600d8e99996`, Creator asset `39db9a88-60a6-587a-8eb0-1d183213f9fa`, produced `terrain_base_trial_03.png`, SHA-256 `1330604AAF555159DDA5CDAF8F470D17FDFC9EC93D86265E9ADDDDAD13CA6980`. Native review shows three broad paved lanes, several baked trees and rocks, and a structure in the northwest. It violates the narrow single path and terrain-only requirements. Reject; the Pro source remains the stronger palette and camera reference.

## Trial 04 — rejected

PixelLab Pro job `20b98c4e-19a9-4afd-9498-7ddefa2b6805` used `base_layout_reference.png` as a composition reference and the V25 source for palette/detail/shading. Creator asset `8a0f40ea-9e78-583b-8619-c33f4116bf8b` produced `terrain_base_trial_04.png`, SHA-256 `5C8C0DD0BAFEB37EBDC9382FFC1EFF2583695DA3E8E672986E822759089B1862`. The west path remains near the requested corridor, but its north edge blends into a bright clearing; the eastern water occupies a large two-lobed basin rather than restrained shallow ground. Dark baked stalk silhouettes and isolated soil patches also violate the empty terrain plane. Reject for Block 1.

Four generation trials and two exact PixelLab repair passes have not produced a clean ground plate. Stop the current full-frame generation loop; continue with the separate actor presentation gate and retain these images as source studies only.
