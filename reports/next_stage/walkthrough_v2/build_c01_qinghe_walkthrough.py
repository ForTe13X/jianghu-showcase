"""Build a narrated, subtitled MP4 from the Godot viewport capture."""

from __future__ import annotations

import argparse
import asyncio
import hashlib
import json
import os
import subprocess
import time
import wave
from pathlib import Path

import edge_tts


OUT = Path(__file__).resolve().parent
VOICE = "zh-CN-YunxiNeural"
RATE = "+20%"
LINES = [
    "本片展示的是行者江湖实时战斗实验室的 C 零一群战场景，使用了刚接入的清河石桥环境美术。它仍是独立原型，不是已经接入世界存档的正式遭遇。",
    "棋盘保留八乘七格。三根石柱仍在原阻挡坐标，出口在右上角；水边、竹林、灯笼和门楼只做环境表达，不进入碰撞判定。",
    "镜头先从五张候选牌里选三张。录制脚本通过牌面控件的信号完成选择，再发出确认信号；这是可重复的合成输入。",
    "确认以后，少侠、同伴、刀手、弩手和网手进入同一块战盘。角色标记仍压在地砖上层，所以读位置不需要依赖地图贴图。",
    "这次录制把少侠切到托管，让规则内的自动策略继续行动。控制模式切换仍通过场景注册的 rt09_mode 输入动作进入会话。",
    "为了让长镜头看得清楚，录制把游戏时间缩到百分之十五。画面按每秒十帧取样；这只是播放节奏设置，不作为普通速度或平衡证据。",
    "出口附近要留心路径。石柱仍是原阻挡格，会让近身路线与弩箭直线有取舍；水与竹篱都留在战盘之外。",
    "敌方刀手会逼近并寻找攻击窗口。每个动作仍有自己的起手、有效、收招与恢复阶段，其他角色的时间同时前进。",
    "弩手从远处发射直线投射物。箭一旦进入飞行记录，就按内核处理；发射者之后受到控制不会回滚已发出的箭。",
    "网手的飞网也是独立投射物。只有合法命中时才申请定时定身；这个场景里持续时间使用已选定的每个旧战斗回合三十个实时 tick 起步值。",
    "角色受到控制后，行动窗口和移动资格由战斗状态维护。这里记录的是画面观察，不替代已经单独运行的规则测试。",
    "同伴也有自己的生命、格子和出手节奏。跟随、牵制、保护或撤退方针会改变压力分配，不能被当作一条免费的伤害加成。",
    "卡序让玩家在快招、打断、伤害与射程之间作选择。固定中位伤害映射是当前获准的构筑实验策略，旧方差不会被偷偷带入实时随机流。",
    "地砖用低对比石缝和少量磨损。录制从 Godot 运行中的 Viewport 取帧，再缩放到六百四十乘三百六十；没有使用桌面录屏。",
    "本片可用于查看新环境与现有战盘叠加、角色站位和自动战斗画面。它不证明普通玩家输入体验、完整遭遇胜率或世界切磋已经接通。",
    "B 零一的真实角色构筑映射仍有目标拓扑、身法属性、韧性和完整牌组等阻塞项。没有这些映射完成前，世界入口继续关闭。",
    "下一步会沿着真实构筑映射和持久化切磋链继续推进，再补完可重复的长流程实战演示。当前素材与字幕都保留了合成输入和验证边界。",
]


def probe_duration(path: Path) -> float:
    result = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "json", str(path)],
        check=True,
        capture_output=True,
        text=True,
    )
    return float(json.loads(result.stdout)["format"]["duration"])


def decode_pcm(path: Path) -> bytes:
    return subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(path), "-f", "s16le", "-ac", "1", "-ar", "48000", "pipe:1"],
        check=True,
        capture_output=True,
    ).stdout


def stamp(seconds: float) -> str:
    millis = round(seconds * 1000)
    hours, millis = divmod(millis, 3_600_000)
    minutes, millis = divmod(millis, 60_000)
    secs, millis = divmod(millis, 1000)
    return f"{hours:02}:{minutes:02}:{secs:02},{millis:03}"


