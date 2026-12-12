from __future__ import annotations

import hashlib
import json
import re
import shutil
import subprocess
import textwrap
from pathlib import Path


ROOT = Path(__file__).resolve().parents[3]
OUT = Path(__file__).resolve().parent
CAPTURE = ROOT / "godot/reports/next_stage/b05_terminal_projectile_20261009/capture_report.json"
VIDEO = OUT / "terminal_projectile_drain_narrated.mp4"
AUDIO = OUT / "terminal_projectile_drain_edge_tts.mp3"
SUBTITLES = OUT / "terminal_projectile_drain_subtitles.srt"
ASS = OUT / "terminal_projectile_drain_burned_subtitles.ass"
MANIFEST = OUT / "evidence_manifest.json"
QA_OPENING = OUT / "qa_opening.jpg"
QA_IMPACT = OUT / "qa_impact.jpg"
NARRATION = (
    "This is a detached synthetic fixture using the C zero one content bundle, "
    "not a Qinghe world encounter. A projectile was already released when the rival "
    "fell, and the first result became player win. The live Godot battle session "
    "continues its physics ticks while that projectile remains in flight. At tick "
    "seven, it hits the hero and reduces health to zero. The projectile queue "
    "drains, while the first terminal result stays player win. This recording "
    "does not enter the world, save, settle a battle, or grant rewards."
)


def run(args: list[str]) -> str:
    result = subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True)
    return result.stdout.strip()


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def duration(path: Path) -> float:
    return float(run(["ffprobe", "-v", "error", "-show_entries", "format=duration",
                      "-of", "default=noprint_wrappers=1:nokey=1", str(path)]))


def ass_time(srt_time: str) -> str:
    hours, minutes, seconds = srt_time.split(":")
    whole, millis = seconds.split(",")
    return f"{int(hours)}:{minutes}:{whole}.{int(millis) // 10:02d}"


def write_burned_subtitles() -> None:
    header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 720
ScaledBorderAndShadow: yes
WrapStyle: 2

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,18,&H00FFFFFF,&H000000FF,&H00000000,&H99000000,1,0,1,2,0,8,80,80,0,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
    events = []
    for block in re.split(r"\n\s*\n", SUBTITLES.read_text(encoding="utf-8").strip()):
        lines = block.splitlines()
        start, end = lines[1].split(" --> ", maxsplit=1)
        caption = " ".join(lines[2:]).replace("{", "(").replace("}", ")")
        wrapped = r"\N".join(textwrap.wrap(caption, width=72))
        events.append(f"Dialogue: 0,{ass_time(start)},{ass_time(end)},Default,,0,0,0,,"
                      + r"{\an8\pos(640,138)}" + wrapped)
    ASS.write_text(header + "\n".join(events) + "\n", encoding="utf-8")


