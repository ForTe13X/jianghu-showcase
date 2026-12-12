from __future__ import annotations

import hashlib
import argparse
import json
import math
import re
import shutil
import subprocess
import sys
import textwrap
from pathlib import Path
from PIL import Image


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
CAPTURE_REPORT = ROOT / "godot/reports/next_stage/b01/b01_oneshot_capture_report_20261008.json"
CAPTURE_SCRIPT = ROOT / "godot/reports/next_stage/b01/b01_oneshot_walkthrough_capture.gd"
CAPTURE_SCENE = ROOT / "godot/reports/next_stage/b01/b01_oneshot_walkthrough_capture.tscn"
CONTENT_DIR = ROOT / "godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
NARRATION_DIR = OUT / "narration"
SAMPLES_DIR = OUT / "samples"
FPS = 15
VOICE = "en-US-AriaNeural"
RATE = "-6%"
PAUSE_SECONDS = 0.7
ADDENDUM_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-08_oneshot_addendum.mp4"
ADDENDUM_AUDIO = OUT / "oneshot_narration.mp3"
ADDENDUM_SRT = OUT / "oneshot_subtitles.srt"
ADDENDUM_ASS = OUT / "oneshot_subtitles.ass"
BASE_VIDEO = ROOT / "reports/next_stage/b01/walkthrough_2026-10-07/jianghu_next_stage_walkthrough_2026-10-07_live_route_continuous_b01.mp4"
BASE_SRT = ROOT / "reports/next_stage/b01/walkthrough_2026-10-07/jianghu_next_stage_walkthrough_2026-10-07_live_route_continuous_b01.srt"
FULL_VIDEO = OUT / "jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.mp4"
FULL_SRT = OUT / "jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.srt"
MANIFEST = OUT / "evidence_manifest.json"

SEGMENTS = [
    {
        "chapter": "Detached candidate and evidence scope",
        "caption": "B01 one-shot • detached candidate • Godot in-game viewport capture",
        "narration": "This addendum extends the B zero one duel review with Chen Yu's one-shot candidate build. The gameplay image comes from Godot's own viewport. Both scenarios run through the realtime reducer in an isolated playtest, with no canonical world state attached.",
    },
    {
        "chapter": "Source loadout and candidate cards",
        "caption": "Benlei Dao and Hantan Zhang • two RT copies per source skill",
        "narration": "The source loadout supplies Benlei Dao and Hantan Zhang. The accepted candidate policy creates two realtime card instances per unique source skill, so this build has four cards. Drafts offer the four available cards and allow up to three prepared picks.",
    },
    {
        "chapter": "Target condition absent",
        "caption": "Without the source status, the conditional Benlei copy is skipped",
        "narration": "The first trace removes the target's Jin'gang bodyguard source identity. Its first Benlei copy has a target condition, so the playback avoids that card. The second Benlei copy stays unconditional. The reducer's focused test also verifies that the conditional copy is rejected when its selected target lacks the exact source status.",
    },
    {
        "chapter": "Source condition present",
        "caption": "Target has status.qinghe.jingang_bufang • condition passes after target selection",
        "narration": "The next trace supplies the exact source label status dot Qinghe dot Jin'gang bodyguard on the detached target. The card first selects its nearest enemy under the chosen realtime cell policy, then checks that target's source status. A failed condition does not silently retarget another actor.",
    },
    {
        "chapter": "Huiyan guaranteed critical profile",
        "caption": "Huiyan • one battle-start application • guaranteed 2.5× critical multiplier",
        "narration": "Chen Yu carries the mapped Huiyan profile. Factory initialization consumes its single battle-start charge, and accepted hits use the base one point five multiplier plus the source-matched one point zero delta. This is a deterministic candidate effect, not a random critical roll.",
    },
    {
        "chapter": "Hit evidence and random streams",
        "caption": "Seeded hit chance stays separate from deck, effect, and critical resolution",
        "narration": "The source per-skill hit chance still uses the deterministic actor-local hit stream. Guaranteed critical damage does not draw from deck or effect randomness, and it does not add a separate critical roll. The capture report records the battle seeds, candidate critical events, and the content bundle used for the take.",
    },
    {
        "chapter": "Timing and range choices",
        "caption": "Actor-window cooldowns • source speed scales the RT cycle • RT cell range remains selected",
        "narration": "This playtest also carries the accepted B zero one policies: cooldowns count the actor's future action windows, action cycles scale by the source speed ratio, and range uses realtime board cells. Action phase values and the forty and thirty-five poise starting values remain detached tuning inputs.",
    },
    {
        "chapter": "Mapped thunder resistance component",
        "caption": "Benlei thunder and signed Jin'gang resistance • opt-in source mapping",
        "narration": "The source Benlei Dao element, Jin'gang's signed thunder resistance and its static ten-point flat reduction now have opt-in realtime candidate mappings. After defense, the kernel subtracts ten flat damage, then folds the negative ten-thousand basis-point resistance as a two-times factor, floors that result before Huiyan's guaranteed critical, and applies a one-point minimum damage floor last. A focused test at flat damage fifteen produces thirty-seven against a neutral target and twenty-five against the source status with both reduction layers. No extra random draw is used. The captured target remains a status proxy, not a complete Jin'gang boss build: dynamic control toughness and other setup remain unmapped.",
    },
    {
        "chapter": "Topology remains on hold",
        "caption": "RT test board only • source portals, inner walls, and passage width remain unresolved",
        "narration": "The open three by three board exists only to exercise the chosen realtime action rules. Source records still lack authoritative portal endpoints and interior wall geometry for the alley, so world battle entry stays blocked at that topology seam. No map boundary is inferred from this presentation.",
    },
    {
        "chapter": "Review limits and next evidence",
        "caption": "Scripted detached trace • no human timing, balance, world entry, save, or settlement claim",
        "narration": "These scenes show that the conditional card and Huiyan profile load and resolve through the detached kernel. The playback commands are scripted; they are not human timing or balance evidence. The next B zero one step remains source-backed cell and portal geometry before any world entry or settlement work.",
    },
]


