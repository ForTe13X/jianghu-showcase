from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
from pathlib import Path


OUT = Path(__file__).resolve().parent
ROOT = OUT.parents[3]
WALKTHROUGH = OUT / "jianghu_next_stage_walkthrough_2026-10-07.mp4"
LIVE_HYBRID = OUT / "jianghu_next_stage_walkthrough_2026-10-07_live_route_hybrid.mp4"
LIVE_SRT = OUT / "jianghu_next_stage_walkthrough_2026-10-07_live_route_hybrid.srt"
LIVE_ASS = OUT / "jianghu_next_stage_walkthrough_2026-10-07_live_route_hybrid.ass"
MANIFEST = OUT / "evidence_manifest.json"
ROUTE_REPORT = ROOT / "godot/reports/next_stage/qinghe_bamboo_pass_full_route_live_20261007.json"
FRAME_DIR = ROOT / "godot/reports/next_stage/qinghe_bamboo_pass_full_route_frames_20261007"
SRT = OUT / "subtitles_en.srt"
ASS = OUT / "subtitles_en.ass"
MAP_START_SECONDS = 73.933
FPS = 30

SOURCE_PATHS = [
    "godot/reports/next_stage/qinghe_bamboo_pass_full_route_capture.gd",
    "godot/reports/next_stage/qinghe_bamboo_pass_runtime_preview.tscn",
    "godot/labs/skeleton_lab/screens/encounter_tile_screen.gd",
    "godot/labs/skeleton_lab/encounter_tile_catalog.gd",
]


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def probe(path: Path) -> dict:
    raw = subprocess.check_output([
        "ffprobe", "-v", "error", "-show_entries",
        "format=duration,size:stream=codec_type,codec_name,width,height,r_frame_rate,sample_rate",
        "-of", "json", str(path),
    ], text=True)
    data = json.loads(raw)
    video = next(stream for stream in data["streams"] if stream["codec_type"] == "video")
    audio = next(stream for stream in data["streams"] if stream["codec_type"] == "audio")
    return {
        "duration_seconds": float(data["format"]["duration"]),
        "size_bytes": int(data["format"]["size"]),
        "video_codec": video["codec_name"],
        "audio_codec": audio["codec_name"],
        "frame_size": [int(video["width"]), int(video["height"])],
        "frame_rate": video["r_frame_rate"],
        "audio_sample_rate": int(audio["sample_rate"]),
    }


def main() -> None:
    if not WALKTHROUGH.is_file() or not ROUTE_REPORT.is_file():
        raise SystemExit("The source walkthrough or live Bamboo Pass route report is missing.")
    report = json.loads(ROUTE_REPORT.read_text(encoding="utf-8"))
    if not report.get("ok") or len(report.get("routes", [])) != 9:
        raise SystemExit("The live route report is incomplete or did not pass.")
    if any(route["waypoints_reached"] != route["waypoints_expected"] for route in report["routes"]):
        raise SystemExit("At least one authored route waypoint was not reached.")
    frames = sorted(FRAME_DIR.glob("frame_*.jpg"))
    if len(frames) != int(report["captured_frames"]):
        raise SystemExit("Frame count does not match the Godot route report.")
    original_manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    if sha256(WALKTHROUGH) != original_manifest["video_sha256"]:
        raise SystemExit("The source montage hash differs from its evidence manifest.")

    slowdown = MAP_START_SECONDS / (len(frames) / FPS)
    filter_graph = (
        f"[0:v]setpts=PTS*{slowdown:.12f},fps={FPS},trim=duration={MAP_START_SECONDS},"
        # The filter parser treats a Windows drive colon as an option separator;
        # use this repository-relative subtitle path from cwd=ROOT instead.
        "setsar=1,subtitles=filename=reports/next_stage/b01/walkthrough_2026-10-07/subtitles_en.ass[mapv];"
        f"[1:v]trim=start={MAP_START_SECONDS},setpts=PTS-STARTPTS[restv];"
        "[1:a]asplit=2[mapain][restain];"
        f"[mapain]atrim=start=0:duration={MAP_START_SECONDS},asetpts=PTS-STARTPTS,"
        "aresample=48000[mapa];"
        f"[restain]atrim=start={MAP_START_SECONDS},asetpts=PTS-STARTPTS,"
        "aresample=48000[resta];"
        "[mapv][restv]concat=n=2:v=1:a=0[v];"
        "[mapa][resta]concat=n=2:v=0:a=1[a]"
    )
    command = [
        "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
        "-framerate", str(FPS), "-start_number", "1", "-i",
        str(FRAME_DIR / "frame_%06d.jpg"), "-i", str(WALKTHROUGH),
        "-filter_complex", filter_graph, "-map", "[v]", "-map", "[a]",
        "-r", str(FPS), "-c:v", "libx264", "-preset", "medium", "-crf", "19",
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-ar", "48000",
        "-movflags", "+faststart", str(LIVE_HYBRID),
    ]
    subprocess.run(command, cwd=ROOT, check=True)
    shutil.copy2(SRT, LIVE_SRT)
    shutil.copy2(ASS, LIVE_ASS)
    output_probe = probe(LIVE_HYBRID)

    source_hashes = {
        path: sha256(ROOT / path)
        for path in SOURCE_PATHS
    }
    route_screenshots = []
    for route in report["routes"]:
        relative = str(route["screenshot"]).replace("res://", "godot/")
        screenshot = ROOT / relative
        route_screenshots.append({
            "route": route["route"],
            "path": relative,
            "sha256": sha256(screenshot),
            "max_visible_action_markers": route["max_visible_action_markers"],
            "waypoints_reached": route["waypoints_reached"],
        })
    live_record = {
        "path": str(LIVE_HYBRID.relative_to(ROOT)).replace("\\", "/"),
        "sha256": sha256(LIVE_HYBRID),
        "srt_path": str(LIVE_SRT.relative_to(ROOT)).replace("\\", "/"),
        "srt_sha256": sha256(LIVE_SRT),
        "ass_path": str(LIVE_ASS.relative_to(ROOT)).replace("\\", "/"),
        "ass_sha256": sha256(LIVE_ASS),
        "capture_report": str(ROUTE_REPORT.relative_to(ROOT)).replace("\\", "/"),
        "capture_report_sha256": sha256(ROUTE_REPORT),
        "continuous_godot_route_seconds": output_probe["duration_seconds"] - (
            probe(WALKTHROUGH)["duration_seconds"] - MAP_START_SECONDS
        ),
        "route_capture_sample_seconds": report["capture_elapsed_seconds"],
        "captured_frame_count": report["captured_frames"],
        "source_frame_size": report["frame_size"],
        "route_screenshot_count": report["route_screenshot_count"],
        "routes": route_screenshots,
        "source_hashes": source_hashes,
        "output_probe": output_probe,
        "presentation": "The opening Bamboo Pass portion uses continuous Godot viewport footage; the B01 portion retains its saved-capture montage.",
        "limitations": [
            "The Bamboo Pass traversal is scripted in-game movement, not an independent human navigation playtest.",
            "Only the Bamboo Pass portion is continuous gameplay footage; B01 remains a narrated montage of saved in-game captures.",
            "The route preview uses authored point blockers and does not test physics collision, world mutation, save, or rewards.",
        ],
    }
    original_manifest["live_route_hybrid"] = live_record
    MANIFEST.write_text(json.dumps(original_manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(live_record, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
