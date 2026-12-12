from __future__ import annotations

import asyncio
import hashlib
import json
import re
import shutil
import subprocess
import tempfile
import textwrap
from pathlib import Path

import edge_tts
from PIL import Image, ImageDraw, ImageFont


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
CAPTURE_DIR = ROOT / "godot/reports/next_stage/c01/ac37_38_playback_current_20261008"
CAPTURE_REPORT = CAPTURE_DIR / "capture_report.json"
VIDEO_PATH = OUT / "c01_ac37_38_walkthrough.mp4"
AUDIO_PATH = OUT / "narration_en-US-AriaNeural.mp3"
SRT_PATH = OUT / "subtitles_en.srt"
MANIFEST_PATH = OUT / "walkthrough_manifest.json"
NARRATION_DIR = OUT / "narration"
VOICE = "en-US-AriaNeural"
RATE = "+0%"
FPS = 30

SEGMENTS = [
    {
        "kind": "introduction",
        "files": ["ac37_01_contested_claim.png"],
        "text": (
            "This evidence chapter returns to the C01 Qinghe group fight, with five actors, pillars, "
            "and an exit. We trace AC-37 cell movement and AC-38 chained control using the current "
            "realtime kernel. Every image was captured inside the running Godot game."
        ),
    },
    {
        "kind": "same_tick_claim",
        "files": ["ac37_exit_motion_003.png", "ac37_exit_motion_006.png", "ac37_02_exit_occupied.png"],
        "text": (
            "Two allies claim the same escape cell on the same battle tick. Stable actor IDs settle "
            "the tie: the companion reserves the cell and crosses; the hero's request waits. When the "
            "companion arrives, the cell is occupied, so the waiting request receives a clear diagnostic."
        ),
    },
    {
        "kind": "escape_recovery",
        "files": ["ac37_03_exit_cleared.png", "ac37_04_exit_retry.png"],
        "text": (
            "The exit remains single-occupancy. After the companion escapes, its cell and reservation "
            "are removed. The hero can request that same cell on the next tick and claim it. The test "
            "also checks for unique occupancy and no ghost reservations at each step."
        ),
    },
    {
        "kind": "corridor_follow",
        "files": [
            "ac37_05_corridor_follow.png",
            "ac37_corridor_motion_022.png",
            "ac37_corridor_motion_024.png",
            "ac37_corridor_motion_026.png",
            "ac37_corridor_motion_028.png",
            "ac37_corridor_motion_030.png",
            "ac37_corridor_motion_032.png",
            "ac37_corridor_motion_034.png",
            "ac37_corridor_motion_036.png",
            "ac37_06_corridor_complete.png",
        ],
        "text": (
            "In a one-cell corridor, the hero leads while the companion follows. The companion waits "
            "until the next cell clears, then reserves the vacated cell. The trace ends with one "
            "occupied cell per character and no leftover reservation. This is a constrained route "
            "fixture, not broad pathfinding proof."
        ),
    },
    {
        "kind": "chained_control",
        "files": ["ac38_01_control_applied.png", "ac38_02_protected_damage.png"],
        "text": (
            "At kernel probe tick one, two stuns hit together with durations eight and twelve. The "
            "hero receives the longer twelve-tick stun, while the net's root lasts sixty ticks. At "
            "tick fourteen, active protection rejects a renewed stun and the existing root rejects "
            "stacking. Three hit points and the remaining poise still land."
        ),
    },
    {
        "kind": "limits",
        "files": ["ac38_02_protected_damage.png"],
        "text": (
            "The focused Godot GUT run passed eleven tests with six hundred sixty-six assertions "
            "across AC-34 through AC-38; its source-hashed report is linked in the capture report. This playback "
            "uses scripted commands and kernel calls. It does not establish ordinary-input usability, "
            "balance, independent player observations, or world encounter readiness."
        ),
    },
]


def run(args: list[str], *, cwd: Path | None = None) -> bytes:
    result = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
    if result.returncode:
        raise RuntimeError(
            f"command failed ({result.returncode}): {args[0]}\n"
            f"{result.stderr.decode('utf-8', errors='replace')[-4000:]}"
        )
    return result.stdout


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def probe_duration(path: Path) -> float:
    raw = run([
        shutil.which("ffprobe") or "ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(path),
    ])
    return float(raw.decode("utf-8").strip())


def srt_time(seconds: float) -> str:
    milliseconds = max(0, int(round(seconds * 1000)))
    hours, remainder = divmod(milliseconds, 3_600_000)
    minutes, remainder = divmod(remainder, 60_000)
    whole, millis = divmod(remainder, 1000)
    return f"{hours:02d}:{minutes:02d}:{whole:02d},{millis:03d}"