def run(args: list[str], cwd: Path = OUT) -> str:
    completed = subprocess.run(args, cwd=cwd, check=True, text=True, capture_output=True)
    return completed.stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def probe_duration(path: Path) -> float:
    return float(run([
        "ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(path),
    ]))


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


def prepare_audio() -> list[dict[str, object]]:
    edge_tts = shutil.which("edge-tts")
    if not edge_tts:
        raise SystemExit("edge-tts is required to prepare the narrated walkthrough.")
    NARRATION_DIR.mkdir(parents=True, exist_ok=True)
    prepared: list[dict[str, object]] = []
    for index, segment in enumerate(SEGMENTS, start=1):
        audio = NARRATION_DIR / f"scene_{index:02d}.mp3"
        text_path = NARRATION_DIR / f"scene_{index:02d}.txt"
        narration = str(segment["narration"])
        if not audio.is_file() or not text_path.is_file() \
                or text_path.read_text(encoding="utf-8") != narration:
            run([
                edge_tts, "--voice", VOICE, f"--rate={RATE}", "--text", narration,
                "--write-media", str(audio),
            ])
            text_path.write_text(narration, encoding="utf-8")
        duration = probe_duration(audio)
        prepared.append({
            "index": index,
            "chapter": segment["chapter"],
            "caption": segment["caption"],
            "narration": narration,
            "audio_file": str(audio.relative_to(OUT)).replace("\\", "/"),
            "audio_duration_seconds": round(duration, 3),
            "segment_seconds": round(duration + PAUSE_SECONDS, 3),
        })
    print(json.dumps({
        "voice": VOICE,
        "rate": RATE,
        "segments": prepared,
        "total_seconds": round(sum(float(item["segment_seconds"]) for item in prepared), 3),
    }, ensure_ascii=False, indent=2))
    return prepared


