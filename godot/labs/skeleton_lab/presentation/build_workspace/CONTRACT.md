# Paused build workspace presentation v1

This native 640×360 modal renders parent-provided equipment/martial projections. It owns local navigation, names, detached selection drafts, scroll/focus and dialogs. It has no inventory, reducer, storage, battle, RNG, clock or learning dependency. The host pauses exploration and remains the sole lifecycle/input owner above this view.

## Composition and lifecycle

Instantiate `build_workspace.tscn`, call `configure(WorkspaceDTO)`, then mount below the current World/Town/Field host. `BuildWorkspaceView` composes normal Godot Controls/Containers, local signals and scrollable details. No autoload or global bus is created. The root host gives an immutable session identity and bindings; recreation may use `capture_session` / `restore_session`. `close_local` emits `closed`; the host removes the modal and resumes its paused surface. This view does not resume time or save on exit.

Public methods:

| Method | Meaning |
| --- | --- |
| `configure(dto:Dictionary)` | Validate the closed grammar, deep-copy projection and initial applied selection. Invalid input renders unavailable and disables intents. |
| `update_projection(dto:Dictionary)` | Accept same-session facts; retain local draft, name, navigation and focus; invalidate old preview. |
| `receive_preview(response:Dictionary)` | Accept only the latest matching session/request/revision/base/content response. A valid response supplies the resolved selection, including domain-assigned card occurrences. |
| `receive_commit_result(result:Dictionary)` | Accept only matching pending session/request/revision. Success promotes the returned projection; failure keeps draft/name/dialog/focus/scroll. |
| `request_preview(edit:Variant = null)` | Emit a read-only preview intent for current selection and optional add/remove edit. |
| `get_draft_selection() -> Dictionary` | Return a deep copy; observational only. |
| `capture_session() -> Dictionary` | Capture local selection/name/navigation/scroll/focus/revision, including an open detail's `scroll_anchors.detail`. This is not a save or canonical game payload. |
| `restore_session(session:Dictionary)` | Restore a same-session structurally valid local selection, invalidate preview and restore focus after layout. |
| `is_dirty() -> bool` | Selection differs from applied or local name differs from its selected saved template. |
| `is_modal_open() -> bool` | Visible, mounted and not queued for deletion. |
| `focus_key() -> String` | Stable local UI key, never a persistent ID allocation. |
| `handle_modal_input(event:InputEvent) -> bool` | Consume modal controller/mapped input once; host must respect viewport handled state. |
| `reset_input_latches()` | Clear local button/axis edge latches on host focus loss/recovery; retain draft, dialogs and pending command. |
| `close_local()` | Clear held local input/reorder state and emit `closed`. |

The host calls `reset_input_latches()` on OS focus loss and recovery. This retires local button/axis edges without changing the draft, open dialog or pending command.

The view's `_input` also delegates while open and the viewport event is unhandled. A host forwarding manually must honor handled state and its higher-priority save/exit hold. Do not forward the same event through both owners after it is handled.

Signals `preview_requested`, `profile_save_requested`, `profile_apply_requested`, `profile_delete_requested`, `learning_requested`, `meridian_unlock_requested` each carry one detached Dictionary. `closed()` has no arguments. No signal carries stats, damage, prices, deltas, learned flags, inventory/martial children or save candidates.

## Exact projection grammar and IDs

`build_workspace_dto.gd` defines the exact closed field/type grammar for Workspace, Selection, Preview and Commit. Each object rejects missing/unknown fields, non-integer numeric facts, duplicate row identities and ambiguous card occurrence IDs. Ready workspaces require the sixteen canonical slot IDs and sixteen applied equipment references. Meridian edges must name projected nodes. This is presentation admission, not domain authorization.

Workspace v1 fields are `schema_version,session_id,base_binding,content_binding,mode,actor,slot_rows,instance_rows,stack_rows,mindlaw_rows,meridian,technique_rows,profile_rows,applied_profile_id,applied_selection,applied_matches_saved,actions`.

Selection fields are `equipment_by_slot,main_mindlaw_id,sub_mindlaw_id,meridian_node_ids,deck_id,cards`. Card fields are `occurrence_id,technique_id,target_option_id,condition_option_ids`. `technique_id` is the source skill ID, not an RT alias. Equipment/profile/deck IDs are supplied by the domain; same-name equipment remains separate instances. No ID, seed or occurrence allocator lives here.

`CommitResult` includes required `profile_id:String`, explicitly the saved/applied ID from the domain receipt, empty for unrelated/failure results. This is the agreed revision following interface note v1. Save-new takes its stable profile/deck identity from that result and its returned profile row. Save does not mark it applied. Apply takes the actual `applied_selection/applied_profile_id` returned by the owning domain. A failed/no-storage result cannot change applied facts. Duplicate and out-of-request results are ignored.

