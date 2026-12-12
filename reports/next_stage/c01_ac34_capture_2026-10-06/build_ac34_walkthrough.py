from __future__ import annotations

import asyncio
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

import edge_tts
from PIL import Image


OUT = Path(__file__).resolve().parent
FRAMES = OUT / "frames"
VOICE = "zh-CN-YunxiNeural"
RATE = "+20%"
NARRATION = (
    "飞针从英雄阵位发出，沿空道飞向网手。第4拍命中后，只有网手进入强控。"
    "刀手的动作仍在继续，并已命中同伴。"
)


def ffmpeg_paths() -> tuple[str, str]:
    ffmpeg = shutil.which("ffmpeg") or (
        r"C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe"
    )
    ffprobe = shutil.which("ffprobe") or str(Path(ffmpeg).with_name("ffprobe.exe"))
    return ffmpeg, ffprobe


def run(args: list[str]) -> str:
    return subprocess.run(args, cwd=OUT, check=True, capture_output=True, text=True).stdout


async def make_voice(path: Path) -> None:
    await edge_tts.Communicate(NARRATION, VOICE, rate=RATE).save(str(path))


def validate_readback() -> dict:
    readback = json.loads((OUT / "runtime_readback.json").read_text(encoding="utf-8"))
    assert readback["capture_method"] == "Godot ViewportTexture.get_image"
    assert readback["engine_time_scale"] == 1.0
    assert readback["viewport_size"] == [1280, 720]
    assert readback["captured_frames"] == 90
    assert readback["release_tick"] == 1 and readback["midflight_tick"] == 2
    assert readback["impact_tick"] == 4
    assert readback["continuous_tick_driver"] == \
        "RtBattleStep.step once per Godot physics frame"
    assert readback["session_auto_tick_disabled"] is True
    assert readback["impact_hold_after_resolve"] is True
    assert 0 <= readback["release_frame"] < readback["midflight_frame"] \
        < readback["impact_frame"] < readback["captured_frames"]
    assert len(readback["projectiles_after_release"]) == 1
    assert len(readback["projectiles_at_midflight"]) == 1
    assert readback["netter_phase_after_impact"] == "hard_cc"
    assert readback["blade_phase_after_impact"] == "active"
    assert readback["blade_action_id_after_impact"] == readback["blade_action_id"]
    assert readback["projectiles_after_impact"] == []
    assert readback["companion_hp_after_impact"] < readback["companion_hp_before"]
    return readback


def make_stills(readback: dict) -> None:
    choices = {
        "needle_released.jpg": readback["release_frame"],
        "needle_midflight.jpg": readback["midflight_frame"],
        "netter_control_blade_active.jpg": readback["impact_frame"],
    }
    for name, index in choices.items():
        image = Image.open(FRAMES / f"frame_{index:04d}.jpg").convert("RGB")
        image.save(OUT / name, quality=94)
    panels = [Image.open(OUT / name).convert("RGB") for name in choices]
    panel_width, panel_height = 426, 240
    sheet = Image.new("RGB", (panel_width * 3 + 16, panel_height + 8), "#101714")
    for index, panel in enumerate(panels):
        panel.thumbnail((panel_width, panel_height), Image.Resampling.LANCZOS)
        sheet.paste(panel, (4 + index * (panel_width + 4), 4))
    sheet.save(OUT / "contact_sheet.png", optimize=True)