async def generate_voice() -> dict[str, object]:
    durations: list[float] = []
    segments: list[Path] = []
    source_fingerprint = hashlib.sha256(json.dumps(
        {"voice": VOICE, "rate": RATE, "lines": LINES}, ensure_ascii=False, sort_keys=True
    ).encode("utf-8")).hexdigest()
    fingerprint_path = OUT / "voice_source.sha256"
    regenerate = not fingerprint_path.exists() or fingerprint_path.read_text(encoding="ascii").strip() != source_fingerprint
    for index, line in enumerate(LINES, start=1):
        segment = OUT / f"voice_{index:02}.mp3"
        if regenerate or not segment.exists() or segment.stat().st_size == 0:
            for attempt in range(3):
                try:
                    await edge_tts.Communicate(line, VOICE, rate=RATE).save(str(segment))
                    break
                except Exception:
                    if attempt == 2:
                        raise
                    time.sleep(0.75 * (attempt + 1))
        segments.append(segment)
        durations.append(probe_duration(segment))
    fingerprint_path.write_text(source_fingerprint + "\n", encoding="ascii")
    silence = bytes(48_000 * 2 * 35 // 100)
    pcm_parts: list[bytes] = []
    durations.clear()
    for index, segment in enumerate(segments):
        pcm = decode_pcm(segment)
        durations.append(len(pcm) / (48_000 * 2))
        pcm_parts.append(pcm)
        if index + 1 < len(segments):
            pcm_parts.append(silence)
    # Match the subtitle timeline's final gap so muxing does not drop the last
    # mov_text cue at the audio EOF boundary.
    pcm_parts.append(silence)
    pcm_path = OUT / "narration_pcm.wav"
    with wave.open(str(pcm_path), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(48_000)
        wav.writeframes(b"".join(pcm_parts))
    voice = OUT / "narration.mp3"
    subprocess.run(
        ["ffmpeg", "-y", "-v", "error", "-i", str(pcm_path), "-c:a", "libmp3lame", "-b:a", "128k", str(voice)],
        check=True,
    )
    pcm_path.unlink()
    cursor = 0.0
    cues: list[str] = []
    for index, (line, duration) in enumerate(zip(LINES, durations), start=1):
        start = cursor
        end = cursor + duration
        cues.extend([str(index), f"{stamp(start)} --> {stamp(end)}", line, ""])
        cursor = end + 0.35
    subtitles = OUT / "subtitles.srt"
    subtitles.write_text("\n".join(cues), encoding="utf-8-sig")
    return {
        "voice": VOICE,
        "sentences": len(LINES),
        "spoken_seconds": round(sum(durations), 2),
        "timeline_seconds": round(cursor, 2),
        "audio": str(voice),
        "subtitles": str(subtitles),
    }


def build_video(frames: Path) -> dict[str, object]:
    pattern = str(frames / "frame_%06d.jpg")
    output = OUT / "c01_qinghe_group_decisions_walkthrough_v2.mp4"
    filter_text = (
        "tpad=stop_mode=clone:stop_duration=0.5,scale=1280:720:flags=neighbor,"
        "subtitles=subtitles.srt:force_style='FontName=Microsoft YaHei,FontSize=24,"
        "Outline=2,Shadow=0,MarginV=28'"
    )
    subprocess.run(
        [
            "ffmpeg", "-y", "-v", "error", "-framerate", "10", "-start_number", "1",
            "-i", pattern, "-i", "narration.mp3",
            "-map", "0:v:0", "-map", "1:a:0", "-vf", filter_text,
            "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-r", "10",
            "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k",
            "-shortest", "-metadata", "title=C01 Qinghe group decisions walkthrough v2",
            "-metadata", "comment=Godot in-game viewport capture; scripted input; see capture manifest",
            str(output),
        ],
        check=True,
        cwd=OUT,
    )
    return {"video": str(output), "duration_seconds": round(probe_duration(output), 2), "bytes": output.stat().st_size}


async def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--frames", type=Path, default=None, help="directory containing frame_000001.jpg etc.")
    parser.add_argument("--voice-only", action="store_true", help="generate Edge-TTS audio and SRT without rendering the video")
    args = parser.parse_args()
    if args.voice_only:
        voice = await generate_voice()
        print(json.dumps(voice, ensure_ascii=False, indent=2))
        return
    frames = args.frames or Path(os.environ.get("JIANGHU_C01_FRAME_DIR", ""))
    if args.frames is None and not os.environ.get("JIANGHU_C01_FRAME_DIR"):
        raise SystemExit("Pass --frames or set JIANGHU_C01_FRAME_DIR to the Godot user:// frame directory")
    if not frames.is_dir():
        raise SystemExit(f"Godot frame directory not found: {frames}")
    if not any(frames.glob("frame_*.jpg")):
        raise SystemExit(f"No captured Godot frames in: {frames}")
    voice = await generate_voice()
    video = build_video(frames)
    manifest = {"capture_route": "Godot Viewport texture sampled in-game by C01 walkthrough runner",
                "capture_manifest": "../../../godot/reports/next_stage/c01_qinghe_walkthrough_v2_capture.json",
                "engine_settings": {"sample_fps": 10, "output_resolution": [1280, 720],
                                    "capture_resolution": [640, 360], "nearest_neighbor_upscale": True,
                                    "time_scale": 0.15},
                "narration": {**voice, "audio": "narration.mp3", "subtitles": "subtitles.srt"},
                "render": {**video, "video": Path(video["video"]).name,
                           "captions": "burned_in; synchronized SRT is included separately",
                           "preview_frame": "sample_30s.png"},
                "input_class": "synthetic UI signals and registered input action; not human playtest"}
    (OUT / "video_manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(manifest, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    asyncio.run(main())
