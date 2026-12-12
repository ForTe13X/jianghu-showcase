# Active documentation cleanup — review

Scope: owner request to prune stale charter, contracts and constraints, following the realtime-default decision.
Parent revision: `ec27d37ed88518d9ef5750168f263b999a86cf15` (PR #137).

## Change

Rewrite active Charter, agent entries, session protocol, roadmap, backlog, execution entry and verification manual. Give the legacy combat/world modules short scoped SPEC/CONTRACT/instructions. Add a source-reviewed RT contract using implemented names/signatures, not proposed APIs from the earlier bundle. Update the current status and ADR-0020 scope.

`PROJECT_CHARTER.md`: 34 lines. `CLAUDE.md`: 9 lines, referring to shared AGENTS policy.
`docs/BACKLOG.md` and `docs/EXEC_PLAN.md`: 673,560 bytes before, 2,531 bytes after (UTF-8); complete originals remain in the parent commit.

Remove active calendar freezes, fixed map/build quotas, scene exclusivity, universal file/line budgets, backlog-only task authorization and blanket cross-module edit bans. Preserve scoped compatibility, reducer/RNG authority, save/settlement safety, provenance and honest evidence.

## Preserved exact references

Git tree entries reuse these original blobs unchanged:

| New reference path | Original blob |
|---|---|
| `godot/labs/combat_lab/LEGACY_CONTRACT_REFERENCE.md` | `adf1475e171d81ee6c2bdf43ea747388a7f66dc3` |
| `godot/labs/skeleton_lab/LEGACY_CONTRACT_REFERENCE.md` | `225f3986cccee17f5e0cbd7e6e8f8c7fb7b2dea2` |
| `docs/design/COMBAT_DESIGN_LEGACY_REFERENCE.md` | `9fde8b47d8d96390d03ff385ec89bc33f4d93c4c` |

The historical index points to immutable originals for removed planning text and old section anchors. No runtime, assets, project settings, user saves, executable tests, checkers, hooks or standalone snapshot are changed by this follow-up.

## Verification actually executed

A temporary Python review of the documentation overlay passed 8 checks: Markdown-only scope; new relative link targets; single shared instruction entry; scoped rather than blanket bans; retained legacy references; actual RT API names; no copied execution transcripts; and no invented runtime promotion.
New link targets were checked against the overlay, retained blob paths and source paths confirmed through GitHub reads. This is not a full-repository historical-fragment/link crawl.
Seven root-document Git blob hashes from the constructed remote tree matched the locally reviewed text.
The temporary review script is not a new repository gate or dependency.

## Not run / unchanged status

Full repository `check_docs.py`, other repository checker suites, Godot compile/import, launch smoke, GUT, ordinary input and human acceptance: **NOT_RUN in this environment**. Only a changed-file documentation overlay was available locally; no Godot executable or full checkout was available.
The prior launch change's static results remain in `verification.json` with their original scope. They are not reissued as this cleanup's runtime result.
PR #137 remains a runtime candidate needing its engine/input verification. The cleanup does not authorize automatic merge or claim all world battles migrated.
