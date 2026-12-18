"""Check the exported M97 shot against its frame trace, independently of the director."""
from __future__ import annotations

import json
import math
import sys

# The director's edit promises one uninterrupted West Lake HUD shot. These are
# review expectations, not cut detection heuristics or a measure of art quality.
TOTAL = 900
HOLD = range(790, 856)
MAX_HOLD_STEP_M = 0.2


class Motion:
    """Check the primary graph on the continuous M97 shot when a trace includes animation."""

    def __init__(self):
        self.recorded = None
        self.tick = 0
        self.previous = {}
        self.moving = self.walking = self.unknown = 0

    def observe(self, frame, row):
        recorded = "animation_dt_s" in row
        if self.recorded is None:
            self.recorded = recorded
        if recorded != self.recorded or (not recorded and "regional_animation" in row):
            raise ValueError(f"inconsistent animation clock at {frame}")
        if not recorded:
            return
        dt, tick = row["animation_dt_s"], row.get("tick")
        if (type(tick) is not int or not finite(dt) or dt <= 0
                or abs(dt - (tick - self.tick) / 60.0) > 1e-6):
            raise ValueError(f"animation time disagrees with simulation at {frame}")
        self.tick = tick
        if frame not in HOLD:
            return
        residents = row.get("regional_animation")
        if not isinstance(residents, list) or not residents:
            raise ValueError(f"missing West Lake residents at {frame}")
        current = {}
        for item in residents:
            if not isinstance(item, dict):
                raise ValueError(f"invalid resident at {frame}")
            actor, walk = item.get("id"), item.get("walk")
            pos = item.get("x_mm"), item.get("z_mm")
            seek, weight = item.get("seek_s"), item.get("weight")
            if (type(actor) is not int or actor in current or not all(type(v) is int for v in pos)
                    or (walk is not None and type(walk) is not bool)):
                raise ValueError(f"invalid or duplicate resident at {frame}")
            if walk is not None and (not finite(seek) or seek < 0 or not finite(weight)
                                     or not 0 <= weight <= 1):
                raise ValueError(f"invalid clip for resident {actor} at {frame}")
            current[actor] = pos, walk, seek
            if actor not in self.previous:
                continue
            last_pos, was_walking, last_seek = self.previous[actor]
            speed = math.dist(last_pos, pos) / (1000 * dt)
            if 0.05 < speed < 6.0:
                self.moving += 1
                self.walking += walk is True
                self.unknown += walk is None
                if walk is False:
                    raise ValueError(f"resident {actor} moved with idle selected at frame {frame}")
                if walk and was_walking and (seek == last_seek or weight == 0):
                    raise ValueError(f"inactive walk for resident {actor} at frame {frame}")
        if self.previous and self.previous.keys() != current.keys():
            raise ValueError(f"West Lake roster changed during the shot at {frame}")
        self.previous = current

    def report(self):
        if not self.recorded:
            print("[M97] Legacy trace without animation evidence", flush=True)
            return
        print(f"[M97] Animation clock checked · West Lake consecutive moving samples "
              f"{self.moving} · walk {self.walking} · unbound {self.unknown}", flush=True)
        if not self.moving or self.unknown:
            raise ValueError("missing bound gait evidence for the West Lake shot")


def finite(value):
    return type(value) in (int, float) and math.isfinite(value)


def inspect(track, luma):
    """Consume a bounded trace and FFmpeg signalstats metadata in presentation order."""
    pairs = []
    motion = Motion()
    keys = []
    last = None
    for f in range(TOTAL):
        line = track.readline(16_384)
        if not line.endswith("\n"):
            raise ValueError(f"missing, oversized or partial track record at {f}")
        row = json.loads(line)
        if not isinstance(row, dict) or type(row.get("frame")) is not int or row["frame"] != f:
            raise ValueError(f"expected track frame {f}")
        motion.observe(f, row)
        if row.get("keyframe") is not None:
            if row["keyframe"] != f"m97_{len(keys):02}":
                raise ValueError(f"unexpected M97 keyframe at {f}")
            keys.append(f)
        pos = tuple(row.get("cam_" + axis) for axis in "xyz")
        if (not all(type(v) in (int, float) and math.isfinite(v) for v in pos)
                or (f in HOLD and not any(pos))):
            raise ValueError(f"invalid camera at {f}")
        header = luma.readline(256).split()
        value = luma.readline(128)
        if (not header or header[0] != f"frame:{f}"
                or not value.startswith("lavfi.signalstats.YDIF=") or not value.endswith("\n")):
            raise ValueError(f"missing or invalid decoded frame {f}")
        delta = float(value.partition("=")[2])
        if not 0 <= delta <= 255:
            raise ValueError(f"invalid luma change at {f}")
        if last is not None:
            pairs.append((f, delta, math.dist(last, pos)))
        last = pos
    if track.read(1) or luma.read(1):
        raise ValueError("extra decoded frames or trace records")
    if len(keys) != 16 or keys[-2:] != [829, 882]:
        raise ValueError("expected the M97 keyframes bracketing the final transition")

    # Exclude the intentional cut INTO the shot. Changes at frame 856 are allowed.
    hold = [p for p in pairs if HOLD.start < p[0] < HOLD.stop]
    jump = max(hold, key=lambda p: p[2])
    change = max(hold, key=lambda p: p[1])
    print(f"[M97] {len(pairs)} decoded pairs · {len(keys)} keys · "
          f"West Lake {HOLD.start}–{HOLD.stop - 1} max camera step {jump[2]:.4f} m at {jump[0]} · "
          f"max YDIF {change[1]:.4f} at {change[0]}", flush=True)
    # Rank real edits too. Brightness changes are review pointers, never a score.
    peaks = sorted(pairs, key=lambda p: -p[1])[:8]
    print("[M97] Largest YDIF including cuts " + ", ".join(
        f"f{f}={delta:.3f}" for f, delta, _ in peaks), flush=True)
    if jump[2] > MAX_HOLD_STEP_M:
        raise ValueError(f"camera jumped {jump[2]:.4f} m within the West Lake hold at frame {jump[0]}")
    motion.report()


if __name__ == "__main__":
    try:
        with (open(sys.argv[1], encoding="utf-8") as track,
              open(sys.argv[2], encoding="ascii") as metadata):
            inspect(track, metadata)
    except (OSError, ValueError, OverflowError) as error:
        sys.exit(f"[M97] {error}")