Modes are `ready,legacy_read_only,pending_read_only,terminal_read_only,unavailable`; only ready permits mutation intents. Capability/reason rows are rendered from the parent and checked before intent emission. The owning domain revalidates all capabilities, quotes and selected IDs.

Intent common header is exactly `schema_version:1,session_id,request_id,draft_revision,base_binding,content_binding`. Additions:

| Signal | Additional fields |
| --- | --- |
| preview | `profile_id,selection,edit` |
| save | `profile_id,name,selection` |
| apply | `profile_id,selection` |
| delete | `profile_id` |
| learn | `source_action_id,quote_binding` |
| meridian unlock | `node_id,quote_binding` |

`edit` is null, `{kind:"add_card",technique_id,target_option_id,condition_option_ids}` or `{kind:"remove_card",occurrence_id}`. Pure domain preview allocates a new occurrence and returns the resolved selection. UI reorder moves existing card objects without rewriting identities. Source-provided target/condition option IDs are the only choices. Selection changes are held while a preview is outstanding so an asynchronous add cannot be replaced by another unallocated add.

## Actual workspace surfaces

- Equipment: all sixteen populated/empty slot positions; exact owned instance grid; slot/category/manual filters; visible selected name/variant/distinguishing label; current→draft comparison; affix/source/requirement inspection; unique set-part thresholds from parent preview; unequip draft action. Equipped costume layers are not claimed: the paperdoll reuses the existing real Chen Yu sprite.
- Martial: named templates with separate new/load/delete/save/apply; primary/secondary mindlaw choices; real projected meridian fork/quotes; learned/source techniques; ordered editable cards; source target/condition options; domain-assigned add/remove occurrences. Framed source context exposes the focused mindlaw's effects/requirements/budgets, the focused node's effects/prerequisites/costs and the focused technique/card's supplied parameters and options without opening a dialog. Empty source rows stay empty or receive an explicit absence label; the view does not fabricate mechanics to fill a panel.
- Character: the existing Chen Yu sprite, current effective stats, derived comparison, draft roles/meridian/card count and supplied preview effects in separate framed sections. Y opens the complete projected stat/effect text. No duplicate arithmetic or claimed unsupported effect implementation.
- Controller: D-pad/spatial focus, A selection, B back/discard prompt, X save, Y detail/card pickup, shoulders page, triggers category/subpage, left stick threshold navigation. Card pickup accepts/cancels without applying a build. Name dialog supports keyboard/IME and a small controller word palette. Physical controller feel is separate evidence.

Mindlaw configuration has explicit `mindlaw:clear` and `mindlaw:swap` controls alongside the existing main/sub selectors. Clear empties only the selected draft role (both empty main and empty sub are admitted by the existing rules). Swap exchanges the complete role values, including an empty role. Choosing a learned law already in the opposite role performs that exchange in one local edit; choosing the assigned law is a no-op. Both destination role capabilities and the normal editable/pending guards must pass before an exchange. These operations emit only the ordinary selection preview, never learning or persistence intents.

Choosing a learned meridian branch replaces selected, known nodes in its same nonempty exclusive group; choosing it again deselects it. Other groups and unknown node references remain for parent validation rather than being silently repaired. Graph roots remain display/study targets and never enter the selected branches. A local switch cannot authorize an invalid parent preview or bypass actual graph acquisition.

Y inspects the focused mindlaw, technique or manual row, including mindlaw role controls, rather than a stale equipment selection. Details initially focus `detail:read`: up/down scrolls the local text viewport, A focuses its first operation (or Back) without executing it, and B closes. Variable operations remain inside the same scroll. Name/discard focus and the deferred navigation generation guards retain their existing behavior. Effect capability tokens are displayed as Chinese availability terms, not as a claim that a conditional effect is currently active. Meridian study acquires the graph manual; the view does not invent per-node training history.

Moving focus updates only local source inspection. It does not stage a selection or emit preview/learn/save/apply intents. During card pickup, the inspected card and the picked reorder identity are separate: browsing another card cannot change which occurrence directional input moves. Existing semantic focus keys and public DTO/intent grammar are preserved.

Technique context and the matching ordered-card inspector show compact supplied costs, range, shield or explicitly labelled damage before defence, effective source-speed phases and bounded accepted draft changes/effect descriptions. They omit the source-step-frequency and authored-before-speed breakdown from normal inspection. When supplied source tick rates are positive, phase seconds are approximate display formatting of the supplied current ticks or preview before/after ticks at their respective supplied rates; absent/nonpositive rates keep the supplied tick unit and never assume60Hz. The qualifier is current source speed without burst. Technique Y and card A details retain every supplied current raw parameter, source effect/condition/budget and full accepted comparison; card Y remains reorder.