def main() -> None:
    frames = sorted(FRAMES.glob("frame_*.jpg"))
    if len(frames) != 90 or any(frame.name != f"frame_{index:04d}.jpg"
                                for index, frame in enumerate(frames)):
        raise RuntimeError(f"expected 90 contiguous Godot viewport frames, got {len(frames)}")
    readback = validate_readback()
    make_stills(readback)

    ffmpeg, ffprobe = ffmpeg_paths()
    narration_path = OUT / "narration.mp3"
    asyncio.run(make_voice(narration_path))
    probe = json.loads(run([
        ffprobe, "-v", "error", "-show_entries", "format=duration", "-of", "json",
        str(narration_path),
    ]))
    narration_seconds = float(probe["format"]["duration"])
    cue_1_end = min(2.1, max(1.0, narration_seconds * 0.43))
    end_ms = round((narration_seconds + 0.1) * 1000)

    def timestamp(ms: int) -> str:
        hours, rem = divmod(ms, 3_600_000)
        minutes, rem = divmod(rem, 60_000)
        seconds, millis = divmod(rem, 1000)
        return f"{hours:02}:{minutes:02}:{seconds:02},{millis:03}"

    subtitle_path = OUT / "subtitles.srt"
    subtitle_path.write_text(
        "\ufeff1\n00:00:00,000 --> " + timestamp(round(cue_1_end * 1000))
        + "\n飞针释放，刀手同时出招。\n\n2\n"
        + timestamp(round(cue_1_end * 1000)) + " --> " + timestamp(end_ms)
        + "\n飞针命中网手并使其受控；刀手仍在行动。\n",
        encoding="utf-8",
    )

    output = OUT / "ac34_target_local_projectile_control.mp4"
    subtitle_filter = (
        "tpad=stop_mode=clone:stop_duration=%.3f," % (narration_seconds + 0.8)
        + "subtitles=subtitles.srt:force_style='FontName=Microsoft YaHei,"
        "FontSize=22,Outline=2,Shadow=0.5,Alignment=2,MarginV=24'"
    )
    run([
        ffmpeg, "-y", "-v", "error", "-framerate", "60", "-start_number", "0",
        "-i", "frames/frame_%04d.jpg", "-i", str(narration_path), "-vf", subtitle_filter,
        "-c:v", "libx264", "-preset", "fast", "-crf", "18", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "160k", "-shortest", "-movflags", "+faststart",
        "-metadata", "comment=Godot viewport at 1x; continuous RT physics-step AC-34 test trace; impact held for narration",
        str(output),
    ])

    voice_fingerprint = hashlib.sha256(json.dumps({
        "voice": VOICE, "rate": RATE, "text": NARRATION,
    }, ensure_ascii=False, sort_keys=True).encode("utf-8")).hexdigest()
    (OUT / "voice_source.sha256").write_text(voice_fingerprint + "\n", encoding="ascii")
    manifest = {
        "video": output.name,
        "runtime_readback": "runtime_readback.json",
        "live_godot_frames": 90,
        "live_capture_fps": 60,
        "engine_time_scale": 1.0,
        "viewport_size": readback["viewport_size"],
        "capture_method": readback["capture_method"],
        "kernel_tick_states": {
            "release": readback["release_tick"],
            "midflight": readback["midflight_tick"],
            "impact": readback["impact_tick"],
        },
        "event_frames": {
            "release": readback["release_frame"],
            "midflight": readback["midflight_frame"],
            "impact": readback["impact_frame"],
        },
        "kernel_step_driver": readback["continuous_tick_driver"],
        "normal_speed_kernel_stepping": True,
        "impact_hold_after_resolve": True,
        "synthetic_scenario": True,
        "session_auto_tick_disabled": True,
        "voice": VOICE,
        "voice_rate": RATE,
        "voice_seconds": round(narration_seconds, 3),
        "subtitle": subtitle_path.name,
        "caption_burned_in": True,
        "actor_status_stills": [
            "netter_hard_cc_actor_card.png",
            "blade_active_actor_card.png",
        ],
    }
    (OUT / "video_manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(json.dumps({
        "video": str(output), "voice_seconds": round(narration_seconds, 3),
        "frames": len(frames), "projectile_midflight": readback["projectiles_at_midflight"],
        "netter": readback["netter_phase_after_impact"],
        "blade": readback["blade_phase_after_impact"],
    }, ensure_ascii=False))


if __name__ == "__main__":
    main()
