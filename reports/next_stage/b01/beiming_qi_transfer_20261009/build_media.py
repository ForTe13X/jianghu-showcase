from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
GODOT_CAPTURE = ROOT / "godot/reports/next_stage/b01/beiming_qi_transfer_20261009"
CAPTURE_REPORT = GODOT_CAPTURE / "capture_report.json"
NARRATION = OUT / "narration.txt"
AUDIO = OUT / "beiming_qi_transfer_edge_tts.mp3"
SRT = OUT / "beiming_qi_transfer_subtitles.srt"
ASS = OUT / "beiming_qi_transfer_burned_subtitles.ass"
VIDEO = OUT / "beiming_qi_transfer_walkthrough.mp4"
QA_DIR = OUT / "qa"
MANIFEST = OUT / "evidence_manifest.json"
VOICE = "en-US-AriaNeural"
FPS = 30


def run(args: list[str]) -> str:
    completed = subprocess.run(args, check=True, capture_output=True, text=True)
    return completed.stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def duration(path: Path) -> float:
    raw = run(["ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(path)])
    return float(raw)


def srt_seconds(value: str) -> float:
    hours, minutes, tail = value.split(":")
    seconds, millis = tail.split(",")
    return int(hours) * 3600 + int(minutes) * 60 + int(seconds) + int(millis) / 1000


def ass_timestamp(seconds: float) -> str:
    centiseconds = max(0, round(seconds * 100))
    hours, remaining = divmod(centiseconds, 360_000)
    minutes, remaining = divmod(remaining, 6_000)
    whole, fraction = divmod(remaining, 100)
    return f"{hours}:{minutes:02d}:{whole:02d}.{fraction:02d}"


def write_ass_from_srt() -> None:
    blocks = [block for block in SRT.read_text(encoding="utf-8-sig").strip().split("\n\n") if block]
    lines = [
        "[Script Info]", "Title: B01 Beiming Qi transfer", "ScriptType: v4.00+",
        "PlayResX: 1280", "PlayResY: 720", "WrapStyle: 2", "ScaledBorderAndShadow: yes", "",
        "[V4+ Styles]",
        "Format: Name,Fontname,Fontsize,PrimaryColour,SecondaryColour,OutlineColour,BackColour,Bold,Italic,Underline,StrikeOut,ScaleX,ScaleY,Spacing,Angle,BorderStyle,Outline,Shadow,Alignment,MarginL,MarginR,MarginV,Encoding",
        "Style: Default,Arial,30,&H00F4F1D8,&H000000FF,&H00101010,&H88000000,-1,0,0,0,100,100,0,0,1,2,1,8,64,64,86,1", "",
        "[Events]",
        "Format: Layer,Start,End,Style,Name,MarginL,MarginR,MarginV,Effect,Text",
    ]
    for block in blocks:
        rows = block.splitlines()
        if len(rows) < 3:
            continue
        start, end = rows[1].split(" --> ", maxsplit=1)
        caption = r"\N".join(rows[2:]).replace("{", "\\{").replace("}", "\\}")
        lines.append("Dialogue: 0,%s,%s,Default,,0,0,0,,{\\an8\\pos(640,86)}%s" % (
            ass_timestamp(srt_seconds(start)), ass_timestamp(srt_seconds(end)), caption))
    ASS.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    for tool in ("edge-tts", "ffmpeg", "ffprobe"):
        if shutil.which(tool) is None:
            raise SystemExit(f"Required media tool is unavailable: {tool}")
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    if not capture.get("success") or not capture.get("candidate_only") or capture.get("world_entry_allowed"):
        raise SystemExit("Godot capture is not successful detached-candidate evidence.")
    if not capture.get("source_world_unchanged") or not capture.get("source_setup_unchanged"):
        raise SystemExit("Godot capture changed the source world state or encounter setup.")
    first = capture["first_positive_transfer"]
    event = first["event"]
    before = first["candidate_state_before"]
    after = first["candidate_state_after"]
    profile = capture["hit_effect_profile"]
    rival_passive = capture["rival_passive"]
    passive_profile = rival_passive["profile"]
    expected_transfer = min(int(before["rival_qi"]), int(event["hp_loss"])) * int(profile["qi_steal_bp"]) // 10000
    if event.get("kind") != "hit" or event.get("attacker_id") != "world_player" \
            or int(event["qi_transfer"]) != expected_transfer or expected_transfer <= 0:
        raise SystemExit("Captured Beiming transfer does not match the post-shield integer formula.")
    if int(rival_passive["initial_charges_remaining"]) != int(passive_profile["charges_per_battle"]) \
            or passive_profile.get("source_id") != "mindlaw.tiebushan" \
            or int(before["rival_passive_charges"]) != 0 or int(before["rival_shield"]) < 0:
        raise SystemExit("Capture did not record the rival's source passive state before transfer.")
    if int(after["rival_qi"]) != int(before["rival_qi"]) - expected_transfer:
        raise SystemExit("Captured rival Qi delta does not match the transfer event.")
    if int(after["player_qi"]) - int(before["player_qi"]) != int(event["qi_gained"]):
        raise SystemExit("Captured player Qi delta does not match the capped gain event.")
    for relative, expected_hash in capture.get("source_hashes", {}).items():
        path = ROOT / "godot" / relative
        if not path.is_file() or sha256(path) != expected_hash:
            raise SystemExit(f"Godot capture source hash changed: {path}")

    frame_dir = Path(capture["viewport_recording"]["raw_frame_directory"])
    frame_count = int(capture["viewport_recording"]["frame_count"])
    if frame_count < 100 or not (frame_dir / "frame_00000.jpg").is_file() \
            or not (frame_dir / f"frame_{frame_count - 1:05d}.jpg").is_file():
        raise SystemExit("Godot raw gameplay frame sequence is incomplete.")

    narration = (
        "This rendered Godot capture starts from a fresh game-generated state. Chen Yu has eighty-three of one hundred twenty health, uses his real control build, and wears Beiming Pei once. The dynamic setup and static experiment content have separate hashes. This duel stays detached from world entry.\n\n"
        "The rival's source Tiebushan passive has three forty-point shield charges. They are spent naturally before the first positive Beiming transfer. At RT tick seven hundred four, Chen Yu lands a Leiyin hit. It would deal twenty-nine damage before the remaining shield absorbs six, leaving twenty-three health loss. The mapped accessory steals fifty percent of that loss and floors it to eleven Qi. The rival moves from forty-five Qi to thirty-four. Chen Yu has room for four, so he rises from fifty-six to sixty.\n\n"
        "The fixed-seed duel records sixteen positive transfers and ends at tick one thousand five hundred fifteen with Chen Yu defeated at zero health and the rival at two. This is a scripted candidate trace, not a human playtest or balance result. The canonical world and source setup hashes remain unchanged. No world battle, save, settlement, or reward path ran. Source alley portal endpoints and inner-wall geometry still hold world entry closed."
    )
    NARRATION.write_text(narration + "\n", encoding="utf-8")
    run(["edge-tts", "--file", str(NARRATION), "--voice", VOICE,
        "--write-media", str(AUDIO), "--write-subtitles", str(SRT)])
    SRT.write_text(SRT.read_text(encoding="utf-8-sig").rstrip() + "\n", encoding="utf-8")
    write_ass_from_srt()

    raw_duration = float(capture["viewport_recording"]["duration_at_30fps_seconds"])
    voice_duration = duration(AUDIO)
    clip_duration = max(raw_duration, voice_duration)
    padding = max(0.0, clip_duration - raw_duration)
    ass_relative = ASS.relative_to(ROOT).as_posix()
    video_filter = (
        "scale=1280:720:flags=neighbor,setsar=1,format=yuv420p," \
        f"tpad=stop_mode=clone:stop_duration={padding:.3f},ass={ass_relative}"
    )
    audio_filter = (
        "aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo," \
        f"apad=pad_dur={clip_duration:.3f},atrim=duration={clip_duration:.3f},asetpts=PTS-STARTPTS"
    )
    run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
        "-framerate", str(FPS), "-start_number", "0", "-i",
        str(frame_dir / "frame_%05d.jpg"), "-i", str(AUDIO),
        "-vf", video_filter, "-af", audio_filter, "-t", f"{clip_duration:.3f}",
        "-r", str(FPS), "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(VIDEO)])

    probe = json.loads(run(["ffprobe", "-v", "error", "-show_entries",
        "stream=codec_name,codec_type,width,height", "-show_entries", "format=duration",
        "-of", "json", str(VIDEO)]))
    streams = probe.get("streams", [])
    video_stream = next((stream for stream in streams if stream.get("codec_type") == "video"), {})
    audio_stream = next((stream for stream in streams if stream.get("codec_type") == "audio"), {})
    if video_stream.get("codec_name") != "h264" or audio_stream.get("codec_name") != "aac" \
            or video_stream.get("width") != 1280 or video_stream.get("height") != 720:
        raise SystemExit("Rendered chapter failed H.264/AAC 1280x720 verification.")
    run(["ffmpeg", "-v", "error", "-i", str(VIDEO), "-f", "null", "-"])

    QA_DIR.mkdir(exist_ok=True)
    qa_frame = QA_DIR / "subtitle_review_transfer.jpg"
    transfer_time = int(event["tick"]) / FPS
    run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-ss",
        f"{transfer_time:.3f}", "-i", str(VIDEO), "-frames:v", "1", "-q:v", "2", str(qa_frame)])
    files = [NARRATION, AUDIO, SRT, ASS, VIDEO, qa_frame,
        GODOT_CAPTURE / "first_positive_qi_transfer.png", CAPTURE_REPORT]
    manifest = {
        "schema": "jianghu.b01.beiming_qi_transfer_media.v1",
        "voice": VOICE,
        "gameplay_duration_seconds": raw_duration,
        "voice_duration_seconds": voice_duration,
        "chapter_duration_seconds": float(probe["format"]["duration"]),
        "transfer_event": event,
        "candidate_state_before": before,
        "candidate_state_after": after,
        "sha256": {path.relative_to(ROOT).as_posix(): sha256(path) for path in files},
        "limits": capture["limits"],
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"success": True, "video": str(VIDEO), "srt": str(SRT),
        "audio": str(AUDIO), "duration_seconds": manifest["chapter_duration_seconds"],
        "transfer": event["qi_transfer"], "qi_gained": event["qi_gained"],
        "subtitle_review": str(qa_frame)}, indent=2))


if __name__ == "__main__":
    main()