All preview summaries, set thresholds and complete comparison details use the existing admitted `valid` response correlation: current session, draft revision, base/content bindings and resolved selection, with no replacement preview pending. Invalid/stale responses, projection updates and local restoration cannot leave an old comparison visible. Supplied `before`, `after` and `delta` values are displayed without recomputation; current Workspace rows remain unchanged. Bounded equipment/profile comparisons prioritize nonzero changes of both signs and disclose omitted change counts. Equipment Y and profile/character Y expose the complete supplied attribute changes. No-change labels refer only to an accepted current preview. Rendering a comparison does not commit or authorize a build.

A on an ordered card opens the existing controller-readable detail with its accepted technique comparison, current source parameters/effects and selected target/conditions before the option actions. Directional reading and A-to-first-action focus retain their normal semantics; opening/reading/back does not edit the occurrence or emit an intent. Y remains card pickup/reorder.

## Native geometry and art

Logical canvas 640×360; safe frame 620×344 at (10,8). Header24, command24, legend14 and three2px gaps leave276px body. Paperdoll left236, gutter8 and inventory right376. Each slot32px, eight rows plus seven2px gaps=270px; 2px panel content margin gives274px. Instance icons remain32px inside36px cells, eight columns with3px separation and a116px scroll viewport above the framed comparison. Martial content has a24px subpage row and4px gap: profile/mindlaw/technique catalogue206 with expandable context; the mindlaw column uses28px role selectors, two92×24px local-operation buttons and its116px list viewport; meridian graph270 with expandable context; deck catalogue164, order228 and expandable card context, separated by8px gutters. The ordered grid has two columns and a154px scroll viewport. Character identity is166px with an8px gutter to the framed stats/comparison/source sections. Details are a504×276 dialog at(68,42), with a24px reading control,168px scroll and all variable actions inside that scroll. Panels/focus use code-native lacquer/brass/jade rectangles and brass section rules; raster icons are never stretched. The full-build concept is reference-only and supplies no runtime pixels. These are authored geometry constraints; native640/1280 layout and visual acceptance still require the Root-controlled engine evidence on the resulting source.

Profile and character fact columns fill their scroll viewport horizontally so supplied text wraps at the available panel width. They do not truncate or substitute values to conceal layout failures.

Fusion Pixel lacks the U+2212 mathematical minus glyph. Read-only label/button/detail/tooltip strings display it as ASCII `-` through the shared rendering boundary, including later label updates. DTOs, catalogs, numeric facts, hashes and editable name strings retain their original bytes; this is not canonical text normalization or a new font asset.

The independent original PixelLab pixel-tools pack lives at `res://assets/build_workspace_v1/`, including its source/hash/identity manifest and provenance. Repeated motifs/palette variants are intentional and never presented as unique illustrations for every item. Concepts remain reference images and are not runtime pixels. The manifest keys are the only icon identities: unknown keys return no guessed icon. Nearest filtering and native32px bounds are enforced. Source PNG hashes are checked when original PNGs are available; exported imported-texture remaps retain the manifest receipt and32px dimensions.

## Verification ownership

`test_build_workspace_view.gd` and `test_build_workspace_navigation.gd` use closed synthetic DTO fixtures, detached signals and a640px SubViewport. They cover source nonmutation, stale correlation, domain card identity, save/apply separation, failure retention, readonly modes, spatial navigation, edge de-duplication, reorder, modal focus, scroll restoration, contextual details, controller text reading, focus-only inspection and preservation of the picked card identity while another card is inspected, plus layout bounds. The technique comparison regression covers persistent/Y/card rendering, invalidation, unchanged applied facts and nondegenerate profile/character fact widths. Further regressions use the retained boot-affix DTO's negative effect text through persistent context/details without rewriting input and read complete card-local facts with controller input while preserving identity/order/intents. These are presentation checks, not actual acquisition, disk CAS, world battle, physical input or human playtests. Root owns serial engine execution and reports actual results on a pinned candidate. Newly authored checks are not PASS until that execution completes.

The full-build UI additions exercise actual Control focus and synthetic controller accept events for clear-main/sub, explicit and opposite-role swaps, assigned-law no-op, exclusive-branch switching/deselection, and complete detail access. Guard cases retain destination capabilities, pending/readonly refusal and unknown-node parent rejection. Summary cases expose both signed tradeoffs and overflow, hide stale costs, format supplied60Hz phases with an absent-rate fallback and retain raw technical facts in technique/card details. Original case bodies remain in place; these checks do not replace ordinary acquisition or native visual evidence.
