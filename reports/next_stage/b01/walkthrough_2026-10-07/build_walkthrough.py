from __future__ import annotations

import hashlib
import json
import math
import shutil
import subprocess
import sys
import textwrap
from pathlib import Path


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
FPS = 30
PAUSE_SECONDS = 2.5
VOICE = "en-US-AriaNeural"
RATE = "-6%"
FINAL_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-07.mp4"

SEGMENTS = [
    {
        "image": "godot/reports/next_stage/qinghe_bamboo_pass_flat_spawn_20261007.png",
        "chapter": "Qinghe route preview",
        "caption": "Qinghe route preview, followed by a detached B01 duel candidate.",
        "narration": "This walkthrough shows two related slices of Jianghu's next stage: a Qinghe route in the world layer, then a detached real-time sparring candidate. They remain separate previews today.",
    },
    {
        "image": "godot/reports/next_stage/qinghe_bamboo_pass_flat_east_turn_20261007.png",
        "chapter": "Bamboo Pass",
        "caption": "Native sixteen-pixel terrain and a soft district edge.",
        "narration": "Bamboo Pass now uses the approved sixteen-pixel dirt and grass atlas at native size. A wavy district edge blends the detailed art into the route field.",
    },
    {
        "image": "godot/reports/next_stage/qinghe_bamboo_pass_flat_west_turn_20261007.png",
        "chapter": "Route readability",
        "caption": "The path stays continuous around turns and side branches.",
        "narration": "The review follows the authored route around bends and side branches. The route field keeps its ground plane flat, removing the raised cliff blocks seen with the earlier atlas scale.",
    },
    {
        "image": "godot/reports/next_stage/qinghe_bamboo_pass_flat_wetland_turn_20261007.png",
        "chapter": "Encounter density",
        "caption": "At most two action markers remain in view along this route.",
        "narration": "Encounter markers stay sparse along the reviewed waypoints, with a maximum of two visible action markers. This is scripted route evidence, not a human navigation test.",
    },
    {
        "image": "godot/reports/next_stage/qinghe_bamboo_pass_flat_south_exit_20261007.png",
        "chapter": "Route exit",
        "caption": "The south exit closes the reviewed loop.",
        "narration": "The south exit closes this route pass. The in-game viewport followed the authored movement waypoints; the preview wrote no save, reward, or world-state change.",
    },
    {
        "image": "reports/next_stage/b01/range_review_2026-10-07/b01_narrow_alley_range_blueprint_v2.png",
        "chapter": "B01 source geometry",
        "caption": "The source records zone footprints and contacts, but no cell portal width.",
        "narration": "The B01 source encounter records the exit, player-stand, and alley-entrance zone footprints and their contact edges. It does not specify cell portals, seam width, or inner walls.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_opening_offers_20261007.png",
        "chapter": "Opening draft",
        "caption": "Four player source skills become eight candidate cards and five offers.",
        "narration": "In the detached duel, Chen Yu's four source skills produce eight candidate cards and five opening offers. The two rival skills produce four cards and four offers. Poise starts at candidate values forty and thirty-five; it is not a world stat.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_opening_action_20261007.png",
        "chapter": "Draft choice",
        "caption": "This selection is a test trace; source loadouts do not define an opening core.",
        "narration": "This route selects Hengsao, Liuye, and Pofeng to exercise different actions. The visible first-card core comes from existing realtime draft behavior, not a world-loadout rule.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_hengsao_core_windup_20261007.png",
        "chapter": "Hengsao startup",
        "caption": "Hengsao starts with eighteen startup ticks at speed fourteen.",
        "narration": "Hengsao starts at tick zero with eighteen startup, two active, and nineteen recovery ticks at Chen Yu's source speed of fourteen. These are starting tunings.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_hengsao_core_active_20261007.png",
        "chapter": "Hit and defense",
        "caption": "Fixed-median damage divided by five; shield absorbs eighteen; poise loses four.",
        "narration": "Damage uses the selected fixed median divided by five, which matches sampled medians but drops per-hit variance. At tick eighteen, actor-local roll three hundred thirty-three passes the source seventy-eight percent gate. Tie Bu Shan absorbs eighteen; the rival loses four poise.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_retreat_to_projectile_lane_started_20261007.png",
        "chapter": "Create distance",
        "caption": "The player retreats one cell to open a projectile lane.",
        "narration": "The player retreats one cell to create a two-cell gap. The current movement preview uses eight realtime ticks per cell as an unvalidated candidate value.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_retreat_to_projectile_lane_complete_20261007.png",
        "chapter": "Projectile spacing",
        "caption": "The actors now stand two cells apart.",
        "narration": "The board now shows two cells of separation. This keeps the test grounded in the selected realtime cell-range rule while preserving the source zone-hop mismatch as a documented divergence.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_liuye_windup_20261007.png",
        "chapter": "Liuye windup",
        "caption": "Range three lets Liuye begin across the two-cell opening.",
        "narration": "Liuye Feidao's source range is mapped to a maximum of three board cells. Under the owner-selected realtime policy, it can start across this two-cell opening.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_liuye_active_20261007.png",
        "chapter": "Projectile contact",
        "caption": "The projectile contacts at tick sixty-one; the shield absorbs fourteen.",
        "narration": "The projectile contacts at tick sixty-one. Roll eighteen forty-nine passes the same source hit gate, the rival's shield absorbs fourteen damage, and poise falls by one.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_reapproach_for_melee_complete_20261007.png",
        "chapter": "Return to contact",
        "caption": "The projected EXIT label is decorative under this defeat objective.",
        "narration": "After the ranged card, the player reapproaches one cell to restore cardinal contact. The projected EXIT label is decorative under this defeat objective; this playtest has no escape route.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_rival_1_active_20261007.png",
        "chapter": "Rival action timing",
        "caption": "At speed thirteen, rival Pofeng uses a thirteen, one, fourteen cycle.",
        "narration": "The speed-thirteen rival's Pofeng cycle scales to thirteen startup, one active, and fourteen recovery ticks. Its seeded hit passes; the player's shield absorbs twenty damage.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_rival_2_active_20261007.png",
        "chapter": "A deterministic miss",
        "caption": "Pudao's roll misses once; this is not a hit-rate sample.",
        "narration": "Pudao's roll of seven thousand nine hundred thirty-eight misses its seventy-seven hundred basis-point gate. This is one deterministic miss, not a hit-rate estimate.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_player_pofeng_active_20261007.png",
        "chapter": "Player Pofeng",
        "caption": "The player Pofeng uses its speed-fourteen candidate timing.",
        "narration": "The player then uses Pofeng at speed fourteen with twelve startup, one active, and thirteen recovery ticks. The seeded contact is absorbed by the rival's shield.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_control_hold_t1215_stun_applied.png",
        "chapter": "Leiyin hard control",
        "caption": "A separate seeded Leiyin hit applies the sixty-tick stun candidate.",
        "narration": "A separate target-hold trace uses Leiyin. The reducer records a seeded hit at tick twelve fourteen and applies sixty ticks of hard control, using the selected thirty ticks per legacy turn. This is one success branch, not balance evidence.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_hantan_delay_badge_t17_seed71000.png",
        "chapter": "Hantan action delay",
        "caption": "The tick-seventeen badge shows fifty-nine delayed ticks remaining.",
        "narration": "A separate Hantan trace succeeds on one seeded effect roll at tick sixteen and moves the rival's next action window to tick seventy-six. At tick seventeen, the in-game badge shows fifty-nine ticks remaining.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_periodic_draft_tick600_20261007.png",
        "chapter": "Periodic draft",
        "caption": "The next draft opens at logical tick six hundred.",
        "narration": "After command-free reducer steps, the next draft opens at logical tick six hundred. This verifies state timing, not whether a ten-second wall-clock interval feels right.",
    },
    {
        "image": "godot/reports/next_stage/b01/b01_combined_post_periodic_action_20261007.png",
        "chapter": "Resume action",
        "caption": "Committing the draft returns to action and sets the next deadline.",
        "narration": "Committing the second draft returns the candidate to action and advances its next draft deadline to tick twelve hundred. The loadout remains detached from runtime content.",
    },
    {
        "image": "reports/next_stage/b01/range_review_2026-10-07/b01_narrow_alley_range_blueprint_v2.png",
        "chapter": "Open topology choice",
        "caption": "A preserves the projected footprints; B adds two walls for a center throat.",
        "narration": "Projection A preserves all three cells of each projected zone footprint. Projection B adds two walls and leaves a center throat. The source cannot choose between them.",
    },
    {
        "image": "godot/reports/next_stage/qinghe_bamboo_pass_flat_spawn_20261007.png",
        "chapter": "Review status",
        "caption": "Detached candidate evidence only; world entry and settlement remain gated.",
        "narration": "These are Godot-rendered planning and candidate captures. No world battle entry, save, settlement, reward, human timing test, or balance result is claimed. The alley projection remains open for owner review.",
    },
]


