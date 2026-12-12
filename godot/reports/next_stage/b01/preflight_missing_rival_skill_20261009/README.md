# B01 missing rival skill preflight — 2026-10-09

The focused regression removes the authored rival `skill.blade.pudao_kan` definition from a copied legacy library, then runs the real Qinghe duel through `WorldSparringPreflightService.inspect_duel` and the preflight view. It verifies the named blocker, disabled Start, unavailable candidate deck summary, absence of a demo-skill fallback, and unchanged source world and encounter setup hashes.

Godot 4.6.2 / GUT 9.6.0 passed `test_world_sparring_preflight_view.gd`: **4 tests, 45 assertions, 0 failures**. The [GUT log](gut.log) came from an isolated tracked `b11a4ab` copy with only the changed test file overlaid. The isolated test file and this worktree's test file had the same SHA-256: `85db5d0bcb6e212cc09e56e9cd4821e06063dbe1a67aed1b04f0c83bdc6dab05`. The focused `check_rng.py` scan found no violations, and `git diff --check` passed.

This is negative preflight evidence only. It does not make the experiment-only skill or deck production content, exercise world battle/save/settlement, or resolve authoritative cell portal endpoints and interior walls.
