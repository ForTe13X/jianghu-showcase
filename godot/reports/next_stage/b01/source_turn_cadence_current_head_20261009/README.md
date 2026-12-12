# B01 source-turn cadence recheck — current HEAD

The owner-selected candidate uses 30 RT ticks for both source-turn Qi regeneration and Jin'gang control-toughness decay. At each boundary, Chen Yu regenerates 6 Qi, the Jin'gang source-statline candidate regenerates 4 Qi, and its toughness meter decays by 15. These values remain detached tuning.

Godot 4.6.2 / GUT 9.6.0 passed `test_rt_b01_jingang_source_statline.gd` on commit `ec4ad00`: 5/5 tests, 144 assertions, 0 failures. The [report](report.json) records the source hashes and runner details; [gut.log](gut.log) preserves console output.

The Godot MCP Pro headless-script attempt timed out after 120 seconds without returning test output. The pass above came from the installed Godot console binary against a clean tracked archive of HEAD. A fresh-cache import exited 0 after initial missing-cache diagnostics; the focused test run completed without error diagnostics.

This is candidate regression evidence only. It does not establish legacy timing equivalence, balance, production world entry, settlement or rewards. Authoritative alley portal endpoints and interior-wall geometry remain unresolved, so B01 world entry and B02 stay closed.
