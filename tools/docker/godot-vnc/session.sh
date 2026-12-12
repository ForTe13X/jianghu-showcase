#!/usr/bin/env bash
set -euo pipefail

mode="${1:-verify}"
display="${JIANGHU_DISPLAY:-:477}"
duration="${JIANGHU_SESSION_SECONDS:-8}"
viewport="640x360"
artifacts="/artifacts"
project="/session/godot"
godot_log="${artifacts}/godot.log"
xvfb_log="${artifacts}/xvfb.log"
ffmpeg_log="${artifacts}/ffmpeg.log"
x11vnc_log="${artifacts}/x11vnc.log"
websockify_log="${artifacts}/websockify.log"

if [[ "${mode}" != "verify" && "${mode}" != "vnc" ]]; then
  echo "mode must be verify or vnc" >&2
  exit 64
fi
if [[ ! -f /source/godot/project.godot ]]; then
  echo "read-only /source/godot/project.godot is required" >&2
  exit 66
fi
mkdir -p "${artifacts}" "${project}" /session/home
cp -a /source/godot/. "${project}/"
export HOME=/session/home
export XDG_CACHE_HOME=/session/cache
export XDG_CONFIG_HOME=/session/config
mkdir -p "${XDG_CACHE_HOME}" "${XDG_CONFIG_HOME}"
export DISPLAY="${display}"

xvfb_pid=""
godot_pid=""
ffmpeg_pid=""
x11vnc_pid=""
websockify_pid=""
cleanup() {
  set +e
  [[ -n "${ffmpeg_pid}" ]] && kill -INT "${ffmpeg_pid}" 2>/dev/null
  [[ -n "${godot_pid}" ]] && kill -TERM "${godot_pid}" 2>/dev/null
  [[ -n "${websockify_pid}" ]] && kill -TERM "${websockify_pid}" 2>/dev/null
  [[ -n "${x11vnc_pid}" ]] && kill -TERM "${x11vnc_pid}" 2>/dev/null
  [[ -n "${xvfb_pid}" ]] && kill -TERM "${xvfb_pid}" 2>/dev/null
  [[ -n "${ffmpeg_pid}" ]] && wait "${ffmpeg_pid}" 2>/dev/null
  [[ -n "${godot_pid}" ]] && wait "${godot_pid}" 2>/dev/null
  [[ -n "${websockify_pid}" ]] && wait "${websockify_pid}" 2>/dev/null
  [[ -n "${x11vnc_pid}" ]] && wait "${x11vnc_pid}" 2>/dev/null
  [[ -n "${xvfb_pid}" ]] && wait "${xvfb_pid}" 2>/dev/null
}
trap cleanup EXIT INT TERM

godot --headless --path "${project}" --import --quit >"${artifacts}/import.log" 2>&1
Xvfb "${display}" -screen 0 "${viewport}x24" -nolisten tcp >"${xvfb_log}" 2>&1 &
xvfb_pid=$!
timeout 10s bash -c "until xdpyinfo -display '${display}' >/dev/null 2>&1; do sleep 0.1; done"

godot --path "${project}" --display-driver x11 --rendering-driver opengl3 \
  --audio-driver Dummy --resolution 640x360 --single-window >"${godot_log}" 2>&1 &
godot_pid=$!

window_id="$(timeout 30s xdotool search --sync --onlyvisible --pid "${godot_pid}" | head -n 1)"
if [[ -z "${window_id}" ]]; then
  echo "Godot window did not become visible" >&2
  exit 70
fi
xdotool windowfocus --sync "${window_id}"

ffmpeg -hide_banner -loglevel info -y -f x11grab -draw_mouse 1 \
  -video_size "${viewport}" -framerate 30 -i "${display}" \
  -t "${duration}" -c:v libx264 -pix_fmt yuv420p "${artifacts}/session.mp4" \
  >"${ffmpeg_log}" 2>&1 &
ffmpeg_pid=$!
timeout 15s bash -c "until grep -q 'frame=' '${ffmpeg_log}'; do sleep 0.1; done"
sleep 1
ffmpeg -hide_banner -loglevel error -y -f x11grab -video_size "${viewport}" \
  -i "${display}" -frames:v 1 "${artifacts}/frame.png"

if [[ "${mode}" == "vnc" ]]; then
  if [[ -z "${JIANGHU_VNC_PASSWORD:-}" ]]; then
    echo "JIANGHU_VNC_PASSWORD is required in vnc mode" >&2
    exit 65
  fi
  x11vnc -storepasswd "${JIANGHU_VNC_PASSWORD}" /session/vnc.pass >/dev/null
  x11vnc -display "${display}" -localhost -rfbport 5900 -rfbauth /session/vnc.pass \
    -forever -shared -noncache >"${x11vnc_log}" 2>&1 &
  x11vnc_pid=$!
  websockify --web=/usr/share/novnc 0.0.0.0:6080 127.0.0.1:5900 \
    >"${websockify_log}" 2>&1 &
  websockify_pid=$!
  # The host creates this artifact-side sentinel after the visible-only
  # verifier reports success/failure.  It never touches game state or source.
  while kill -0 "${godot_pid}" 2>/dev/null && [[ ! -f "${artifacts}/STOP" ]]; do
    sleep 0.25
  done
  if [[ -f "${artifacts}/STOP" ]] && kill -0 "${godot_pid}" 2>/dev/null; then
    kill -TERM "${godot_pid}"
    wait "${godot_pid}" 2>/dev/null || true
  fi
else
  sleep "${duration}"
  if ! kill -0 "${godot_pid}" 2>/dev/null; then
    echo "Godot exited before the requested multi-frame interval" >&2
    exit 71
  fi
fi

# ffprobe must never inspect a still-open MP4.  Finalize before crash scanning
# and manifest hashing, including early product exit and STOP-controlled VNC.
if [[ -n "${ffmpeg_pid}" ]]; then
  kill -INT "${ffmpeg_pid}" 2>/dev/null || true
  wait "${ffmpeg_pid}" 2>/dev/null || true
  ffmpeg_pid=""
fi

if grep -Eiq 'SCRIPT ERROR|Parse Error|signal 11|FATAL:|out of bounds' \
  "${godot_log}" "${artifacts}/import.log"; then
  echo "Godot crash/error signature detected" >&2
  exit 72
fi

python3 - "${artifacts}" "${mode}" "${display}" "${duration}" <<'PY'
import hashlib, json, pathlib, subprocess, sys
root = pathlib.Path(sys.argv[1])
def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()
probe = json.loads(subprocess.check_output([
    "ffprobe", "-v", "error", "-select_streams", "v:0",
    "-show_entries", "stream=codec_name,width,height,pix_fmt,nb_frames",
    "-show_entries", "format=duration", "-of", "json", str(root / "session.mp4")
], text=True))
payload = {
    "schema_version": 1,
    "mode": sys.argv[2],
    "display": sys.argv[3],
    "viewport": [640, 360],
    "fps": 30,
    "requested_seconds": int(sys.argv[4]),
    "source_commit": __import__("os").environ.get("JIANGHU_SOURCE_COMMIT", ""),
    "artifacts": {
        p.name: {"bytes": p.stat().st_size, "sha256": sha(p)}
        for p in sorted(root.iterdir()) if p.is_file() and p.name != "manifest.json"
    },
    "ffprobe": probe,
}
(root / "manifest.json").write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
PY
