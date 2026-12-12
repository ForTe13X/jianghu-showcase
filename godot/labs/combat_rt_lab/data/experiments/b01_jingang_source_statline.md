# Detached Jin'gang source statline candidate

This case exercises source-field mapping only. It uses an open 3×3 RT board and is not the legacy arena, a world battle, or a complete Jin'gang boss matchup.

| Legacy source | Source value / unit | Detached RT candidate | Conversion / status |
|---|---:|---:|---|
| `pareto_boss_elemental` boss HP | 280 HP | `hp=hp_max=280` | Identity; source encounter value |
| boss `inner` | 20 Qi | `qi=qi_max=20` | Identity; source actor stat |
| boss attack / defense | 18 / 16 stat points | 3 / 3 RT points | `floor(value / 5)`; accepted B01 fixed-median stat projection |
| boss evasion / speed | 4 / 10 stat points | 4 / 10 RT points | Identity; action cycle uses the selected `14 / source_speed` ratio |
| source encounter `qi_regen` | 4 Qi per legacy turn | `qi_regen_per_legacy_turn=4` | Identity amount; owner-selected 30 RT ticks per legacy turn; detached candidate only |
| boss poise | No source field | 35 / 35 RT points | Owner-approved detached tuning value; not a world stat |
| `boss_jingang` loadout | One `skill.blade.pudao_kan` slot | Two `rt.skill.world_candidate_pudao_kan` instances | Owner-approved two copies per unique source skill |
| `boss_jingang` stance | `kill` | No stance-specific RT override; retain the detached actor's existing `npc` control policy | The RT actor does not serialize a stance field. The real legacy `ActionExecutor` scans the Pudaokan source slot and adds no kill-stance hidden or fallback row, including when an exit exists. RT's prepared-card/NPC targeting and basic/move fallback are a candidate policy, not legacy action-selection parity. |
| `pudao_kan` | 90 power, Qi 4, cooldown 1, range 1, physical | damage 18, Qi 4, one actor action window, cell range 1, physical | Existing B01 candidate mappings |
| `jingang_bufang` status | Thunder resistance `-10000 bp`; flat reduction 10; toughness threshold/gain/decay 100/40/15 | Same source status ID, resistance, reduction and `control_toughness_profile` | Static reduction/resistance plus candidate meter: +40 after a successful root/stun chance, resist below 100, accept/reset at threshold, decay 15 per 30 RT ticks |

The detached player profile also pins Chen Yu's source encounter `qi_regen=6`; the exact world player/rival preflight pins `EncounterSetup.units[].qi_regen` values 6 and 5. Source-turn Qi and toughness effects apply at positive multiples of the selected 30 RT-tick interval, before draft opening and combat actions. Regeneration caps at the actor and ruleset Qi limits. The cadence is a starting candidate interpretation, not an equivalence or balance result.

Remaining gates:

- The legacy source arena topology: portal endpoints and inner-wall geometry. The owner chose to keep B01 topology blocked until those source details are supplied and reviewed.
- Timing, poise impact, and balance remain candidate-only. This profile does not authorize B01 world entry or B02.
