from __future__ import annotations

import asyncio
import hashlib
import json
import shutil
import subprocess
import tempfile
import textwrap
from pathlib import Path

import edge_tts
from PIL import Image, ImageDraw, ImageFont


OUT = Path(__file__).resolve().parent
CAPTURE_REPORT = OUT / "video_capture_report.json"
UI_CAPTURE_REPORT = OUT / "ui_input_capture_report.json"
PROJECT_ROOT = OUT.parents[3]
VIDEO_PATH = OUT / "ac36_same_seed_policy_walkthrough.mp4"
AUDIO_PATH = OUT / "narration_zh-CN-YunxiNeural.mp3"
SRT_PATH = OUT / "subtitles_zh-CN.srt"
MANIFEST_PATH = OUT / "walkthrough_manifest.json"
VOICE = "zh-CN-YunxiNeural"
RATE = "+0%"
FPS = 30

SEGMENTS = [
    {
        "kind": "intro",
        "text": "这是同一个两对三切磋场景的同 seed 对照。两边使用相同开局、同一战斗编号和 seed 八一一，只改变同伴的方针。",
    },
    {
        "kind": "focus_order",
        "text": "第一条路线先在同伴方针面板选择集火，并指定网手。下达后再观察路线和承伤如何变化。",
    },
    {
        "kind": "focus_target",
        "text": "先看聚焦网手。下达后，同伴沿底线接近网手。少侠和其他敌人仍按各自节奏行动，观察这次推进如何改变战场位置。",
    },
    {
        "kind": "withdraw_order",
        "text": "现在恢复相同开局，在同伴方针面板选择撤退到零五。下达后观察同伴移到边缘，队伍承受方式随之改变。",
    },
    {
        "kind": "withdraw",
        "text": "现在恢复相同开局，改为撤退到零五。同伴远离敌人，少侠仍留在战线承受压力。接下来比较两条路线最终的伤害和承伤。",
    },
    {
        "kind": "comparison",
        "text": "二百四十步后，聚焦使同伴对网手造成十点伤害，少侠和同伴分别承受十二点与十点；撤退让同伴保持九十点生命并造成零伤害，二十点伤害全部由少侠承受。路线、压力分配和伤害共同构成取舍。",
    },
    {
        "kind": "limits",
        "text": "这是固定 seed 的脚本化复现，画面由 Godot 游戏内视口连续采样。它不是独立玩家测试，也不能单独证明游戏平衡或真实世界切磋已经接入。",
    },
]


def run(args: list[str], *, cwd: Path | None = None, input_bytes: bytes | None = None) -> bytes:
    result = subprocess.run(args, cwd=cwd, input=input_bytes, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, check=False)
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


def probe_stream_duration(path: Path, selector: str) -> float:
    raw = run([
        shutil.which("ffprobe") or "ffprobe", "-v", "error", "-select_streams", selector,
        "-show_entries", "stream=duration", "-of", "default=noprint_wrappers=1:nokey=1",
        str(path),
    ])
    return float(raw.decode("utf-8").strip())


async def synthesize_segments(paths: list[Path]) -> None:
    for segment, path in zip(SEGMENTS, paths, strict=True):
        communicator = edge_tts.Communicate(segment["text"], voice=VOICE, rate=RATE)
        await communicator.save(str(path))


def srt_time(seconds: float) -> str:
    milliseconds = max(0, int(round(seconds * 1000)))
    hours, remainder = divmod(milliseconds, 3_600_000)
    minutes, remainder = divmod(remainder, 60_000)
    whole, millis = divmod(remainder, 1000)
    return f"{hours:02d}:{minutes:02d}:{whole:02d},{millis:03d}"


def subtitle_lines(text: str) -> list[str]:
    wrapped: list[str] = []
    for sentence in textwrap.wrap(text, width=26, break_long_words=True, break_on_hyphens=False):
        wrapped.append(sentence)
    return wrapped or [text]


def load_caption_font() -> ImageFont.FreeTypeFont:
    candidates = [
        Path("C:/Windows/Fonts/msyh.ttc"),
        Path("C:/Windows/Fonts/simhei.ttf"),
        Path("C:/Windows/Fonts/arial.ttf"),
    ]
    for path in candidates:
        if path.exists():
            return ImageFont.truetype(str(path), 30)
    raise FileNotFoundError("No installed Chinese subtitle font found")


