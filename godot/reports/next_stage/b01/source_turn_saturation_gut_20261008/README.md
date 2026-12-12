# B01 source-turn saturation regression

This focused GUT run covers the owner-selected 30 RT tick cadence for source-turn Qi regeneration and Jin'gang control-toughness decay. It adds boundary coverage to the detached candidate tests without changing production rules or world entry.

At the tick-30 boundary, the test places Chen Yu two Qi below the effective cap, Jin'gang one Qi below the effective cap, and the toughness meter at 5. It verifies Qi reaches but does not exceed the actor/ruleset caps, toughness reaches zero without underflow, the event retains the configured 15-point decay, and no actor RNG cursor moves.

**PASS:** Godot 4.6.2 / GUT 9.6.0, 5 tests, 144 assertions, 0 failures, 0 pending. The focused run used the Godot MCP connected runtime scene [test_runner.tscn](test_runner.tscn). The [GUT result](gut_report.json) records the per-test assertions.

**LIMITS:** Detached candidate regression only. It does not establish legacy timing equivalence, balance, or world battle readiness. B01 world entry and B02 remain blocked on authoritative portal endpoints and inner-wall geometry.
