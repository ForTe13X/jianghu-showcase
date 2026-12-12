from __future__ import annotations

import asyncio
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

import edge_tts


OUT = Path(__file__).resolve().parent
FRAMES = OUT / "frames"
VOICE = "zh-CN-YunxiNeural"
RATE = "+20%"
CAPTURED_SOURCE_FRAMES = 90
SOURCE_CAPTURE_DIRECTORY = (
    r"C:\Users\Administrator\AppData\Roaming\Godot\app_userdata\Jianghu"
    r"\ac35_viewport_frames_fixed"
)
NARRATION = (
    "弓手已经释放穿心箭。第27拍遭强控打断，箭仍继续飞行。"
    "第31拍，飞箭命中，英雄生命从120降至106。"
)
CAPTION = (
    "第27拍：弓手遭强控打断，已释放的箭继续飞行。\\N"
    "第31拍：箭命中，英雄生命从120降至106。"
)


def ffmpeg_paths() -> tuple[str, str]:
    ffmpeg = shutil.which("ffmpeg") or (
        r"C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe"
    )
    ffprobe = shutil.which("ffprobe") or str(Path(ffmpeg).with_name("ffprobe.exe"))
    return ffmpeg, ffprobe


def run(args: list[str], *, cwd: Path = OUT) -> str:
    return subprocess.run(args, cwd=cwd, check=True, capture_output=True, text=True).stdout


async def make_voice(path: Path) -> None:
    last_error: Exception | None = None
    for attempt in range(3):
        try:
            await edge_tts.Communicate(NARRATION, VOICE, rate=RATE).save(str(path))
            return
        except Exception as error:  # network service may briefly refuse a request
            last_error = error
            await asyncio.sleep(0.75 * (attempt + 1))
    raise RuntimeError("Edge TTS generation failed") from last_error


def main() -> None:
    frames = sorted(FRAMES.glob("frame_*.jpg"))
    if len(frames) < 32:
        raise RuntimeError(f"expected at least 32 Godot viewport frames, got {len(frames)}")
    for index, frame in enumerate(frames[:32]):
        if frame.name != f"frame_{index:04d}.jpg":
            raise RuntimeError(f"frame sequence is not contiguous at {frame.name}")

    ffmpeg, ffprobe = ffmpeg_paths()
    narration_path = OUT / "narration.mp3"
    asyncio.run(make_voice(narration_path))
    probe = json.loads(run([
        ffprobe, "-v", "error", "-show_entries", "format=duration", "-of", "json",
        str(narration_path),
    ]))
    narration_seconds = float(probe["format"]["duration"])
    subtitle_path = OUT / "subtitles.srt"
    end_ms = round((narration_seconds + 0.20) * 1000)
    hours, remainder = divmod(end_ms, 3_600_000)
    minutes, remainder = divmod(remainder, 60_000)
    seconds, millis = divmod(remainder, 1000)
    subtitle_end = f"{hours:02}:{minutes:02}:{seconds:02},{millis:03}"
    subtitle_path.write_text(
        "\ufeff1\n00:00:00,000 --> " + subtitle_end + "\n" + CAPTION.replace("\\N", "\n") + "\n",
        encoding="utf-8",
    )

    # The first 32 images are the 1x live interval through tick 31. The final
    # impact image holds while the short Edge TTS cue finishes.
    output = OUT / "ac35_released_arrow_survives_interrupt.mp4"
    subtitle_filter = (
        "trim=end_frame=32,setpts=PTS-STARTPTS,"
        f"tpad=stop_mode=clone:stop_duration={narration_seconds + 1.0:.3f},"
        "subtitles=subtitles.srt:force_style='FontName=Microsoft YaHei,"
        "FontSize=22,Outline=2,Shadow=0.5,Alignment=2,MarginV=24'"
    )
    run([
        ffmpeg, "-y", "-v", "error", "-framerate", "60", "-start_number", "0",
        "-i", "frames/frame_%04d.jpg", "-i", str(narration_path), "-vf", subtitle_filter,
        "-c:v", "libx264", "-preset", "fast", "-crf", "18", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "160k", "-shortest", "-movflags", "+faststart",
        "-metadata", "comment=Godot viewport capture at Engine.time_scale 1.0; synthetic AC-35 setup",
        str(output),
    ])

    voice_fingerprint = hashlib.sha256(
        json.dumps({"voice": VOICE, "rate": RATE, "text": NARRATION},
                   ensure_ascii=False, sort_keys=True).encode("utf-8")
    ).hexdigest()
    (OUT / "voice_source.sha256").write_text(voice_fingerprint + "\n", encoding="ascii")
    (OUT / "video_manifest.json").write_text(json.dumps({
        "video": output.name,
        "live_godot_frames": 32,
        "captured_source_frames": CAPTURED_SOURCE_FRAMES,
        "retained_source_frames": len(frames),
        "source_capture_directory": SOURCE_CAPTURE_DIRECTORY,
        "live_capture_fps": 60,
        "engine_time_scale": 1.0,
        "held_impact_frame_for_narration": True,
        "voice": VOICE,
        "voice_rate": RATE,
        "voice_seconds": round(narration_seconds, 3),
        "subtitle": subtitle_path.name,
        "caption_burned_in": True,
    }, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "video": str(output),
        "voice_seconds": round(narration_seconds, 3),
        "frames": len(frames),
    }, ensure_ascii=False))


if __name__ == "__main__":
    main()