def add_burned_caption(source: Image.Image, text: str, font: ImageFont.FreeTypeFont) -> Image.Image:
    frame = source.convert("RGBA")
    lines = subtitle_lines(text)
    overlay = Image.new("RGBA", frame.size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(overlay)
    line_height = 40
    panel_height = max(72, 28 + line_height * len(lines))
    top = frame.height - panel_height
    draw.rectangle((0, top, frame.width, frame.height), fill=(5, 10, 12, 205))
    for index, line in enumerate(lines):
        bounds = draw.textbbox((0, 0), line, font=font, stroke_width=1)
        width = bounds[2] - bounds[0]
        x = max(18, (frame.width - width) // 2)
        y = top + 10 + index * line_height
        draw.text((x, y), line, font=font, fill=(255, 247, 220, 255),
                  stroke_width=1, stroke_fill=(0, 0, 0, 255))
    return Image.alpha_composite(frame, overlay).convert("RGB")


def read_frame_paths(branch: dict) -> list[Path]:
    directory = Path(branch["frame_directory"])
    frames = sorted(directory.glob("*.png"))
    if len(frames) != int(branch["frame_count"]):
        raise RuntimeError(
            f"frame count mismatch for {branch['policy']}: "
            f"report={branch['frame_count']} found={len(frames)}"
        )
    return frames


def visual_sources(kind: str, focus: list[Path], withdraw: list[Path],
                   ui_orders: dict[str, Path]) -> list[Path]:
    if kind == "intro":
        return [focus[0]]
    if kind == "focus_order":
        return [ui_orders["focus_target"]]
    if kind == "focus_target":
        return focus
    if kind == "withdraw_order":
        return [ui_orders["withdraw"]]
    if kind == "withdraw":
        return withdraw
    if kind == "comparison":
        return [focus[-1], withdraw[-1]]
    if kind == "limits":
        return [withdraw[-1]]
    raise ValueError(kind)


def build_video(audio_durations: list[float], source_lists: list[list[Path]],
                font: ImageFont.FreeTypeFont) -> None:
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise FileNotFoundError("ffmpeg was not found")
    total_duration = sum(audio_durations)
    total_frames = sum(max(1, int(round(duration * FPS))) for duration in audio_durations)
    temp_video = OUT / "_ac36_video_no_audio.mp4"
    command = [
        ffmpeg, "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1280x720",
        "-r", str(FPS), "-i", "-", "-i", str(AUDIO_PATH),
        "-map", "0:v:0", "-map", "1:a:0", "-t", f"{total_duration:.3f}",
        "-c:v", "libx264", "-preset", "medium", "-crf", "22", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart",
        "-metadata", "title=C01 AC-36 same-seed companion policy walkthrough",
        str(temp_video),
    ]
    process = subprocess.Popen(command, cwd=OUT, stdin=subprocess.PIPE,
                               stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    assert process.stdin is not None
    global_frame = 0
    try:
        for segment, duration, paths in zip(SEGMENTS, audio_durations, source_lists, strict=True):
            frame_count = max(1, int(round(duration * FPS)))
            for local_index in range(frame_count):
                source_index = min(len(paths) - 1, int(local_index / frame_count * len(paths)))
                with Image.open(paths[source_index]) as source:
                    captioned = add_burned_caption(source, segment["text"], font)
                process.stdin.write(captioned.tobytes())
                global_frame += 1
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
    if global_frame < total_frames:
        raise RuntimeError(f"video frame generation stopped early: {global_frame}/{total_frames}")
    shutil.move(temp_video, VIDEO_PATH)


def main() -> None:
    capture = json.loads(CAPTURE_REPORT.read_text(encoding="utf-8"))
    ui_capture = json.loads(UI_CAPTURE_REPORT.read_text(encoding="utf-8"))
    if not capture.get("same_initial_state"):
        raise RuntimeError("the Godot report does not prove identical initial states")
    if not ui_capture.get("same_initial_state") \
            or ui_capture.get("initial_state_sha256") != capture.get("initial_state_sha256"):
        raise RuntimeError("the order-control captures do not share the walkthrough's initial state")
    focus_paths = read_frame_paths(capture["focus_target"])
    withdraw_paths = read_frame_paths(capture["withdraw"])
    if len(focus_paths) != len(withdraw_paths):
        raise RuntimeError("the paired branches must have matching viewport sample counts")
    for branch, paths in [(capture["focus_target"], focus_paths),
                          (capture["withdraw"], withdraw_paths)]:
        if not paths:
            raise RuntimeError(f"no viewport frames found for {branch['policy']}")
        if sha256(paths[0]) != branch["first_frame"]["sha256"]:
            raise RuntimeError(f"first viewport frame hash mismatch for {branch['policy']}")
        if sha256(paths[-1]) != branch["last_frame"]["sha256"]:
            raise RuntimeError(f"last viewport frame hash mismatch for {branch['policy']}")

    ui_order_paths: dict[str, Path] = {}
    for policy in ["focus_target", "withdraw"]:
        branch = ui_capture["branches"][policy]
        if not branch.get("ok") or branch.get("initial_state_sha256") != capture["initial_state_sha256"]:
            raise RuntimeError(f"order-control branch is not pinned to the same state: {policy}")
        screenshot = branch["captures"]["after_order"]
        path = PROJECT_ROOT / screenshot["file"]
        if not path.exists() or sha256(path) != screenshot["sha256"]:
            raise RuntimeError(f"order-control viewport image hash mismatch for {policy}")
        ui_order_paths[policy] = path

    with tempfile.TemporaryDirectory(prefix="jianghu_ac36_tts_") as temp_name:
        temp_dir = Path(temp_name)
        narration_segments = [temp_dir / f"scene_{i + 1:02d}.mp3" for i in range(len(SEGMENTS))]
        asyncio.run(synthesize_segments(narration_segments))
        durations = [probe_duration(path) for path in narration_segments]
        concat_file = OUT / "_narration_concat.txt"
        concat_file.write_text("".join(f"file '{path.as_posix()}'\n" for path in narration_segments),
                               encoding="utf-8")
        try:
            run([shutil.which("ffmpeg") or "ffmpeg", "-y", "-f", "concat", "-safe", "0",
                 "-i", str(concat_file), "-c:a", "libmp3lame", "-q:a", "3", str(AUDIO_PATH)], cwd=OUT)
        finally:
            concat_file.unlink(missing_ok=True)
        font = load_caption_font()
        source_lists = [visual_sources(segment["kind"], focus_paths, withdraw_paths, ui_order_paths)
                        for segment in SEGMENTS]
        build_video(durations, source_lists, font)

    offset = 0.0
    srt_blocks: list[str] = []
    segment_records = []
    for index, (segment, duration) in enumerate(zip(SEGMENTS, durations, strict=True), start=1):
        srt_blocks.append(
            f"{index}\n{srt_time(offset)} --> {srt_time(offset + duration)}\n{segment['text']}"
        )
        segment_records.append({
            "index": index,
            "kind": segment["kind"],
            "start_seconds": round(offset, 3),
            "end_seconds": round(offset + duration, 3),
            "duration_seconds": round(duration, 3),
            "text": segment["text"],
        })
        offset += duration
    SRT_PATH.write_text("\n\n".join(srt_blocks) + "\n", encoding="utf-8")
    manifest = {
        "schema_version": 1,
        "evidence_type": "continuous_godot_viewport_recording_with_edge_tts_and_burned_subtitles",
        "capture_report": str(CAPTURE_REPORT.relative_to(OUT.parents[4])).replace("\\", "/"),
        "capture_report_sha256": sha256(CAPTURE_REPORT),
        "builder_script": {
            "path": str(Path(__file__).resolve().relative_to(OUT.parents[4])).replace("\\", "/"),
            "sha256": sha256(Path(__file__).resolve()),
        },
        "ui_capture_report": {
            "path": str(UI_CAPTURE_REPORT.relative_to(OUT.parents[4])).replace("\\", "/"),
            "sha256": sha256(UI_CAPTURE_REPORT),
            "input_class": ui_capture["input_class"],
            "ordinary_human_input": ui_capture["ordinary_human_input"],
            "order_panel_images": {
                policy: ui_capture["branches"][policy]["captures"]["after_order"]
                for policy in ["focus_target", "withdraw"]
            },
        },
        "initial_state_sha256": capture["initial_state_sha256"],
        "same_initial_state": capture["same_initial_state"],
        "frame_count_per_branch": len(focus_paths),
        "frame_sampling": "Godot game viewport image after every second reducer step, with terminal branch frame retained",
        "nominal_output_fps": FPS,
        "duration_seconds": round(probe_duration(VIDEO_PATH), 3),
        "audio_duration_seconds": round(probe_duration(AUDIO_PATH), 3),
        "video_stream_duration_seconds": round(probe_stream_duration(VIDEO_PATH, "v:0"), 3),
        "audio_stream_duration_seconds": round(probe_stream_duration(VIDEO_PATH, "a:0"), 3),
        "voice": VOICE,
        "rate": RATE,
        "video": {"path": VIDEO_PATH.name, "sha256": sha256(VIDEO_PATH)},
        "audio": {"path": AUDIO_PATH.name, "sha256": sha256(AUDIO_PATH)},
        "subtitles": {"path": SRT_PATH.name, "sha256": sha256(SRT_PATH), "burned_in": True},
        "narration_segments": segment_records,
        "branches": {
            "focus_target": {key: capture["focus_target"][key] for key in [
                "combat_tick", "completed_steps", "companion_route", "companion_damage_to_netter",
                "incoming_damage", "actors", "frame_count"]},
            "withdraw": {key: capture["withdraw"][key] for key in [
                "combat_tick", "completed_steps", "companion_route", "companion_damage_to_netter",
                "incoming_damage", "actors", "frame_count"]},
        },
        "limitations": [
            "Both policies use scripted deterministic RtBattleStep commands at seed 811; this is not independent human input.",
            "Order panels show live C01 widgets, but the capture runner activates the IssueButton pressed signal and sets widget selections programmatically; OS pointer hit testing is not exercised.",
            "This fixed-seed comparison demonstrates routes and pressure distribution, not balance or win rates.",
            "The footage is from the isolated C01 combat lab; B01 world geometry and entry remain blocked."
        ],
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "video": str(VIDEO_PATH),
        "video_sha256": manifest["video"]["sha256"],
        "duration_seconds": manifest["duration_seconds"],
        "audio_duration_seconds": manifest["audio_duration_seconds"],
        "frame_count_per_branch": len(focus_paths),
        "subtitle": str(SRT_PATH),
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