def main() -> None:
    for executable in ("edge-tts", "ffmpeg", "ffprobe"):
        if not shutil.which(executable):
            raise SystemExit(f"{executable} is not available on PATH")
    capture = json.loads(CAPTURE.read_text(encoding="utf-8"))
    if not capture.get("success") or capture.get("errors"):
        raise SystemExit("The Godot viewport capture must pass before narration")
    if not capture.get("candidate_only") or capture.get("world_entry_allowed"):
        raise SystemExit("Detached capture boundary is not pinned")
    samples = capture.get("samples", [])
    if [sample.get("tick") for sample in samples] != [6, 7, 8]:
        raise SystemExit("The three viewport stages do not match the expected drain")
    if capture.get("physics_observed_ticks") != [7, 8]:
        raise SystemExit("The session physics callback did not drive both drain ticks")
    if [sample.get("projectile_count") for sample in samples] != [1, 1, 0]:
        raise SystemExit("The viewport trace did not record a pending projectile drain")
    if [sample.get("projectile_view_fact_count") for sample in samples] != [1, 1, 0]:
        raise SystemExit("The rendered board did not project the pending projectile")
    if samples[-1].get("hero_hp") != 0 or samples[-1].get("terminal_result") != "player_win":
        raise SystemExit("The live terminal contact did not match the expected result")
    for relative, expected in capture.get("source_hashes", {}).items():
        source = ROOT / "godot" / relative
        if not source.is_file() or sha256(source) != expected:
            raise SystemExit(f"Capture source changed after recording: {source}")
    frame_dir = Path(capture["frame_directory"])
    frame_count = int(capture["frame_count"])
    if frame_count < 100:
        raise SystemExit("The in-game frame sequence is incomplete")
    for index in range(frame_count):
        if not (frame_dir / f"frame_{index:05d}.jpg").is_file():
            raise SystemExit(f"Missing in-game frame {index}")
    OUT.mkdir(parents=True, exist_ok=True)
    run(["edge-tts", "--voice", "en-US-AriaNeural", "--rate=-6%", "--text", NARRATION,
         "--write-media", str(AUDIO), "--write-subtitles", str(SUBTITLES)])
    write_burned_subtitles()
    spoken_seconds = duration(AUDIO)
    video_seconds = spoken_seconds + 2.0
    playback_fps = frame_count / video_seconds
    subtitle_relative = ASS.relative_to(ROOT).as_posix()
    run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-framerate",
         f"{playback_fps:.6f}", "-start_number", "0", "-i",
         str(frame_dir / "frame_%05d.jpg"), "-i", str(AUDIO),
         "-vf", f"scale=1280:720:flags=neighbor,setsar=1,format=yuv420p,"
                f"subtitles=filename={subtitle_relative}",
         "-af", "aresample=48000,aformat=sample_fmts=fltp:channel_layouts=stereo,"
                f"apad=pad_dur={video_seconds:.3f},atrim=duration={video_seconds:.3f}",
         "-t", f"{video_seconds:.3f}", "-r", "30", "-c:v", "libx264", "-preset",
         "medium", "-crf", "19", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a",
         "160k", "-ar", "48000", "-movflags", "+faststart", str(VIDEO)])
    run(["ffmpeg", "-v", "error", "-i", str(VIDEO), "-f", "null", "-"])
    for seconds, frame in ((4, QA_OPENING), (27, QA_IMPACT)):
        run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-ss", str(seconds),
             "-i", str(VIDEO), "-frames:v", "1", str(frame)])
    metadata = json.loads(run(["ffprobe", "-v", "error", "-show_streams", "-show_format",
                               "-of", "json", str(VIDEO)]))
    manifest = {
        "schema": "jianghu.b05.synthetic_terminal_projectile_walkthrough.v1",
        "candidate_only": True,
        "world_entry_allowed": False,
        "capture_method": capture["capture_method"],
        "step_path": capture["step_path"],
        "source_capture": str(CAPTURE.relative_to(ROOT)).replace("\\", "/"),
        "source_capture_sha256": sha256(CAPTURE),
        "video": str(VIDEO.relative_to(ROOT)).replace("\\", "/"),
        "video_sha256": sha256(VIDEO),
        "audio_sha256": sha256(AUDIO),
        "subtitles_sha256": sha256(SUBTITLES),
        "burned_subtitles_sha256": sha256(ASS),
        "qa_frames": [
            {"path": str(QA_OPENING.relative_to(ROOT)).replace("\\", "/"),
             "playback_seconds": 4, "sha256": sha256(QA_OPENING)},
            {"path": str(QA_IMPACT.relative_to(ROOT)).replace("\\", "/"),
             "playback_seconds": 27, "sha256": sha256(QA_IMPACT)},
        ],
        "viewport_frames": frame_count,
        "capture_frame_rate_cap": capture["capture_frame_rate_cap"],
        "playback_source_fps": round(playback_fps, 6),
        "playback_is_slow_motion": True,
        "narration_voice": "Edge TTS en-US-AriaNeural",
        "spoken_seconds": round(spoken_seconds, 3),
        "video_seconds": round(duration(VIDEO), 3),
        "streams": [{"codec_type": s.get("codec_type"), "codec_name": s.get("codec_name"),
                     "width": s.get("width"), "height": s.get("height"),
                     "r_frame_rate": s.get("r_frame_rate")}
                    for s in metadata["streams"]],
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"video": str(VIDEO), "seconds": manifest["video_seconds"],
                      "frames": frame_count, "playback_source_fps": playback_fps}, indent=2))


if __name__ == "__main__":
    main()