def build_video(prepared: list[dict[str, object]]) -> None:
    if not CAPTURE_REPORT.is_file():
        raise SystemExit(f"Godot capture report is missing: {CAPTURE_REPORT}")
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    if not capture.get("ok"):
        raise SystemExit("Godot detached one-shot capture report did not pass.")
    frame_dir = Path(str(capture["capture_frame_directory"]))
    frames = sorted(frame_dir.glob("frame_*.jpg"))
    expected_frames = int(capture.get("capture_frame_count", 0))
    if len(frames) != expected_frames or expected_frames < 1000:
        raise SystemExit(f"Frame directory count is incomplete or too short: {len(frames)}/{expected_frames}.")
    captured_pixel_size = Image.open(frames[0]).size
    if captured_pixel_size not in {(640, 360), (1280, 720)}:
        raise SystemExit(
            f"Unexpected Godot in-game viewport frame size: {captured_pixel_size}; "
            "expected native 640x360 or 1280x720."
        )
    timeline = sum(float(item["segment_seconds"]) for item in prepared)
    required_frames = math.ceil(timeline * FPS)
    if len(frames) < required_frames:
        raise SystemExit(f"Godot capture is too short: {len(frames)}/{required_frames} frames for narration.")

    srt_blocks: list[str] = []
    ass_events: list[str] = []
    segment_start = 0.0
    for item in prepared:
        speech_end = segment_start + float(item["audio_duration_seconds"])
        transcript = "\n".join(textwrap.wrap(str(item["narration"]), width=78))
        srt_blocks.append(
            f"{item['index']}\n{srt_time(segment_start)} --> {srt_time(speech_end + 0.35)}\n{transcript}\n"
        )
        caption = r"\N".join(textwrap.wrap(str(item["caption"]), width=92))
        ass_events.append(
            f"Dialogue: 0,{ass_time(segment_start)},{ass_time(speech_end + 0.35)},Default,,0,0,0,,"
            f"{{\\an2\\pos(640,604)}}{caption}"
        )
        segment_start += float(item["segment_seconds"])
    ADDENDUM_SRT.write_text("\n".join(srt_blocks), encoding="utf-8")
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
    ADDENDUM_ASS.write_text(ass_header + "\n".join(ass_events) + "\n", encoding="utf-8")

    audio_inputs: list[str] = []
    filter_parts: list[str] = []
    for index, item in enumerate(prepared):
        audio_inputs += ["-i", str(OUT / str(item["audio_file"]))]
        duration = float(item["audio_duration_seconds"])
        filter_parts.append(
            f"[{index}:a]aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
            f"apad=pad_dur={PAUSE_SECONDS},atrim=duration={duration + PAUSE_SECONDS:.3f},"
            f"asetpts=PTS-STARTPTS[a{index}]"
        )
    labels = "".join(f"[a{i}]" for i in range(len(prepared)))
    filter_parts.append(f"{labels}concat=n={len(prepared)}:v=0:a=1[narration]")
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *audio_inputs,
        "-filter_complex", ";".join(filter_parts), "-map", "[narration]",
        "-c:a", "libmp3lame", "-b:a", "160k", str(ADDENDUM_AUDIO),
    ])

    SAMPLES_DIR.mkdir(exist_ok=True)
    sample_records: list[dict[str, object]] = []
    scenarios = capture.get("scenario_records", [])
    first_armored = next((item for item in scenarios
                          if item.get("scenario_id") == "rt.scenario.b01_oneshot_target_jingang_status"), None)
    criticals = capture.get("critical_records", [])
    first_critical = next((item for item in criticals if item.get("actor_id") == "world_player"), None)
    thunder_weakness_hit = next((item for item in capture.get("elemental_hit_records", [])
                                 if item.get("damage_element") == "thunder"
                                 and int(item.get("element_resist_bp", 0)) == -10000
                                 and item.get("target_id") == "rival"), None)
    if not isinstance(thunder_weakness_hit, dict):
        raise SystemExit("Godot capture did not record a thunder hit against the signed source weakness.")
    named_samples = [
        ("oneshot_unarmored_opening.jpg", 1.0),
        ("oneshot_first_critical.jpg", float(first_critical.get("capture_seconds", 2.2))
         if isinstance(first_critical, dict) else 2.2),
        ("oneshot_source_status_case.jpg", float(first_armored.get("started_at_capture_seconds", 12.75)) + 1.8
         if isinstance(first_armored, dict) else 14.55),
        ("oneshot_thunder_weakness_hit.jpg", float(thunder_weakness_hit["capture_seconds"])),
        ("oneshot_mid_capture.jpg", capture.get("wall_capture_seconds", 225.0) / 2.0),
        ("oneshot_final_capture.jpg", max(0.0, float(capture.get("wall_capture_seconds", 225.0)) - 1.0)),
    ]
    for sample_name, sample_seconds in named_samples:
        frame_index = min(max(int(round(sample_seconds * FPS)), 0), len(frames) - 1)
        source = frames[min(max(frame_index, 0), len(frames) - 1)]
        target = SAMPLES_DIR / sample_name
        shutil.copy2(source, target)
        sample_records.append({
            "path": str(target.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(target),
            "capture_frame": source.name,
            "capture_seconds": sample_seconds,
            "pixel_size": list(captured_pixel_size),
        })

    video_filter = (
        f"[0:v]fps=30,trim=duration={timeline:.3f},setpts=PTS-STARTPTS,"
        "scale=1280:720:flags=neighbor,setsar=1,"
        "subtitles=filename=reports/next_stage/b01/oneshot_walkthrough_2026-10-08/oneshot_subtitles.ass[v]"
    )
    run([
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
        "-framerate", str(FPS), "-start_number", "1", "-i",
        str(frame_dir / "frame_%06d.jpg"), "-i", str(ADDENDUM_AUDIO),
        "-filter_complex", video_filter, "-map", "[v]", "-map", "1:a:0",
        "-t", f"{timeline:.3f}", "-r", "30", "-c:v", "libx264", "-preset", "medium",
        "-crf", "19", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k",
        "-ar", "48000", "-movflags", "+faststart", str(ADDENDUM_VIDEO),
    ], cwd=ROOT)

    if not BASE_VIDEO.is_file() or not BASE_SRT.is_file():
        raise SystemExit("The existing long B01 walkthrough video or subtitle file is missing.")
    concat_file = OUT / "full_walkthrough_concat.txt"
    concat_file.write_text(
        f"file '{BASE_VIDEO.as_posix()}'\nfile '{ADDENDUM_VIDEO.as_posix()}'\n",
        encoding="utf-8",
    )
    try:
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-f", "concat",
            "-safe", "0", "-i", str(concat_file), "-c", "copy", "-movflags", "+faststart",
            str(FULL_VIDEO),
        ])
    except subprocess.CalledProcessError:
        graph = (
            "[0:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v0];"
            "[1:v]fps=30,scale=1280:720:flags=neighbor,setsar=1[v1];"
            "[0:a]aresample=48000[a0];[1:a]aresample=48000[a1];"
            "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]"
        )
        run([
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", str(BASE_VIDEO),
            "-i", str(ADDENDUM_VIDEO), "-filter_complex", graph, "-map", "[v]", "-map", "[a]",
            "-c:v", "libx264", "-preset", "medium", "-crf", "19", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "160k", "-ar", "48000", "-movflags", "+faststart",
            str(FULL_VIDEO),
        ])
    FULL_SRT.write_text(_combine_srt(BASE_SRT.read_text(encoding="utf-8"),
                                     ADDENDUM_SRT.read_text(encoding="utf-8"),
                                     probe_duration(BASE_VIDEO)), encoding="utf-8")

    source_files = [
        CAPTURE_REPORT,
        CAPTURE_SCRIPT,
        CAPTURE_SCENE,
        CONTENT_DIR / "rulesets.json",
        CONTENT_DIR / "skills.json",
        CONTENT_DIR / "decks.json",
        CONTENT_DIR / "scenarios.json",
        ROOT / "godot/game/battle/data/rt_world_sparring_ruleset_candidate_v1.json",
        ROOT / "godot/game/battle/data/rt_world_sparring_deck_candidates_v1.json",
        ROOT / "godot/game/battle/data/rt_world_sparring_skill_candidates_v1.json",
        ROOT / "godot/tests/unit/test_rt_b01_oneshot_semantics.gd",
        ROOT / "godot/tests/unit/test_rt_b01_element_damage.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_damage_element_rules.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/hit_rules.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_ruleset_def.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_scenario_def.gd",
        ROOT / "godot/labs/combat_rt_lab/runtime/rt_skill_def.gd",
        OUT / "build_oneshot_walkthrough.py",
    ]
    manifest = {
        "addendum_video": {
            "path": str(ADDENDUM_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(ADDENDUM_VIDEO),
            "duration_seconds": round(probe_duration(ADDENDUM_VIDEO), 3),
            "subtitle_path": str(ADDENDUM_SRT.relative_to(ROOT)).replace("\\", "/"),
            "subtitle_sha256": sha256(ADDENDUM_SRT),
            "audio_path": str(ADDENDUM_AUDIO.relative_to(ROOT)).replace("\\", "/"),
            "audio_sha256": sha256(ADDENDUM_AUDIO),
            "capture_report": str(CAPTURE_REPORT.relative_to(ROOT)).replace("\\", "/"),
            "capture_report_sha256": sha256(CAPTURE_REPORT),
            "capture_frame_count": expected_frames,
            "captured_frame_pixel_size": list(captured_pixel_size),
            "capture_seconds": capture.get("wall_capture_seconds"),
            "capture_fps": FPS,
            "capture_method": capture.get("capture_method"),
            "simulation_method": capture.get("simulation_method"),
            "narration_engine": "Microsoft Edge TTS via edge-tts",
            "voice": VOICE,
            "rate": RATE,
            "source_hashes": {
                str(path.relative_to(ROOT)).replace("\\", "/"): sha256(path)
                for path in source_files
            },
            "scenario_records": capture.get("scenario_records", []),
            "event_counts": capture.get("event_counts", {}),
            "critical_records": capture.get("critical_records", []),
            "elemental_hit_records": capture.get("elemental_hit_records", []),
            "limitations": capture.get("limitations", []),
            "samples": sample_records,
            "narration_segments": prepared,
        },
        "full_walkthrough": {
            "path": str(FULL_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(FULL_VIDEO),
            "duration_seconds": round(probe_duration(FULL_VIDEO), 3),
            "subtitle_path": str(FULL_SRT.relative_to(ROOT)).replace("\\", "/"),
            "subtitle_sha256": sha256(FULL_SRT),
            "base_video": str(BASE_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "addendum_video": str(ADDENDUM_VIDEO.relative_to(ROOT)).replace("\\", "/"),
            "addendum_start_seconds": round(probe_duration(BASE_VIDEO), 3),
        },
    }
    MANIFEST.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (OUT / "README.md").write_text(_readme(manifest), encoding="utf-8")
    print(json.dumps(manifest, ensure_ascii=False, indent=2))


def _combine_srt(base_srt: str, addendum_srt: str, offset: float) -> str:
    base_blocks = [block for block in re.split(r"\n\s*\n", base_srt.strip()) if block]
    addendum_blocks = [block for block in re.split(r"\n\s*\n", addendum_srt.strip()) if block]
    combined = list(base_blocks)
    first_number = len(base_blocks) + 1
    for index, block in enumerate(addendum_blocks, start=first_number):
        lines = block.splitlines()
        if len(lines) < 3 or " --> " not in lines[1]:
            continue
        start, end = lines[1].split(" --> ", maxsplit=1)
        lines[0] = str(index)
        lines[1] = f"{srt_time(_parse_srt_time(start) + offset)} --> {srt_time(_parse_srt_time(end) + offset)}"
        combined.append("\n".join(lines))
    return "\n\n".join(combined) + "\n"


def _parse_srt_time(value: str) -> float:
    hours, minutes, seconds = value.split(":")
    whole, millis = seconds.split(",")
    return int(hours) * 3600 + int(minutes) * 60 + int(whole) + int(millis) / 1000


def _readme(manifest: dict[str, object]) -> str:
    addendum = manifest["addendum_video"]
    full = manifest["full_walkthrough"]
    assert isinstance(addendum, dict) and isinstance(full, dict)
    return f"""# B01 one-shot candidate walkthrough — 2026-10-08

[One-shot addendum video](jianghu_next_stage_walkthrough_2026-10-08_oneshot_addendum.mp4) ({addendum['duration_seconds']} seconds) with Edge TTS narration and burned-in captions. The [SRT subtitles](oneshot_subtitles.srt) contain the narration transcript; [Edge TTS audio](oneshot_narration.mp3) is also included.

The [updated full walkthrough](jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.mp4) appends this segment to the existing live-route and continuous B01 walkthrough. Its [combined SRT](jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.srt) includes all earlier chapters and the one-shot review.

The footage comes from the running Godot scene's `ViewportTexture`, sampled at a nominal 15 frames per second while `RtBattleStep` advances at 60 Hz. The capture switches between target-without-status and target-with-source-status cases, records elemental hit values alongside the signed resistance and applied factor, and pins the exact source status ID, candidate Huiyan critical events, seeds and reducer events.

The fixture is located in `godot/labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1`. It is outside the closed runtime bundle. The opt-in candidate maps Benlei's thunder element plus Jin'gang's signed thunder resistance and static ten-point flat reduction; focused kernel tests pin the defense, flat-reduction, resistance, critical, and minimum-damage fold order. The target remains a source-status proxy, not a boss build: dynamic control toughness and full boss setup remain unmapped. Portal endpoints and inner alley geometry remain source blockers. The recording is scripted evidence and does not establish balance, human timing acceptance, world battle entry, saving, settlement or rewards.

The [Godot thunder weakness hit sample](samples/oneshot_thunder_weakness_hit.jpg) shows the detached target case with both source reduction layers. The [evidence manifest](evidence_manifest.json) pins media, source and fixture hashes, scenario seeds, event counts and capture limitations. `build_oneshot_walkthrough.py` contains the narration and assembly steps.
"""


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser()
    parser.add_argument("--prepare-audio", action="store_true", help="Generate and measure Edge-TTS narration only.")
    parser.add_argument("--build-video", action="store_true", help="Assemble the completed Godot capture with audio and captions.")
    args = parser.parse_args()
    prepared = prepare_audio()
    if args.build_video:
        build_video(prepared)
    elif not args.prepare_audio:
        print("Use --prepare-audio to measure narration, or --build-video after the Godot capture.")


if __name__ == "__main__":
    main()
