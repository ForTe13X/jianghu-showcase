# Sihai Inn editable model source

Promoted V3 cutaway ownership repair, 2026-10-19. The only runtime GLB is
`../../godot/labs/skeleton_lab/assets/sihai_inn_model_v1/sihai_inn_live_v1.glb`.
This directory is outside `godot/` so Blender source is not auto-imported.

## Exact source

- Current editable `sihai_inn_live_v3.blend`: `ac5c27ef975d6d626d41e4285e0f581005a371003b311fbd335327e1cecda504` (5894364 bytes).
- Runtime GLB: `65ee5ee926dd9db26347f0f1684b56eb38085584fbdee40dea72005f27a1871b` (19373336 bytes).
- Historical refined `sihai_inn_live_v2.blend` remains unchanged: `71b4cc336babc472019fc7630ac1af6f61a09ccdf3a110efae330cf24ca8c6d4`.
- Source binding: `92275303c02e2e645847b6b9714c935f28bbaecdba904bdc6e7b2f7b336271cb`; exact 15x15 north-door inn, two floors,
  source stair portal and 25 existing furnishing cells.
- Furniture semantics: `43b1f9518adc5cdd47c4cb3b54b63902749da477e1452265cb06ced735e96882`. Interpretations come from the already
  admitted PixelLab furniture atlas job `92baab04-ef71-4473-bb51-d28b0922915c`,
  not sampled source pixels or new gameplay rules. Art63 round-table subtype is
  medium-confidence. Full earlier atlas provenance is preserved byte-for-byte.
- Worktree base: `f9955db96beb9305023639a0351f3f5f20caf917` / tree `63013d91026b279fd154911b61c61541ff120605`. This is a base
  identity, not a claim that dirty changes have already been committed/tested.
- Current Root promotion: `E:/Jianghu/validation/sihai_live_inn_20261019_v1/root_cutaway_model_promotion_v1.json`. The earlier `root_refined_model_promotion_v1.json` and `provenance/PROMOTION_SOURCE_PINS.json` retain their historical V2 source/destination identities; they do not describe the current replacement GLB.

## Authorship and reference use

Geometry and PBR maps are authored procedurally by the preserved V3 builder and
interior-refinement script. Concept/reference images supplied visual direction;
their pixels were not cropped, sampled, projected or embedded as runtime assets.
No reference video/audio content is included. The bitmap atlas is used only to
interpret existing furniture roles; source collision and identity remain owned
by QingheTownLayout and the canonical world modules.

The sign converts the existing Fusion Pixel 12px font into mesh geometry. Its
source is packed in the editable blend; the original font SHA and full SIL
OFL-1.1 text are preserved in provenance/. This package grants no new rights to
earlier PixelLab assets. Existing attribution/licence limits remain in force.

## Coordinate and visibility contract

Source X is east/right and source Y is south/down; one source cell maps to one
prototype model unit. Source origin is cell(10,36). Blender uses (x,-y,height),
and glTF imports into Godot as (x,height,+y). Floor visual heights are 0 and3.4,
presentation tuning rather than authored metric world geometry. Named anchors
and all297 current source walkable-cell markers remain in SourceAnchors.

Normal gameplay keeps north screen-up and no yaw. Inspection orbit/zoom/facing
changes are local and pause through the existing Town modal/clock owner.
Roof, two floors, all four facade sides per floor and ceilings have separate
groups; the parent-owned renderer hides overhead and camera-near assemblies.
The fifteenth group, `ExteriorDetails`, owns the hanging exterior sign and its
brackets/inlay/text, and is hidden on both interior floors. Upstairs facade
sills/rails belong to `NorthWalls2` and cannot remain in floor-one cutaways.
Model meshes do not create collision, navigation, doors, services or rewards.

## Cutaway ownership repair (v3)

Native side inspection exposed an unsupported-looking sign after canopy removal
and upper-floor rails grouped into `NorthWalls1`. The additive
[repair producer](sources/repair_cutaway_grouping_v4.py) splits the original
facade polygon batch at its empty vertical gap, reparents exterior attachments
without transform decomposition, and assigns upstairs detail to `NorthWalls2`.
The [build receipt](provenance/cutaway_build_receipt_v1.json) and
[independent reopened audit](provenance/cutaway_saved_source_glb_audit_v1.json)
record exact before/after world triangle/UV/material multisets, including the
decoded V2/V3 GLBs under the documented f32 signature. No positional or UV
tolerance was used for that comparison. All307 anchors/properties and297 source
cell markers remain unchanged; anchor axis-conversion error was0.

The current [export contract](sources/export_contract.expected.v3.json) has545
nodes,222 Blender MESH objects,220 positive GLB mesh owners,2 zero-surface nodes,
15 direct groups and the same261,212 triangles. Model visibility is presentation,
not new gameplay geometry. Three failed producer attempts remain externally;
they wrote no replacement model. The fourth preserves exact surfaces and its
closed CLI receipts are archived here. This repair does not establish final
material/light quality or runtime acceptance; those require their own evidence.

## Export observer correction (v2)

The historical [source-derived export contract](sources/export_contract.expected.v2.json)
corrects an observer assumption; the earlier `sources/export_contract.expected.json`
and original provenance files remain byte-for-byte historical records. The one
formatting-only authoring derivative is identified below.
Actual saved Blender source has 221 MESH objects, of which 219 have evaluated
surface triangles and become GLB mesh owners. The two zero-surface stove-detail
objects legally remain nodes without mesh ownership. This general surface predicate
was applied to all 543 saved descendants, without a name whitelist.

The [read-only audit producer](sources/audit_saved_export_contract_v2.py) checked
all names/parents, 14 direct groups, 307 anchors (297 cell markers) and 261,212
evaluated/exported triangles against the unchanged GLB. The
[correction record](provenance/export_observer_correction_v2.json) pins the closed
CLI receipt and full external source-graph receipt. No asset geometry or runtime
source changed. This observer correction does not establish the cause of the
separate full-project import heap failure or prove runtime/visual acceptance.

## Reproduction and limits

The executed original authoring scripts remain unchanged at the recorded external
E: paths. Repository copies retain their source hashes and single-run guards;
the V3 builder copy removes only eight trailing spaces on blank line517, as
recorded in [packaging correction](provenance/source_formatting_v1.json).
Its Python AST is unchanged; the formatted copy has not been executed. Historical
build receipts still pin the actual original producer. Scripts need path/source
configuration before use elsewhere. This is NOT a portable one-command rebuild.
The refined script consumes the original V1 blend; its hash and external source
location are retained in the refinement receipt. The original V1 blend/GLB and
all build/render logs stay under E:/Jianghu/design_review, not duplicated here.
Packed maps/font are part of the editable blend; runtime maps are embedded in GLB.

Clearance checks are conservative evaluated-triangle/AABB inspections over297
prototype body columns, not 3D game physics. The stairs are an existing discrete
same-cell portal, not a constructed traversable flight. Source movement and NPC
routine/identity/time/save authority remain in Town/Main/reducer. Final material,
light, compound integration, human controller feel, performance/LOD and whole-game
visual quality are not accepted by this source package. Native runtime evidence
belongs to the current game status and external qualification/capture receipts.
