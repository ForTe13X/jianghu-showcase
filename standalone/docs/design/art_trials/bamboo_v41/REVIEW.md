# Bamboo Pass Block 1 gate kit V41

Date: 2026-09-28  
Status: **open; source review only; no terrain candidate is admitted to normal gameplay**

V41 consolidates the next work gate from [Bamboo Pass integration blueprint V2](../../QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.md). It compares Trial 04, route Study 18, the V29 world-contact audit, the current V38/V40 runtime props, two isolated bamboo sources, and Chen Yu at the 24×36 display contract.

[`bamboo_block1_gate_kit_review.png`](bamboo_block1_gate_kit_review.png) is an authored source contact sheet, not a gameplay screenshot or production asset. SHA-256: `607DC6E392CB3D72670435AFE91138051999502816B6CB33DC23D29D09074A72`.

## Review findings

- Trial 04 places the road near the west route, but its broad connected pond and edge style do not pass the V2 shared-ground contact.
- Study 18 uses the edited route and water ownership, but its ground rhythm is sparse and the north/west district joins remain unresolved.
- The V29 contact audit still shows a sharp material and density seam at the district's west edge near camera x≈290 and a hard top edge near y≈64.
- The V29 edge and lateral bamboo objects are useful isolated references, but neither has passed a whole-camera lighting, contact, and route review.
- V40's fern is a scoped undergrowth instance; it does not supply the common terrain, route shoulders, water ownership, or district join required for Block 1.

The gate remains open until one camera proof contains continuous moss/soil ground, the 28–34px west path, separate water/bank ownership where visible, two distinct forest masses, a 24×36 actor, and the district's west and north contacts. The visual proof must keep road/path art separate from walkable authority and must not alter canonical actions or RNG.

## V41 second ground contact result

Ground material 02 came back brighter, but its palette-matched output is dominated by tan and outlined mottles rather than the district's mossy floor. The same-camera proof [`district_ground_route_contact_04.png`](district_ground_route_contact_04.png) confirms the west and north seams remain visible. SHA-256: `5F261DA6D67744E8B6737396EE79A32B08FBDC394067EDAEEE9114DA0AB86BE6`. This revision is rejected too.

## V41 third ground contact result

Ground material 03 is greener and has no white frame. Matching it to a palette extracted from the full district painting retained more colors but barely changed its value range; a material-scale overlay still reads darker and less locally varied than the district clearing. The leaf scatter also forms visible repeated horizontal bands. [`district_ground_route_contact_05.png`](district_ground_route_contact_05.png) confirms the x≈290 west seam and y≈64 north seam remain hard. SHA-256: `6300577CC02F13EBDF450FC772BC0EB1B16BEFDF5E12499274DC8B4BC757EFBC`. This candidate is rejected for runtime.

The actual district master still owns a single baked painting containing ground, road, water and landmarks. The first camera proof therefore cannot pass by replacing only the adjacent ground rectangle; the adjoining district terrain/material ownership must be resolved in the same cutover. Keep the V2 gate open.

## Work in flight

## V41 material contact result

PixelLab generated a 640×360 ground-only material (job `56baf2cb-9a32-419d-9b40-69050864b62c`) and palette-matched it to the Bamboo district. A separate Trial 04 route extraction keeps the PixelLab road art while discarding that study's connected pond and unrelated ground islands. A distinct 160×192 bamboo edge object was palette-matched to the same district palette. These are review overlays only; they do not define collision or walkability authority.

[`district_ground_route_contact_03.png`](district_ground_route_contact_03.png) shows the material at the V2 review camera, with Chen Yu displayed at 24×36 and two separate bamboo masses. SHA-256: `426F6DA9DE81013C0F381308FA34AD583C6516373F10E55FABBcb4E8C906CEC5`.

The proof **fails the gate**: the candidate floor is substantially darker and more uniform than the district clearing, the x≈290 west contact remains a hard vertical seam, and the y≈64 north contact remains a hard horizontal seam. The new thin culm group also reads as two bright isolated leaf tips at this scale, so it is not admitted. Do not integrate these sources into the normal map. All three ground generations are complete and rejected for runtime. The next art slice needs an adjoining ground/forest transition that also resolves the old district master's baked ground, road and water ownership; no generation is currently running.

Do not tile the full camera as a repeating 32px wallpaper or reuse the blueprint image as runtime art.

No runtime scene, canonical route, interaction, save, or RNG changed for V41.
