# B01 world-rival detached duel recheck

Godot 4.6.2 / GUT 9.6.0 passed the focused `test_world_sparring_duel_playtest.gd` selection: 13/13 tests and 1,492 assertions. The [report](report.json) pins the test, the B01 world-duel candidate content, and the relevant RT loader, factory, deck, action and hit rules. The [GUT log](gut.log) preserves the run output.

The test verifies the exact source pair's candidate setup: four Chen Yu source slots and two rival slots, two instances per source skill (8/4 cards), 30 RT ticks per mapped source turn, and Qi regeneration of 6/5. At tick 30 both actors regenerate Qi without advancing an RNG cursor.

The test also runs ten fixed-seed automatic-policy duels for each player build. The baseline build loses all ten; the control build wins seven and loses three. Treat these as candidate diagnostics. They do not measure human play or establish a balance target.

No world battle, persistent save, settlement, reward, or visual capture ran in this test. The arena geometry remains a provisional detached candidate; authoritative portal endpoints and inner-wall geometry are still needed before B01 world entry or B02 can open.