def run(args: list[str], cwd: Path = OUT) -> str:
    completed = subprocess.run(args, cwd=cwd, check=True, text=True, capture_output=True)
    return completed.stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def probe_duration(path: Path, ffprobe: str) -> float:
    value = run([
        ffprobe, "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(path),
    ])
    return float(value)


def srt_time(seconds: float) -> str:
    millis = max(0, int(round(seconds * 1000)))
    hours, remainder = divmod(millis, 3_600_000)
    minutes, remainder = divmod(remainder, 60_000)
    whole, milliseconds = divmod(remainder, 1000)
    return f"{hours:02d}:{minutes:02d}:{whole:02d},{milliseconds:03d}"


def ass_time(seconds: float) -> str:
    centiseconds = max(0, int(round(seconds * 100)))
    hours, remainder = divmod(centiseconds, 360_000)
    minutes, remainder = divmod(remainder, 6_000)
    whole, fraction = divmod(remainder, 100)
    return f"{hours}:{minutes:02d}:{whole:02d}.{fraction:02d}"


def main() -> int:
    ffmpeg = shutil.which("ffmpeg")
    ffprobe = shutil.which("ffprobe")
    edge_tts = shutil.which("edge-tts")
    if not ffmpeg or not ffprobe or not edge_tts:
        print("Required tools missing: ffmpeg, ffprobe, and edge-tts must be on PATH.", file=sys.stderr)
        return 2

    narration_dir = OUT / "narration"
    clips_dir = OUT / "clips"
    narration_dir.mkdir(exist_ok=True)
    clips_dir.mkdir(exist_ok=True)

    caption_blocks: list[str] = []
    ass_events: list[str] = []
    clip_paths: list[Path] = []
    manifest_segments: list[dict[str, object]] = []
    timeline = 0.0

    for index, segment in enumerate(SEGMENTS, start=1):
        image_path = ROOT / str(segment["image"])
        if not image_path.is_file():
            raise FileNotFoundError(image_path)
        audio_path = narration_dir / f"scene_{index:02d}.mp3"
        text_path = narration_dir / f"scene_{index:02d}.txt"
        clip_path = clips_dir / f"scene_{index:02d}.mp4"
        narration_text = str(segment["narration"])
        if not audio_path.is_file() or not text_path.is_file() \
                or text_path.read_text(encoding="utf-8") != narration_text:
            run([
                edge_tts,
                "--voice", VOICE,
                f"--rate={RATE}",
                "--text", narration_text,
                "--write-media", str(audio_path),
            ])
            text_path.write_text(narration_text, encoding="utf-8")
        audio_seconds = probe_duration(audio_path, ffprobe)
        slide_seconds = math.ceil((audio_seconds + PAUSE_SECONDS) * FPS) / FPS
        caption_end = timeline + min(audio_seconds + 0.45, slide_seconds - 0.1)
        caption_blocks.append(
            f"{index}\n{srt_time(timeline)} --> {srt_time(caption_end)}\n{segment['caption']}\n"
        )
        caption_lines = textwrap.wrap(str(segment["caption"]), width=96) or [""]
        caption_text = r"\N".join(caption_lines).replace("{", "\\{").replace("}", "\\}")
        ass_events.append(
            f"Dialogue: 0,{ass_time(timeline)},{ass_time(caption_end)},Default,,0,0,0,,"
            f"{{\\an2\\pos(640,620)}}{caption_text}"
        )
        filter_chain = (
            "scale=1280:720:force_original_aspect_ratio=decrease,"
            "pad=1280:720:(ow-iw)/2:(oh-ih)/2,setsar=1"
        )
        run([
            ffmpeg, "-y", "-loglevel", "error",
            "-loop", "1", "-framerate", str(FPS), "-i", str(image_path),
            "-i", str(audio_path),
            "-vf", filter_chain,
            "-af", f"apad=pad_dur={PAUSE_SECONDS}",
            "-t", f"{slide_seconds:.3f}",
            "-map", "0:v:0", "-map", "1:a:0",
            "-c:v", "libx264", "-preset", "medium", "-crf", "22",
            "-r", str(FPS), "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-ac", "2",
            "-movflags", "+faststart", str(clip_path),
        ])
        clip_paths.append(clip_path)
        manifest_segments.append({
            "index": index,
            "chapter": segment["chapter"],
            "source_image": str(segment["image"]),
            "source_image_sha256": sha256(image_path),
            "narration": narration_text,
            "caption": segment["caption"],
            "start_seconds": round(timeline, 3),
            "voice_seconds": round(audio_seconds, 3),
            "segment_seconds": round(slide_seconds, 3),
            "audio_file": str(audio_path.relative_to(OUT)),
        })
        timeline += slide_seconds

    srt_path = OUT / "subtitles_en.srt"
    srt_path.write_text("\n".join(caption_blocks), encoding="utf-8")
    ass_path = OUT / "subtitles_en.ass"
    ass_header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 720
