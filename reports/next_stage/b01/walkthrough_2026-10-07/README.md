# Jianghu next-stage walkthrough

The [Archived walkthrough video](../../../ARCHIVED_GENERATED_MEDIA.md#media-054d9ed0644e6502) is a 6 minute 22 second narrated and subtitled review of the Qinghe Bamboo Pass route and detached B01 duel candidate. It contains 24 chapters at 1280×720 and 30 fps, with H.264 video, AAC audio, English Edge-TTS narration, and burned-in captions. Its Bamboo Pass views are a montage of saved captures.

The [Archived live-route walkthrough](../../../ARCHIVED_GENERATED_MEDIA.md#media-f613358689b7c426) keeps the same narration, captions, and full 24-chapter timeline. Its opening 73.9 seconds show a continuous 30 fps Godot viewport capture walking all nine Bamboo Pass routes; the remaining B01 review is still a montage of saved captures. `build_live_route_hybrid.py` assembles this version from the recorded Godot viewport frames and the source walkthrough audio.

The [Archived continuous B01 addendum](../../../ARCHIVED_GENERATED_MEDIA.md#media-b9ae7977cc2b114b) adds about 3 minutes of continuous Godot in-game viewport footage, Edge-TTS narration, and burned-in English captions. It records one speed-11 Leiyin control trace, followed by three speed-14 baseline attempts with separate explicit seeds; two baseline attempts reached terminal results and restarted. The [Archived extended walkthrough](../../../ARCHIVED_GENERATED_MEDIA.md#media-ee38e9d7d036d44e) appends that chapter to the 6 minute 22 second live-route walkthrough, for a total of about 9 minutes 22 seconds. The [full SRT](jianghu_next_stage_walkthrough_2026-10-07_live_route_continuous_b01.srt) includes the addendum narration transcript.

Sidecar captions are available as [SRT](subtitles_en.srt) and [ASS](subtitles_en.ass); the live-route version has matching sidecars. The [evidence manifest](evidence_manifest.json) records video and caption hashes, source capture hashes, report hashes, selected candidate policies, voice settings, chapter timings, and known limits. `build_walkthrough.py` contains the montage assembly recipe; `build_continuous_b01_addendum.py` records the continuous B01 capture and extended-video assembly.

## Chapters

1. Qinghe route preview, Bamboo Pass, route readability, encounter density, and exit
2. B01 source geometry and opening draft
3. Draft choice, Hengsao timing and contact, and creating distance
4. Liuye timing, projectile travel and contact, and returning to melee range
5. Rival timing, a deterministic miss, and player Pofeng
6. Leiyin's 60-tick hard-control candidate and Hantan's action-delay badge
7. Periodic draft, resuming action, the unresolved alley projection, and review limits

## Evidence scope

The original version is a narrated montage assembled from saved Godot in-game `ViewportTexture` captures. In the live-route version, the Bamboo Pass opening is continuous Godot in-game viewport footage; the B01 section in that version remains a saved-capture montage. The extended version appends the continuous B01 addendum after the original review. The route driver reached all 79/79 authored waypoints across nine routes in 2,061 sampled frames (68.73 seconds at 30 fps), then slowed the footage slightly to fit the original narration segment. Ten full-resolution route screenshots are included in `godot/reports/next_stage/qinghe_bamboo_pass_full_route_frames_20261007/`; visible action-marker counts at those route checkpoints ranged from zero to two. This is scripted in-game movement, not an ordinary-input or independent human navigation test, and the checkpoint counts are not a review of every camera position. The source B01 route report records a 603-step detached reducer trace and 20 viewport captures; all 15 checked source hashes match the current checkout. The earlier Bamboo Pass report records five viewport captures, with all eight checked source hashes matching the current checkout.

The continuous B01 addendum sampled the running Godot viewport while `RtBattleStep` advanced at the 60 Hz physics callback. It is built from a 180-second capture sampled at a nominal 15 fps, encoded at 30 fps for the walkthrough. The capture report records 149 action starts, 135 hits, 36 misses, one hard-control application, two action-window delays, nine projectile contacts, six one-cell moves, and the four scenario seeds. Five sample frames are saved under `continuous_b01_samples/`. The playback script selects cards and commits commands; this is not ordinary human input or balance evidence.

The [B01 timing profile report](../../../../godot/reports/next_stage/b01/b01_timing_profile_playtest_20261007.json) records a 7/7 detached `RtBattleFactory`/`RtBattleStep` exercise of the owner-selected phase and counter-window timings. This confirms reducer phase boundaries for these candidate values; it is not a visual feel or balance result. The selected damage, cooldown, accuracy, chill, deck, speed, range, and poise mappings also remain detached candidate policies. The route preview uses authored point blockers and does not test physics collision, world mutation, save, or rewards. The source encounter has no cell-level portal endpoints or passage width, so the two alley projections remain unresolved. This evidence does not open world battle entry or validate settlement.
