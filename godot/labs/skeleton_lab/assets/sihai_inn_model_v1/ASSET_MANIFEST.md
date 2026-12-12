# Sihai Inn runtime model source

[Editable source and authoring notes](../../../../../art/sihai_inn_model_v1/README.md).

V3 cutaway ownership repair. Source promotion is not runtime requalification.

## Exact source

- Current editable `sihai_inn_live_v3.blend`: `ac5c27ef975d6d626d41e4285e0f581005a371003b311fbd335327e1cecda504` (5894364 bytes).
- Runtime GLB: `65ee5ee926dd9db26347f0f1684b56eb38085584fbdee40dea72005f27a1871b` (19373336 bytes).
- Historical refined `sihai_inn_live_v2.blend` remains unchanged in the source package.
- Source binding: `92275303c02e2e645847b6b9714c935f28bbaecdba904bdc6e7b2f7b336271cb`; exact 15x15 north-door inn, two floors,
  source stair portal and 25 existing furnishing cells.
- Furniture semantics: `43b1f9518adc5cdd47c4cb3b54b63902749da477e1452265cb06ced735e96882`. Interpretations come from the already
  admitted PixelLab furniture atlas job `92baab04-ef71-4473-bb51-d28b0922915c`,
  not sampled source pixels or new gameplay rules. Art63 round-table subtype is
  medium-confidence. Full earlier atlas provenance is preserved byte-for-byte.
- Worktree base: `f9955db96beb9305023639a0351f3f5f20caf917` / tree `63013d91026b279fd154911b61c61541ff120605`. This is a base
  identity, not a claim that dirty changes have already been committed/tested.
- Current Root promotion: `E:/Jianghu/validation/sihai_live_inn_20261019_v1/root_cutaway_model_promotion_v1.json`. Earlier promotion/source-pin records remain historical V2 evidence, not current replacement identities.

## Authorship and reference use

Geometry and PBR maps are authored procedurally by the preserved V3 builder and
interior-refinement script. Concept/reference images supplied visual direction;
their pixels were not cropped, sampled, projected or embedded as runtime assets.
No reference video/audio content is included. The bitmap atlas is used only to
interpret existing furniture roles; source collision and identity remain owned
by QingheTownLayout and the canonical world modules.

The sign converts the existing Fusion Pixel 12px font into mesh geometry. Its
source is packed in the editable blend; the original font SHA and full SIL
OFL-1.1 text are preserved in art/sihai_inn_model_v1/provenance/. This package grants no new rights to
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
The fifteenth group, `ExteriorDetails`, owns the hanging sign, brackets and
inlay/text and appears only in exterior inspection. Upstairs facade sills/rails
belong to `NorthWalls2`, so they cannot leak into floor-one cutaways. The V3
source contract records545 nodes,220 positive mesh owners and the unchanged
261,212 triangles. Saved-source and decoded-GLB before/after world surface/UV/
material multisets are exact under the recorded f32 signature; all307 source
anchors/properties remain unchanged. See the source package's additive repair
producer, current export contract and closed build/reopen-audit receipts.
Model meshes do not create collision, navigation, doors, services or rewards.

## Reproduction and limits

The executed original authoring scripts remain unchanged at their recorded E:
paths. Repository copies retain the source pins and single-run guards; the V3
builder copy removes only eight trailing spaces on blank line517, as recorded
in art/sihai_inn_model_v1/provenance/source_formatting_v1.json. Its Python AST is
unchanged; the formatted copy has not been executed. Historical build receipts
still pin the original producer. Scripts need path/source configuration before
use elsewhere. This is NOT a portable one-command rebuild.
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
