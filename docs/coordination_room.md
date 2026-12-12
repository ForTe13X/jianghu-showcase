# Jianghu Coordination Room

`tools/coordination_room.py` is the machine-readable lease and broadcast surface for parallel Codex sessions.
It is operational coordination state, not game state and not evidence of product or Human Acceptance gates.

## Invariants

1. One owner has at most one active lease, carrying exactly one role and one objective.
2. A lease claims its full resource bundle atomically; one conflict rejects the whole request.
3. `path` and `contract` claims conflict across ancestor/descendant paths. Other kinds conflict on exact kind/name.
4. Renew, release, status, and lease-scoped broadcast require the unlisted lease token.
5. TTL expiry and coordinator revocation are evented lease transfers, never silent reuse.
6. Every accepted mutation, rejected claim, and broadcast receives one monotonically increasing event sequence.
7. Baseline SHA/tree travel as a pair; branch/worktree/PR metadata must match resources in the same atomic bundle.

The room is cooperative, not a security sandbox. A process that ignores it can still write files; repository gates,
isolated worktrees, Git ownership, and review remain authoritative.

## Storage and discovery

Without `--db`, the CLI asks Git for its absolute common directory and uses:

```text
<git-common-dir>/codex/coordination_room.sqlite3
```

All linked worktrees share that database. Nothing under this path is committed. For tests or isolated experiments,
pass `--db <absolute.sqlite3>`.

## Lifecycle

Initialize or inspect the room:

```powershell
python tools/coordination_room.py --pretty init
python tools/coordination_room.py --pretty state --recent-events 30
```

Claim all resources for one bounded session in one transaction:

```powershell
python tools/coordination_room.py --pretty claim `
  --owner 019fed9f-31b0-7d21-9ed6-e462d9b71034 `
  --role "runtime implementer" `
  --objective "repair exact Qinghe recovery seam" `
  --resource path:godot/labs/skeleton_lab/screens/world_screen.gd `
  --resource contract:godot/labs/skeleton_lab/CONTRACT.md `
  --resource full_gut:local `
  --resource worktree:%USERPROFILE%\Documents\Codex\jianghu-recovery `
  --baseline-sha 0123456789abcdef0123456789abcdef01234567 `
  --baseline-tree 89abcdef0123456789abcdef0123456789abcdef `
  --branch codex/qinghe-recovery-1 `
  --ttl-seconds 14400
```

Successful JSON contains `lease_id` and a one-time-visible authorization `token`. Keep both in the session baton.
Query results never expose that token. The optional `handoff_token` is different: it is a non-authorizing,
queryable correlation/baton label returned by claim and state output and included in the `lease_claimed` event.
Callers must never put a secret in it.

Update status, broadcast, renew, then release:

```powershell
python tools/coordination_room.py status --lease-id <id> --token <token> --status blocked --note "waiting for contract"
python tools/coordination_room.py broadcast --actor <owner> --lease-id <id> --token <token> --level blocker --message "contract owner required"
python tools/coordination_room.py renew --lease-id <id> --token <token> --ttl-seconds 14400
python tools/coordination_room.py release --lease-id <id> --token <token> --reason "handoff consumed"
```

Only the coordinator uses forced revocation, after verifying the old writer has stopped and its worktree/diff is
sealed:

```powershell
python tools/coordination_room.py revoke --lease-id <id> --actor root-coordinator --reason "exclusive lease transfer"
```

## Resource kinds

| Kind | Example | Conflict rule |
|---|---|---|
| `path` | `path:godot/labs/skeleton_lab/screens` | repo-relative ancestor/descendant |
| `contract` | `contract:godot/labs/skeleton_lab/CONTRACT.md` | same path space as `path` |
| `branch`, `worktree`, `pr`, `git_ref` | `pr:27` | exact kind/name; worktree paths must be absolute |
| `git_integration` | `git_integration:main` | exact kind/name |
| `framebuffer`, `capture`, `recorder` | `framebuffer:local` | exact kind/name |
| `godot_import_cache`, `full_gut` | `full_gut:local` | exact kind/name |
| `production_save_profile` | `production_save_profile:local` | exact kind/name |
| `audio`, `tts` | `tts:local` | exact kind/name |

Use stable names such as `local` or an explicit host ID. Unknown resource kinds are rejected so spelling mistakes
cannot create a second namespace that silently bypasses a lease.

## Exit codes

| Code | Meaning |
|---:|---|
| 0 | accepted |
| 2 | invalid input/usage |
| 3 | owner or resource conflict |
| 4 | lease not found |
| 5 | token/owner authorization failure |
| 6 | invalid lease state or room schema |
| 7 | database, filesystem, setup, or unexpected runtime failure |

All successful command results are one JSON object on stdout. All command failures, including missing arguments,
unknown commands, invalid choices, and invalid integer values, are one JSON object on stderr; they use
`{"ok":false,"error":"invalid_input",...}` and exit `2` for invalid CLI usage. No argparse usage text accompanies
these failures. Argparse always receives the original argv unchanged, including its long-option abbreviation
semantics. If that argv contains any non-empty prefix spelling from `--t` through exact `--token`, in separate or
joined `=VALUE` form, every root or subcommand parse failure uses the stable message `invalid command input`
instead of rendering command-line values. Detection is deliberately conservative for a prefix that is ambiguous,
misplaced, or appears after `--`, because argparse diagnostics can still render the following credential-shaped
value. Longer names such as `--tokenize` and unrelated options are not classified as token spellings. This
prevents complete credentials and copied prefixes or suffixes from entering diagnostics while preserving
argparse's missing-value, option-looking-value, joined-value, repeated-option, and last-value-wins semantics.
Commands without a token-prefix spelling retain normal argparse diagnostics, so ordinary resource and
`handoff_token` data are not hidden. `handoff_token` remains verbatim coordination data in successful claim,
state, and event output and in ordinary non-sensitive error diagnostics; it is not a credential and must not be
used as one. `--help` is the sole text-output exception: it prints conventional help to stdout and exits `0`
without echoing argv values.

JSON command results are fully serialized before one stream write and escape non-ASCII characters with standard
JSON `\uXXXX` sequences (non-BMP characters use a surrogate pair). The emitted bytes are therefore ASCII-safe
under UTF-8, GBK, and other ASCII-compatible text encodings, while JSON decoding recovers the original Unicode
values stored in the room. This prevents a locale encoding error from partially writing a committed claim or
hiding its one-time token. A genuinely closed or broken pipe still cannot acknowledge delivery; the room does not
claim a remote acknowledgement protocol, so callers must keep the output stream open through command completion.

Runtime failures use the same single-object stderr envelope and exit `7`. Stable error categories are
`database_error`, `filesystem_error`, `setup_error`, and `internal_error`. Their messages deliberately omit raw
exception text, database paths, command arguments, and tokens; inspect the local environment separately when
diagnosing them. Process-control exceptions such as `KeyboardInterrupt` and `SystemExit` are not converted into
runtime errors.

A rejected claim includes the current owner, role, objective, lease ID, status, expiry, and overlapping resource,
so callers can stop or choose a genuinely disjoint batch.
