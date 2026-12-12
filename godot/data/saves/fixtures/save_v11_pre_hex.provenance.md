# Authentic pre-hex v11 fixtures

These files are exact slot bytes emitted by the frozen pre-hex Godot 4.6.2 writer on 2026-10-14. They were not reconstructed with the new v12 validator or edited to contain an active battle.

The isolated old project was `E:/Jianghu/validation/world_battle_scale_revamp_20261013/project/godot`. The E-only driver `E:/Jianghu/validation/qinghe_hex19_20261014/generate_prehex_v11_fixture.gd` first required SaveManager 11 and exact SHA256 matches for its actual SaveManager, GameState and Main source. It then called old Main's new-game/save/begin APIs. The serial invocation exited 0 and printed `PREHEX_V11_FIXTURES_OK`; its log is `E:/Jianghu/validation/qinghe_hex19_20261014/old_writer_fixture_01.log`. Exact generation output, source hashes and checkpoint pins are retained in `save_v11_pre_hex.provenance.json` and the E evidence directory.

| Fixture | Construction | File SHA256 | StateHash |
|---|---|---|---|
| `save_v11_pre_hex_new_game43.json` | Old Main `_on_new_game_requested`, with injected run seed 43; old writer's actual save and cold read | `747f24486e12c58b6e285c303dbb8e80f4aad32fed974fe9ab5383d32a4a5830` | `88dab0cb0277743cb94369970c5299ccdeb45330b66bfbd760da57ab7dc79967` |
| `save_v11_pre_hex_d01_active4.json` | Initialized old-world Mass Grave preplacement through Reducer, old SaveManager save, old Main adopt and `_begin_rt_ordinary_pending`; actual source-backed opening and saved active4 | `1f9eca058e83b1356526075ee8bbbb2e2546900fe05aad733f9abd6d7996842c` | `d3368f45af19ae1c7eb8b5f33d74c04011ed4ccbc51c54b8b25e4026a66dcd30` |

Both snapshots retain seven historical tiles and no explicit topology/region keys. The pending fixture uses `d01_mass_grave_source_v2`, battle `rt.battle.d01_mass_grave_000001`, checkpoint sequence 0 and world revision `198475431777e96480e04d0f034c11fc0913574b5f0e0603ca63a5d2b4c6b10f`. The complete checkpoint payload's SHA256 is `b44fc8520d72d03eff0bb712124b92559db8d8bd291a17afe8caca8c55d108db`.

The pending fixture's location is initialization, with no paid journey claimed. The opening is an authentic old-writer source/begin/checkpoint artifact; it does not establish terminal gameplay, player input, battle balance or visual acceptance. Separate synthetic structural records in the hex-state unit suite remain explicitly synthetic and are not substitutes for these fixtures.
