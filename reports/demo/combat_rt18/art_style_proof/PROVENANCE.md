# RT-18 Causeway preview: scoped PixelLab provenance

This register covers the opt-in front-door PR. The [runtime PNG SHA-256 manifest](runtime_png_sha256.json) enumerates all 235 PNGs copied into the lab assets for this branch. Each hash identifies submitted bytes; it does not establish ownership or approve a public release. The separate [rights gate](../ART_RIGHTS_GATE.md) remains open.

## Source anchors

| Runtime source | PixelLab job or drawing ID | PR evidence |
| --- | --- | --- |
| Causeway stone floor base | f25eaf0c-ba60-4b56-9f58-346dec7f4b0a | [runtime assets](../../../../godot/labs/combat_rt_lab/assets/rt18_causeway/) and hash manifest |
| Accepted hero east static source | bc6ade9b-6da3-4b89-96c5-51f8afac55e3 | [runtime hero](../../../../godot/labs/combat_rt_lab/assets/rt18_causeway/hero_east_v2_48.png) |
| Accepted bridge guard west static source | f086819a-98f4-47f6-868b-9779cfd702e4 | [runtime guard](../../../../godot/labs/combat_rt_lab/assets/rt18_causeway/guard_west_v2_48.png) |
| Guard west connected thrust | 76deba0b-4f7e-4d1b-a495-81a57254cd27 | [source frames and recipe](guard_attack_trial/v3_connected_thrust/README.md), [runtime copy](../../../../godot/labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/README.md) |
| Hero east piercing bolt | 90942606-54ec-43fc-9867-ad0bb434c4fe | [source frames and recipe](hero_piercing_bolt_stage/east_v5/recipe.json), [runtime copy](../../../../godot/labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/README.md) |
| Hero east sweeping cut | f056d9f0-1966-4937-b7ed-07d49913542b | [source manifest and layers](hero_sweeping_cut_stage/candidate_v4/manifest.json), [runtime copy](../../../../godot/labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/README.md) |

The retained three action stages hold their native 48×48 exports, recipes or manifests, contact sheets, and layer data. Their runtime PNGs are byte-identical copies of those source frames. The battle canvas samples them from canonical action phase and facing; these pictures do not set hit timing, collision, resource spending, or RNG. The accepted action-foot pivot is (24,44).

The walk-source frames come from PixelLab's walking-4-frames template for hero a3ce6125-6124-4905-bd62-6a44986af45f (group 21affc37-77f5-450d-93bc-1c1e887bb2fa) and guard 721c66de-a39c-4571-a51f-431ae9c82e77 (group ddb6915f-b073-4f45-ad32-b0bd86121da3). The PR includes only the runtime frames needed by the demo. Other terrain and static-direction source archives remain in the local art stage, outside this focused PR. The manifest makes the submitted pixels auditable, while the account/input authorization and project rights decision remain pending.