ScaledBorderAndShadow: yes
WrapStyle: 2

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,18,&H00FFFFFF,&H000000FF,&H00000000,&H66000000,0,0,3,0,0,2,64,64,0,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    ass_path.write_text(ass_header + "\n".join(ass_events) + "\n", encoding="utf-8")
    concat_path = OUT / "concat.txt"
    concat_path.write_text(
        "".join(f"file '{clip.relative_to(OUT).as_posix()}'\n" for clip in clip_paths),
        encoding="utf-8",
    )
    joined = OUT / "walkthrough_without_burned_subtitles.mp4"
    run([ffmpeg, "-y", "-loglevel", "error", "-f", "concat", "-safe", "0",
         "-i", concat_path.name, "-c", "copy", joined.name])
    run([
        ffmpeg, "-y", "-loglevel", "error", "-i", joined.name,
        "-vf", f"ass={ass_path.name}",
        "-c:v", "libx264", "-preset", "medium", "-crf", "22",
        "-pix_fmt", "yuv420p", "-c:a", "copy", "-movflags", "+faststart",
        FINAL_VIDEO.name,
    ])
    joined.unlink(missing_ok=True)

    manifest = {
        "evidence_type": "narrated_detached_gameplay_and_route_walkthrough",
        "date": "2026-10-07",
        "project_root": "godot/",
        "capture_method": "existing Godot in-game ViewportTexture captures from the pinned map and B01 candidate reports; no desktop screen capture",
        "narration_engine": "Microsoft Edge TTS via edge-tts",
        "voice": VOICE,
        "rate": RATE,
        "subtitle_language": "English",
        "frame_size": [1280, 720],
        "frame_rate": FPS,
        "total_duration_seconds": round(timeline, 3),
        "video_sha256": sha256(FINAL_VIDEO),
        "subtitle_sha256": sha256(srt_path),
        "current_checkout": {
            "branch": run(["git", "branch", "--show-current"], cwd=ROOT),
            "head": run(["git", "rev-parse", "HEAD"], cwd=ROOT),
            "working_tree_note": "The walkthrough packages existing reviewed captures; unrelated current worktree changes were left untouched.",
        },
        "owner_selected_candidate_policies": {
            "damage": "fixed per-skill median divided by five",
            "cooldown": "count the actor's future action windows",
            "hard_control": "30 realtime ticks per legacy turn; 60 ticks for the two-turn source stun",
            "accuracy": "preserve source per-skill hit chance with deterministic actor-local rolls and existing stream/save compatibility",
            "chill": "delay the target's next action window by the mapped duration",
            "deck_frequency": "two copies per source skill",
            "speed": "scale action cycle by source speed ratio",
            "range": "copy SkillDef.range to maximum Manhattan board-cell reach",
            "poise": "40 player and 35 rival as duel-only candidate tuning",
            "timing": "selected startup/active/recovery matrix is an unvalidated detached starting tuning",
        },
        "source_evidence": {
            "combined_duel_report": {
                "path": "godot/reports/next_stage/b01/b01_combined_duel_evidence_20261007.json",
                "sha256": sha256(ROOT / "godot/reports/next_stage/b01/b01_combined_duel_evidence_20261007.json"),
                "captured_head": "090ea36fbdd44d09fb0aca962a5dabe7e7653cee",
                "reducer_step_count": 603,
                "viewport_capture_count": 20,
                "current_source_hashes_match": "15/15",
            },
            "bamboo_route_report": {
                "path": "godot/reports/next_stage/qinghe_bamboo_pass_flat_review_20261007.json",
                "sha256": sha256(ROOT / "godot/reports/next_stage/qinghe_bamboo_pass_flat_review_20261007.json"),
                "viewport_capture_count": 5,
                "current_source_hashes_match": "8/8",
            },
            "topology_projection_report": {
                "path": "godot/reports/next_stage/b01/b01_topology_projection_evidence_20261007.json",
                "sha256": sha256(ROOT / "godot/reports/next_stage/b01/b01_topology_projection_evidence_20261007.json"),
            },
            "isolated_action_timing_report": {
                "path": "godot/reports/next_stage/b01/b01_action_timing_playtest_evidence.json",
                "sha256": sha256(ROOT / "godot/reports/next_stage/b01/b01_action_timing_playtest_evidence.json"),
            },
            "control_reports": [
                {
                    "path": "godot/reports/next_stage/b01/b01_control_hold_playtest_evidence.json",
                    "sha256": sha256(ROOT / "godot/reports/next_stage/b01/b01_control_hold_playtest_evidence.json"),
                },
                {
                    "path": "godot/reports/next_stage/b01/b01_hantan_action_delay_playtest_evidence.json",
                    "sha256": sha256(ROOT / "godot/reports/next_stage/b01/b01_hantan_action_delay_playtest_evidence.json"),
                },
                {
                    "path": "godot/reports/next_stage/b01/b01_hantan_delay_badge_presentation_evidence.json",
                    "sha256": sha256(ROOT / "godot/reports/next_stage/b01/b01_hantan_delay_badge_presentation_evidence.json"),
                },
            ],
            "blender_mcp_scene_inspection": {
                "file": "reports/next_stage/b01/range_review_2026-10-07/b01_narrow_alley_range_blueprint_v2.blend",
                "scene_name": "B01_Narrow_Alley_Range_Blueprint",
                "saved": True,
                "dirty": False,
                "missing_external_file_count": 0,
                "render_engine": "BLENDER_EEVEE",
            },
        },
        "segments": manifest_segments,
        "limitations": [
            "This is a narrated, captioned walkthrough assembled from saved in-game viewport captures, not a continuous desktop or human-input recording.",
            "The B01 route is a detached candidate trace; it does not invoke world battle entry, save, settlement, or rewards.",
            "The alley projection choice remains unresolved because the source schema has no cell portal endpoints or width.",
            "Timing, poise, movement, and periodic draft cadence shown here remain candidate tunings; this does not establish balance or human playability.",
        ],
    }
    (OUT / "evidence_manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(json.dumps({
        "video": str(FINAL_VIDEO),
        "duration_seconds": round(timeline, 3),
        "segment_count": len(SEGMENTS),
        "video_sha256": manifest["video_sha256"],
        "subtitle_file": str(srt_path),
    }, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
