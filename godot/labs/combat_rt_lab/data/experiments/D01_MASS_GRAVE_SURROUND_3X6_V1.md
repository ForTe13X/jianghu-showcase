# D01 Mass Grave 3×6 visual-surround trial

Launch `res://labs/combat_rt_lab/demo/rt_d01_mass_grave_surround_3x6_detached.tscn`
directly for a detached 1v2 comparison with the wide playable experiment.
This bundle is source-independent trial content. It does not call Main or the
world-backed D01 candidate factory, write a save, settle the encounter, grant
loot, or authorize world Start/Resume.

The playable board copies the approved schema-2 D01 projection exactly:

```text
...  player zone north
...  Chen Yu at (1,1)
#.#  west/east grave markers; center portal at (1,2)→(1,3)
...  enemy zone south
...  robbers at (0,4) and (2,4)
...
```

The only change explored by this variant is presentation scale: the existing
provenance-tracked Mass Grave wilderness image fills the nonplayable scene
backdrop, and an opt-in board style may draw richer terrain and actors within
these same cells. The backdrop is decoration. It does not define occupancy,
collision, cover, move cost, range, or additional exits. The copied D01 trial
cards, timing, Qi cadence and poise remain unvalidated combat tunings.

`test_rt_d01_mass_grave_surround_trial.gd` compares this bundle to the approved
projection and authored arena and verifies that the directly launchable scene
points only at this detached bundle. Compare its native Godot screenshots with
the 12×8 detached playable expansion before choosing a direction.