async def synthesize_segments(paths: list[Path]) -> None:
    for segment, path in zip(SEGMENTS, paths, strict=True):
        await edge_tts.Communicate(segment["text"], voice=VOICE, rate=RATE).save(str(path))


def load_font() -> ImageFont.FreeTypeFont:
    candidates = [Path("C:/Windows/Fonts/arial.ttf"), Path("C:/Windows/Fonts/segoeui.ttf")]
    for path in candidates:
        if path.exists():
            return ImageFont.truetype(str(path), 24)
    raise FileNotFoundError("No installed subtitle font found")


def add_caption(source: Image.Image, text: str, font: ImageFont.FreeTypeFont) -> Image.Image:
    frame = source.convert("RGBA")
    lines = textwrap.wrap(text, width=72, break_long_words=False, break_on_hyphens=False)
    line_height = 30
    panel_height = max(64, 20 + line_height * len(lines))
    top = frame.height - panel_height
    overlay = Image.new("RGBA", frame.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(overlay)
    draw.rectangle((0, top, frame.width, frame.height), fill=(5, 10, 12, 220))
    for index, line in enumerate(lines):
        bounds = draw.textbbox((0, 0), line, font=font, stroke_width=1)
        width = bounds[2] - bounds[0]
        x = max(20, (frame.width - width) // 2)
        y = top + 8 + index * line_height
        draw.text((x, y), line, font=font, fill=(255, 247, 220, 255),
                  stroke_width=1, stroke_fill=(0, 0, 0, 255))
    return Image.alpha_composite(frame, overlay).convert("RGB")


def caption_cues(text: str, duration: float) -> list[dict[str, float | str]]:
    sentences = [part.strip() for part in re.split(r"(?<=[.!?])\s+", text) if part.strip()]
    if not sentences:
        return [{"start": 0.0, "end": duration, "text": text}]
    weights = [max(1, len(sentence.split())) for sentence in sentences]
    total_words = sum(weights)
    cues = []
    cursor = 0.0
    for index, (sentence, words) in enumerate(zip(sentences, weights, strict=True)):
        end = duration if index == len(sentences) - 1 else cursor + duration * words / total_words
        cues.append({"start": cursor, "end": end, "text": sentence})
        cursor = end
    return cues


def unique_paths(segment: dict[str, str | list[str]], capture_by_name: dict[str, dict]) -> list[Path]:
    result: list[Path] = []
    seen_hashes: set[str] = set()
    for filename in segment["files"]:
        capture = capture_by_name.get(filename)
        if not capture:
            raise FileNotFoundError(f"capture missing from Godot report: {filename}")
        path = CAPTURE_DIR / filename
        if not path.exists() or sha256(path) != capture["sha256"]:
            raise RuntimeError(f"viewport image missing or hash mismatch: {filename}")
        if capture["sha256"] in seen_hashes:
            continue
        seen_hashes.add(capture["sha256"])
        result.append(path)
    if not result:
        raise RuntimeError(f"no unique viewport images for segment {segment['kind']}")
    return result


def build_video(audio_durations: list[float], visual_paths: list[list[Path]]) -> int:
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise FileNotFoundError("ffmpeg was not found")
    temp_video = OUT / "_c01_video_no_audio.mp4"
    command = [
        ffmpeg, "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24",
        "-s", "1280x720", "-r", str(FPS), "-i", "-", "-i", str(AUDIO_PATH),
        "-map", "0:v:0", "-map", "1:a:0", "-t", f"{sum(audio_durations):.3f}",
        "-c:v", "libx264", "-preset", "medium", "-crf", "22", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart",
        "-metadata", "title=C01 current-source AC-37 and AC-38 scripted gameplay walkthrough", str(temp_video),
    ]
    process = subprocess.Popen(command, cwd=OUT, stdin=subprocess.PIPE,
                               stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    assert process.stdin is not None
    font = load_font()
    cached_frames: dict[tuple[Path, str], bytes] = {}
    total_frames = 0
    try:
        for segment, duration, paths in zip(SEGMENTS, audio_durations, visual_paths, strict=True):
            frame_count = max(1, int(round(duration * FPS)))
            cues = caption_cues(segment["text"], duration)
            for local_index in range(frame_count):
                source_index = min(len(paths) - 1, int(local_index / frame_count * len(paths)))
                local_time = local_index / FPS
                caption = next((cue["text"] for cue in cues if cue["start"] <= local_time < cue["end"]),
                               cues[-1]["text"])
                path = paths[source_index]
                key = (path, str(caption))
                if key not in cached_frames:
                    with Image.open(path) as source:
                        cached_frames[key] = add_caption(source, str(caption), font).tobytes()
                process.stdin.write(cached_frames[key])
                total_frames += 1
        process.stdin.flush()
        process.stdin.close()
    except Exception:
        process.kill()
        process.wait()
        raise
    stderr = process.stderr.read() if process.stderr else b""
    exit_code = process.wait()
    if exit_code:
        raise RuntimeError(f"video encode failed ({exit_code}): {stderr.decode(errors='replace')[-4000:]}")
    shutil.move(temp_video, VIDEO_PATH)
    return total_frames


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    NARRATION_DIR.mkdir(parents=True, exist_ok=True)
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    if capture.get("git_head", "").startswith("unavailable"):
        raise RuntimeError("Godot capture report has no source revision")
    if capture.get("evidence_type") != "godot_viewport_scripted_ac37_ac38_playback":
        raise RuntimeError("Godot report is not the expected AC-37/38 viewport capture")
    if not capture["cases"]["AC-37"]["ok"] or not capture["cases"]["AC-38"]["ok"]:
        raise RuntimeError("Godot report does not show both acceptance traces completing")
    capture_by_name = {Path(item["file"]).name: item for item in capture["captures"]}
    visual_paths = [unique_paths(segment, capture_by_name) for segment in SEGMENTS]

    narration_paths = [NARRATION_DIR / f"scene_{index:02d}.mp3"
                       for index in range(1, len(SEGMENTS) + 1)]
    asyncio.run(synthesize_segments(narration_paths))
    durations = [probe_duration(path) for path in narration_paths]
    concat_file = OUT / "_audio_concat.txt"
    concat_file.write_text("".join(f"file '{path.as_posix()}'\n" for path in narration_paths),
                           encoding="utf-8")
    try:
        run([shutil.which("ffmpeg") or "ffmpeg", "-y", "-f", "concat", "-safe", "0",
             "-i", str(concat_file), "-c:a", "libmp3lame", "-q:a", "3", str(AUDIO_PATH)], cwd=OUT)
    finally:
        concat_file.unlink(missing_ok=True)
    total_frames = build_video(durations, visual_paths)

    offset = 0.0
    srt_blocks = []
    narration_records = []
    for index, (segment, duration) in enumerate(zip(SEGMENTS, durations, strict=True), start=1):
        cues = caption_cues(segment["text"], duration)
        for cue in cues:
            srt_blocks.append(
                f"{len(srt_blocks) + 1}\n"
                f"{srt_time(offset + cue['start'])} --> {srt_time(offset + cue['end'])}\n"
                f"{cue['text']}"
            )
        narration_records.append({
            "index": index,
            "kind": segment["kind"],
            "start_seconds": round(offset, 3),
            "end_seconds": round(offset + duration, 3),
            "duration_seconds": round(duration, 3),
            "text": segment["text"],
            "subtitle_cues": len(cues),
            "source_images": [path.name for path in visual_paths[index - 1]],
        })
        offset += duration
    SRT_PATH.write_text("\n\n".join(srt_blocks) + "\n", encoding="utf-8")

    manifest = {
        "schema_version": 1,
        "evidence_type": "godot_in_game_viewport_walkthrough_with_edge_tts_and_burned_subtitles",
        "source_revision": capture["git_head"],
        "capture_report": {
            "path": str(CAPTURE_REPORT.relative_to(ROOT)).replace("\\", "/"),
            "sha256": sha256(CAPTURE_REPORT),
            "capture_method": capture["capture_method"],
            "input_class": capture["input_class"],
            "viewport_resolution": capture["viewport_resolution"],
        },
        "builder": {"path": str(Path(__file__).resolve().relative_to(ROOT)).replace("\\", "/"),
                    "sha256": sha256(Path(__file__).resolve())},
        "duration_seconds": round(probe_duration(VIDEO_PATH), 3),
        "audio_duration_seconds": round(probe_duration(AUDIO_PATH), 3),
        "frame_count": total_frames,
        "fps": FPS,
        "voice": VOICE,
        "rate": RATE,
        "video": {"path": VIDEO_PATH.name, "sha256": sha256(VIDEO_PATH)},
        "audio": {"path": AUDIO_PATH.name, "sha256": sha256(AUDIO_PATH)},
        "subtitles": {"path": SRT_PATH.name, "sha256": sha256(SRT_PATH), "burned_in": True},
        "narration_segments": narration_records,
        "limits": capture["limits"],
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"video": str(VIDEO_PATH), "duration_seconds": manifest["duration_seconds"],
                      "audio_seconds": manifest["audio_duration_seconds"], "frames": total_frames,
                      "voice": VOICE, "video_sha256": manifest["video"]["sha256"]}, indent=2))


if __name__ == "__main__":
    main()
