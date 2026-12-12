#!/usr/bin/env python3
"""把 skeleton 的逐帧截图合成演示 gif（EXEC_PLAN D2 棒）。

为什么是这条路径：`shot_runner.gd` 支持 `--beat N`（截战斗第 N 拍）。同一 seed + 同一遭遇 →
同一串 beat → 同一串 PNG → 同一张 gif。**演示素材本身就是「确定性回放」这个卖点的证据**，
而不是另外录一段没法复算的屏。零新引擎能力，只用已有的 shot_runner + ffmpeg。

两种取帧模式（`DEMOS[*]["mode"]`）：
  · `beats`（D2 原有）—— 一场战斗的第 0..N-1 拍，帧轴是**时间**。
  · `steps`（W1-gif，2026-07-30）—— 一串**玩家动作**的前 0..N 步，帧轴是**决定**。
    第 k 帧 = `--steps <前 k 步>`，故第 k+1 帧的前缀必然复现第 k 帧（确定性的直接推论），
    而屏上变的那一行正是「上一颗按钮按下去的后果」。世界屏是静态文本，没有 beat 可数 ——
    **能让它动起来的不是时间轴，是玩家**。

[!] 截图必须**不加 `--headless`**：Godot 截屏需要真 framebuffer，无头跑出来是空白。
   这意味着运行时会**弹出窗口并抢焦点**，且**不能在无显示器的 CI 上跑**。
   （这条结论记在 CLAUDE.md 的「命令速查」截图那行；**不在 ADR-0001** ——本文件曾误引它，
   2026-07-25 外部审阅 E4 抓出同一误引的两处源头，已订正。）

[!] 只用 `ffmpeg`。本机的 `convert` 是 Windows 的磁盘转换工具，**不是 ImageMagick**，绝不要调用。

用法：
    python tools/make_demo_gif.py --demo battle
    python tools/make_demo_gif.py --demo pursuit
    python tools/make_demo_gif.py --demo world_decisions
    python tools/make_demo_gif.py --demo battle --beats 40 --fps 6 --verify

    --verify  跑两遍并逐帧比对 sha256，自证确定性（这是本脚本存在的意义之一）

产出：
    reports/demo/<name>.gif          留档用（提交进仓库，供 README 引用）
    reports/raw/demo_<name>/_s*.png  每个取帧点截下来的**那一张**（忽略区，不提交）
    reports/raw/demo_<name>/f*.png   交给 ffmpeg 的帧序列（`hold` > 1 时是上面那些的副本）
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys
from pathlib import Path

# Windows 控制台默认 GBK：脚本里的中文/符号直接 print 会 UnicodeEncodeError 崩掉整个流程
# （实测曾在跑完 64 帧后崩在最后一行 print 上）。切 UTF-8 + errors=replace，永不因输出编码失败。
if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")

ROOT = Path(__file__).resolve().parent.parent
GODOT_PROJ = ROOT / "godot" if (ROOT / "godot" / "project.godot").exists() else ROOT
SHOT_RUNNER = "res://labs/skeleton_lab/shot_runner.gd"
M6A_VISUAL_PROBE = "res://labs/skeleton_lab/sim/m6a_visual_probe.gd"
DEMO_DIR = ROOT / "reports" / "demo"
RAW_DIR = ROOT / "reports" / "raw"
SEQUENCE_TIMEOUT_SECONDS = 30
SEQUENCE_CRASH_MARKERS = (
    "script error", "fatal", "signal 11", "out of bounds",
    "segmentation fault", "freed instance", "previously freed",
)

# 演示配方。每条 = 一串传给 shot_runner 的额外参数（`--beat` / `--steps` 由脚本逐帧填）。
# encounter 名对应 godot/labs/combat_lab/data/encounters/<名>.json。
#
# **`mode` 决定帧轴**：`beats` = 战斗的第 N 拍（时间轴）；`steps` = 玩家动作脚本的前 N 步（决定轴）。
# **`seed` / `fps` 缺省**见 `demo_seed` / `demo_fps` —— 写进配方而不是只写在命令行里，是因为
# README 里那条复算命令只带 `--demo <名>`，任何只存在于命令行的参数都复算不出仓库里那张 gif。
DEMOS = {
    # 一场普通遭遇的逐拍回放：出手 → 命中 → 被动发动 → 倒地
    "battle": {
        "mode": "beats",
        "screen": "battle",
        "extra": ["--encounter", "duel_rival"],
        # 32 = reports/demo/battle.gif 的实际帧数。**改这个值就等于让 README 里那条复算命令
        # 复算不出仓库里那张 gif**（外部审阅 E3 抓到过：配方曾是 36 而 gif 是 32）。
        "beats": 32,
        "desc": "竞争者对决（战斗回放逐拍）",
    },
    # 六扇门追捕——支柱二最完整的一条端到端闭环，此前零截图
    "pursuit": {
        "mode": "beats",
        "screen": "battle",
        "extra": ["--world-encounter", "enc.qinghe.six_doors_pursuit"],
        # 24 = 这一场**实际只有 24 拍**（beat 0..23），也是 reports/demo/pursuit.gif 的帧数。
        # **本值曾是 36 —— 与 battle 那条注释警告的是同一个错，只是发生在另一条配方上**：
        # `--beat N` 超出末拍时 battle_screen 静默钳到末拍，故 36 会产出「24 帧内容 + 12 帧一模一样的
        # 尾巴」，且 README 那条复算命令复算出来的 gif 与仓库里那张（24 帧）不是同一张。
        # D-5 实测确认末拍位置：`--beat 24/25/30/35` 四张 PNG 的 sha256 完全相同，`--beat 23` 不同。
        "beats": 24,
        "desc": "六扇门追捕（出行触发 → 围捕 → 脱离）",
    },
    # ---- W1-gif（2026-07-30）：世界屏上的一串决定 ----
    #
    # **为什么非做不可**：上面两支都是战斗屏，而这一阶段全部玩家侧产出都在世界屏上
    # （Z4 的装备价签 / X3 的伤药存量 / X6 的勉强起身 / Y4 的「少一次起身」），**一张动图都没有**。
    #
    # **为什么它讲得出「决定」而不是「界面在滚动」**：这七帧里**每一帧变的那一行，都是上一颗按钮的价签**
    #   —— 而且价签会因为上一步而改写（同一把老铁剑，空槽时是「攻 24→32」，挂着流风刀时是「攻 38→32」）。
    #   最后两帧是这条链的收据：走进「匪患猖獗」那格 → 倒地 → 屏上同时亮着「服用 回魄丹（回气血 30）」
    #   与「勉强起身（永久折损 24 · 尚可起身 4 次）」两个价钱、**其余按钮全灰**，而它不替玩家排序。
    #
    # **`--seed 6` 是这条链唯一的随机输入**（D-17c：它同时是世界流的根与首战的种子）。
    # 三次 travel 的遭遇掷骰、那一场仗的结果，全部由它决定 —— 换一个数就是另一局，不是另一种排版。
    "world_decisions": {
        "mode": "steps",
        "screen": "world",
        "seed": 6,
        # 行囊预置走 `--owned`（经真实 `LtLootLedger.grant` → `Reducer`）。**不用搜刮凑**：
        # 搜刮是掷骰的，演示配方不该靠碰运气摆出「包里有两把兵器一瓶药」这个起点。
        "extra": ["--owned",
                  "item.weapon.old_iron_sword,item.weapon.liufeng_dao,item.consumable.huipo_dan"],
        # 每一项 = 玩家在世界屏上按下的**一颗按钮**（动词表见 `shot_runner.gd` 的 `STEP_ENTRIES`）。
        # 帧数 = len(steps) + 1（第 0 帧是「还没按任何东西」的起点）。**顺序就是叙事**，别排序。
        "steps": [
            "equip:item.weapon.old_iron_sword",     # 先挑看着稳的那把（攻 24→32 · 速 14→13）
            "equip:item.weapon.liufeng_dao",        # 改主意换快的那把（老铁剑那行随之改写成 攻 38→32）
            "travel:tile.qinghe.bamboo_road",       # 出门（屏上写着「匪患常有」）
            "travel:tile.qinghe.ruined_temple",     # 到破庙 —— 强敌「就在此地」，挑战按钮第一次亮
            "travel:tile.qinghe.blackwind_foothill",# 明知「匪患猖獗」还是去了 → 倒地
            "rally",                                # 留着那瓶药，用永久上限换 1 点气血站起来
        ],
        # **`hold` = 每个状态在 gif 里停留几帧**（世界屏是长文本，一眼读不完；战斗回放不需要它 → 1）。
        # 3 帧 @ 2fps = **每个决定停 1.5 秒**，整支循环 10.5 秒。
        # 总帧数 = (6+1) × 3 = **21**，与 `reports/demo/world_decisions.gif` 的实际帧数相同 ——
        # 同 `beats` 那两条注释的警告：**改 `hold`/`fps`/`steps` 任一项，README 那条复算命令就
        # 复算不出仓库里这张 gif。**（实测：`hold` 只影响时长、几乎不影响体积——重复帧被
        # `paletteuse diff_mode=rectangle` 压成空差分，109 KB @14 帧 vs 110 KB @56 帧。）
        "hold": 3,
        "fps": 2,
        "desc": "世界屏 · 一串决定（挑兵器 → 出门 → 倒地 → 用永久上限换一次起身）",
    },
    # SE2-PORT-VIS: one process, one real player intent, one committed redraw.
    # The prerequisite venue/inventory fixture is injected through canonical
    # reducer/ledger paths; the interaction itself runs through production Main.
    "m6a_liquidation": {
        "mode": "sequence",
        "runner": M6A_VISUAL_PROBE,
        "frames": 30,
        "fps": 4,
        "source_size": (640, 360),
        "output_size": (1280, 720),
        "desc": "隐蔽出手：地点建立 → 聚焦并确认 → 提交后重绘 → 回执",
    },
}

## `beats` 模式的 hold 恒为 1（战斗回放的帧轴就是时间，不需要停顿）。
DEFAULT_HOLD = 1
## 配方没写 `seed` 时的种子（= `SkeletonGameState.BASE_SEED`，也是 D2 两支老 gif 一直用的那个）。
DEFAULT_SEED = 1
## 配方没写 `fps` 时的帧率（D2 两支老 gif 的既有值，别改——改了它们就复算不出来了）。
DEFAULT_FPS = 6


def demo_seed(spec: dict) -> int:
    return int(spec.get("seed", DEFAULT_SEED))


def demo_fps(spec: dict) -> int:
    return int(spec.get("fps", DEFAULT_FPS))


def run(cmd: list[str], *, quiet: bool = True,
        timeout: int | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(
        cmd,
        cwd=str(ROOT),
        capture_output=quiet,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )


def godot_cmd() -> list[str]:
    """godot 的调用前缀。

    本机的 `godot` 是 shim（ADR-0001）：PATH 上同时有一个无扩展名的 sh 脚本和一个 `godot.CMD`。
    `shutil.which` 在 Windows 上返回 `.CMD`，而 **subprocess 不能直接执行 `.CMD`/`.BAT`**
    （CreateProcess 要的是可执行映像，会报 WinError 2），必须经 `cmd /c`。
    可用 `GODOT_BIN` 环境变量直接指定真 exe 绕过 shim。
    """
    override = os.environ.get("GODOT_BIN")
    if override:
        return [override]
    found = shutil.which("godot")
    if not found:
        sys.exit("PATH 上找不到 godot（见 ADR-0001 的 shim 安装说明），或用 GODOT_BIN 指定 exe")
    if found.lower().endswith((".cmd", ".bat")):
        return ["cmd", "/c", found]
    return [found]


def require_tools() -> None:
    if shutil.which("ffmpeg") is None:
        sys.exit("缺少 ffmpeg（用于合成 gif）")
    godot_cmd()  # 找不到会在这里 sys.exit


def shoot_one(spec: dict, seed: int, per_frame: list[str], out_path: Path, label: str) -> None:
    """调一次 shot_runner 产一张 PNG。产不出来 = 立刻 sys.exit（不留半支 gif 让人以为跑通了）。"""
    cmd = godot_cmd() + [
        "--path", str(GODOT_PROJ), "-s", SHOT_RUNNER, "--",
        "--screen", spec["screen"],
        "--seed", str(seed),
        "--out", str(out_path),
    ] + per_frame + spec["extra"]
    # 注意：这里**故意不加 --headless**（截图需真 framebuffer）
    proc = run(cmd)
    if not out_path.exists():
        tail = (proc.stderr or proc.stdout or "").strip().splitlines()[-8:]
        sys.exit(
            f"{label} 未产出：{out_path}\n"
            f"退出码 {proc.returncode}（3 = shot_runner 装配失败，2 = 参数错）\n" + "\n".join(tail)
        )


def shoot_frames(name: str, spec: dict, seed: int, count: int, out_dir: Path) -> list[Path]:
    """逐取帧点调 shot_runner 产 PNG。返回**去重后的**帧路径列表（`_s%03d.png`，按取帧顺序）。

    `beats` 模式：第 k 张 = `--beat k`（帧轴 = 时间）。
    `steps` 模式：第 k 张 = `--steps <前 k 步>`（帧轴 = 决定；k=0 不传 `--steps` = 起点那一屏）。

    **返回的是「每个取帧点截下来的那一张」，不是交给 ffmpeg 的帧序列**（后者由 `expand_frames`
    按 `hold` 复制出来）。`--verify` 的逐帧 sha256 比的就是这些去重后的原件 —— 副本必然相等，
    比它们只是让读数变长。
    """
    out_dir.mkdir(parents=True, exist_ok=True)
    for old in out_dir.glob("*.png"):
        old.unlink()

    steps: list[str] = list(spec.get("steps", []))
    frames: list[Path] = []
    for k in range(count):
        frame = out_dir / f"_s{k:03d}.png"
        if spec["mode"] == "beats":
            per_frame = ["--beat", str(k)]
            label = f"第 {k} 拍"
        else:
            # k=0 → 一个 `--steps` 都不传（起点）；k>0 → 前 k 步。
            per_frame = [] if k == 0 else ["--steps", ",".join(steps[:k])]
            label = f"第 {k} 步" + ("（起点）" if k == 0 else f"（{steps[k - 1]}）")
        shoot_one(spec, seed, per_frame, frame, label)
        frames.append(frame)
        print(f"  帧 {k + 1}/{count}", end="\r", flush=True)
    print()
    return frames


def _fresh_generated_dir(path: Path) -> None:
    """Recreate one exact ignored producer directory; never accepts a broad root."""
    resolved = path.resolve()
    raw_root = RAW_DIR.resolve()
    if resolved == raw_root or raw_root not in resolved.parents:
        raise RuntimeError(f"refusing to clear non-generated path: {resolved}")
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True)


def _sequence_summary(output: str) -> dict:
    prefix = "M6A_DEMO_SUMMARY="
    rows = [line[len(prefix):] for line in output.splitlines() if line.startswith(prefix)]
    if len(rows) != 1:
        raise RuntimeError(f"expected one structured demo summary, got {len(rows)}")
    value = json.loads(rows[0])
    if not isinstance(value, dict):
        raise RuntimeError("structured demo summary is not an object")
    return value


def validate_sequence_result(proc: subprocess.CompletedProcess, frame_dir: Path,
                             expected_count: int,
                             expected_size: tuple[int, int]) -> tuple[list[Path], dict]:
    """Fail closed on process, native-crash text, frame continuity, and semantics."""
    output = (proc.stdout or "") + "\n" + (proc.stderr or "")
    if proc.returncode != 0:
        raise RuntimeError(f"producer exited {proc.returncode}:\n{output[-4000:]}")
    lower = output.lower()
    hits = [marker for marker in SEQUENCE_CRASH_MARKERS if marker in lower]
    if hits:
        raise RuntimeError(f"producer log contains crash/error markers {hits}:\n{output[-4000:]}")
    frames = sorted(frame_dir.glob("f*.png"))
    expected_names = [f"f{i:04d}.png" for i in range(expected_count)]
    if [p.name for p in frames] != expected_names:
        raise RuntimeError(
            f"producer frame set is not exactly {expected_names[0]}..{expected_names[-1]}")
    if any(p.stat().st_size <= 0 for p in frames):
        raise RuntimeError("producer emitted an empty PNG")
    sizes = frame_sizes(frames)
    if sizes != {expected_size: expected_count}:
        raise RuntimeError(f"producer frame sizes differ from {expected_size}: {sizes}")
    summary = _sequence_summary(output)
    exact = {
        "capture_count": expected_count,
        "capture_size": list(expected_size),
        "intent_count": 1,
        "intent_side": "liquidate",
        "intent_item_id": "item.consumable.duyao_fen",
        "coin_before": 0,
        "coin_after": 1,
        "owned_before": 1,
        "owned_after": 0,
        "wanted_after": 20,
        "law_heat_after": 500,
        "receipt_crime_instance_id": "crime#000001",
        "rng_cursors_unchanged": True,
        "prerequisite": "canonical_injected_projection_fixture",
    }
    bad = {key: (summary.get(key), wanted) for key, wanted in exact.items()
           if summary.get(key) != wanted}
    if bad:
        raise RuntimeError(f"structured demo semantics mismatch: {bad}")
    if not summary.get("pre_hash") or summary.get("pre_hash") == summary.get("post_hash"):
        raise RuntimeError("structured demo lacks a changing pre/post StateHash")
    if summary.get("reload_hash") != summary.get("post_hash"):
        raise RuntimeError("reloaded save hash differs from committed post hash")
    return frames, summary


def shoot_sequence(name: str, spec: dict, out_dir: Path) -> tuple[list[Path], dict]:
    save_dir = RAW_DIR / f"demo_{name}_save"
    _fresh_generated_dir(out_dir)
    _fresh_generated_dir(save_dir)
    cmd = godot_cmd() + [
        "--path", str(GODOT_PROJ), "-s", str(spec["runner"]), "--",
        "--demo-dir", str(out_dir), "--save-dir", str(save_dir),
    ]
    try:
        proc = run(cmd, timeout=SEQUENCE_TIMEOUT_SECONDS)
    except subprocess.TimeoutExpired as exc:
        raise RuntimeError(
            f"producer exceeded {SEQUENCE_TIMEOUT_SECONDS}s timeout") from exc
    return validate_sequence_result(
        proc, out_dir, int(spec["frames"]), tuple(spec["source_size"]))


def verify_sequence_replay(first_frames: list[Path], first_summary: dict,
                           second_frames: list[Path], second_summary: dict) -> str:
    """Return the immutable frame digest or fail on any replay drift."""
    first = digest(first_frames)
    second = digest(second_frames)
    if first != second or first_summary != second_summary:
        raise RuntimeError(
            f"sequence replay drift: frames {first[:12]} != {second[:12]} "
            "or structured summaries differ")
    return first


def build_sequence_demo(name: str, spec: dict, *, verify: bool, fps: int,
                        seed: int | None, beats: int | None) -> int:
    if seed is not None or beats is not None:
        sys.exit(f"'{name}' fixes its seed and frame count inside one production sequence")
    raw = RAW_DIR / f"demo_{name}"
    gif = DEMO_DIR / f"{name}.gif"
    print(f"[1/{'3' if verify else '2'}] 单进程真交互：{spec['desc']}")
    print("      注意：会弹出 Godot 窗口；原始帧固定 640x360，发布 GIF 为 2x 最近邻放大")
    try:
        frames, summary = shoot_sequence(name, spec, raw)
    except RuntimeError as exc:
        sys.exit(str(exc))
    first = digest(frames)
    raw2 = RAW_DIR / f"demo_{name}__verify"
    frames2: list[Path] = []
    summary2: dict = {}
    if verify:
        print("[2/3] 确定性自证：独立 save/frame 目录重跑同一真实交互")
        try:
            frames2, summary2 = shoot_sequence(name, spec, raw2)
        except RuntimeError as exc:
            sys.exit(str(exc))
        try:
            first = verify_sequence_replay(frames, summary, frames2, summary2)
        except RuntimeError as exc:
            sys.exit(f"[FAIL] {exc}; kept {raw2.relative_to(ROOT)}")
        print(f"      [OK] 30帧与结构摘要逐位一致 sha256={first[:16]}…")
    print(f"[{'3/3' if verify else '2/2'}] 合成 GIF → {gif.relative_to(ROOT)}")
    build_gif(raw, gif, fps, tuple(spec["output_size"]))
    if verify:
        verify_gif = raw2 / "_verify.gif"
        build_gif(raw2, verify_gif, fps, tuple(spec["output_size"]))
        if gif.read_bytes() != verify_gif.read_bytes():
            sys.exit("[FAIL] same-version ffmpeg produced different GIF bytes across replays")
        shutil.rmtree(raw2)
    print(f"      {gif.stat().st_size / 1024:.0f} KB / {len(frames)} 帧 / {fps} fps / "
          f"frames sha256={first[:16]}… / post={summary['post_hash'][:12]}…")
    return 0


def expand_frames(frames: list[Path], hold: int, out_dir: Path) -> int:
    """把去重的原件按 `hold` 展开成 ffmpeg 要的 `f%04d.png` 连号序列，返回 gif 的实际帧数。

    **为什么用复制而不是让 ffmpeg 变帧率**：gif 的每帧延时只有 1/100 秒的粒度，而「每个决定停 2 秒」
    在世界屏上是**可读性的下限**（那几行文本一眼读不完）。用整数 fps + 整数 hold 表达停顿，
    配方里两个数都是整数、都写死，复算不会因为浮点帧率的舍入而漂。
    """
    for old in out_dir.glob("f*.png"):
        old.unlink()
    n = 0
    for src in frames:
        data = src.read_bytes()
        for _ in range(hold):
            (out_dir / f"f{n:04d}.png").write_bytes(data)
            n += 1
    return n


def build_gif(frame_dir: Path, gif_path: Path, fps: int, size: tuple[int, int]) -> None:
    """ffmpeg 两遍法：先 palettegen 出调色板，再 paletteuse 合成——像素画不能用默认 256 色抖动。

    `size` 统一到该尺寸：截图分辨率会漂（见 digest 的注释），不统一的话 ffmpeg 会用第一帧尺寸
    硬套后续帧。用 `neighbor` 缩放算法——像素画放缩必须最近邻，双线性会糊（同 ADR-0006 的整数倍纪律）。
    """
    gif_path.parent.mkdir(parents=True, exist_ok=True)
    palette = frame_dir / "_palette.png"
    pattern = str(frame_dir / "f%04d.png")
    scale = f"scale={size[0]}:{size[1]}:flags=neighbor"

    gen = run([
        "ffmpeg", "-y", "-framerate", str(fps), "-i", pattern,
        "-vf", f"{scale},palettegen=stats_mode=diff", str(palette),
    ])
    if gen.returncode != 0:
        sys.exit(f"palettegen 失败：\n{gen.stderr}")

    use = run([
        "ffmpeg", "-y", "-framerate", str(fps), "-i", pattern, "-i", str(palette),
        # sierra2_4a 抖动对像素画比默认柔和；先统一尺寸再套调色板
        "-lavfi", f"[0:v]{scale}[s];[s][1:v]paletteuse=dither=sierra2_4a:diff_mode=rectangle",
        "-loop", "0", str(gif_path),
    ])
    if use.returncode != 0:
        sys.exit(f"paletteuse 失败：\n{use.stderr}")


def png_size(p: Path) -> tuple[int, int]:
    """读 PNG 的 IHDR 宽高（字节 16..24）。"""
    d = p.read_bytes()
    return struct.unpack(">II", d[16:24])


def frame_sizes(frames: list[Path]) -> dict[tuple[int, int], int]:
    c: dict[tuple[int, int], int] = {}
    for f in frames:
        c[png_size(f)] = c.get(png_size(f), 0) + 1
    return c


def digest(frames: list[Path]) -> str:
    """逐帧字节 sha256。

    [!] **曾经**会受「截图分辨率漂移」污染：`shot_runner` 早期不钉窗口尺寸，实测同一次运行内截出的帧
    可能一半 1280x720、一半 1920x1010（窗口中途被外部最大化）。那种情况下字节 hash 必然不等，但
    **不代表模拟本身非确定**——所以 --verify 至今仍是「先报尺寸，再报 hash」的两段式归因。
    根因已由 `shot_runner._initialize` 的 `SHOT_WINDOW_SIZE` 回钉修掉（6e738a6）；下面那条尺寸分支
    **刻意保留**：它是这条归因逻辑的证据，且窗口尺寸将来再被谁改动时，它仍是第一现场。
    """
    h = hashlib.sha256()
    for f in frames:
        h.update(f.read_bytes())
    return h.hexdigest()


def main() -> int:
    ap = argparse.ArgumentParser(description="产出确定性演示 gif（EXEC_PLAN D2）")
    ap.add_argument("--demo", required=True, choices=sorted(DEMOS), help="演示配方")
    ap.add_argument("--seed", type=int, default=None,
                    help="本局 run seed（默认用配方值；同 seed → 同一串帧）")
    ap.add_argument("--beats", type=int, default=None,
                    help="截多少拍（仅 beats 模式；默认用配方值）")
    ap.add_argument("--fps", type=int, default=None, help="gif 帧率（默认用配方值）")
    ap.add_argument("--verify", action="store_true",
                    help="跑两遍并逐帧比对 sha256，自证确定性")
    args = ap.parse_args()

    require_tools()
    spec = DEMOS[args.demo]
    mode = spec["mode"]
    if mode == "sequence":
        fps = args.fps if args.fps is not None else demo_fps(spec)
        return build_sequence_demo(
            args.demo, spec, verify=args.verify, fps=fps,
            seed=args.seed, beats=args.beats)
    seed = args.seed if args.seed is not None else demo_seed(spec)
    fps = args.fps if args.fps is not None else demo_fps(spec)
    hold = int(spec.get("hold", DEFAULT_HOLD))
    if mode == "beats":
        shots = args.beats if args.beats is not None else spec["beats"]
        axis = f"{shots} 拍"
    else:
        if args.beats is not None:
            sys.exit(f"--beats 只对 beats 模式有意义，而 '{args.demo}' 是 steps 模式"
                     f"（要改帧数就改配方里那串 steps）")
        shots = len(spec["steps"]) + 1        # +1 = 起点那一屏（还没按任何按钮）
        axis = f"{shots} 步 × 每步停 {hold} 帧"
    raw = RAW_DIR / f"demo_{args.demo}"
    gif = DEMO_DIR / f"{args.demo}.gif"

    print(f"[1/{'3' if args.verify else '2'}] 截帧：{spec['desc']}（seed={seed}, {axis}）")
    print("      注意：会弹出 Godot 窗口并抢焦点——截图需要真 framebuffer，不能 --headless")
    frames = shoot_frames(args.demo, spec, seed, shots, raw)
    sizes = frame_sizes(frames)
    target = max(sizes, key=sizes.get)  # 取占多数的尺寸为基准
    if len(sizes) > 1:
        print(f"      [!] 截图分辨率不一致：{ {f'{w}x{h}': n for (w, h), n in sizes.items()} }")
        print(f"         已统一缩放到 {target[0]}x{target[1]}。这**不该再发生**——`shot_runner` 自 6e738a6 起在")
        print(f"         `_initialize` 里把窗口回钉到 SHOT_WINDOW_SIZE。看到这一行说明那道回钉失效了，先查它。")
    first = digest(frames)

    if args.verify:
        print(f"[2/3] 确定性自证：同参数重跑一遍逐帧比对")
        raw2 = RAW_DIR / f"demo_{args.demo}__verify"
        frames2 = shoot_frames(args.demo, spec, seed, shots, raw2)
        sizes2 = frame_sizes(frames2)
        second = digest(frames2)
        if first == second:
            print(f"      [OK] 逐帧字节一致 sha256={first[:16]}…")
            shutil.rmtree(raw2, ignore_errors=True)
        elif len(sizes) > 1 or len(sizes2) > 1 or set(sizes) != set(sizes2):
            # 先归因：尺寸漂移会让字节 hash 必然不等，但那不是模拟层的非确定性
            print(f"      [!] 两次字节 hash 不等，但**成因是截图分辨率漂移**，不是模拟非确定：")
            print(f"         run1={ {f'{w}x{h}': n for (w, h), n in sizes.items()} }  "
                  f"run2={ {f'{w}x{h}': n for (w, h), n in sizes2.items()} }")
            print(f"         要真正自证确定性，先修 `shot_runner` 的窗口回钉（SHOT_WINDOW_SIZE，6e738a6）。")
            print(f"         verify 帧保留在 {raw2.relative_to(ROOT)} 供排查。")
        else:
            sys.exit(
                f"[FAIL] 两次截帧不一致且尺寸相同（{first[:12]} != {second[:12]}）"
                f"——这是真正的非确定性，是个 bug。帧保留在 {raw2.relative_to(ROOT)}"
            )

    print(f"[{'3/3' if args.verify else '2/2'}] 合成 gif → {gif.relative_to(ROOT)}")
    gif_frames = expand_frames(frames, hold, raw)
    build_gif(raw, gif, fps, target)
    size_kb = gif.stat().st_size / 1024
    print(f"      {size_kb:.0f} KB / {gif_frames} 帧 / {fps} fps"
          + (f"（{shots} 个状态 × {hold}）" if hold > 1 else ""))
    if size_kb > 2048:
        print("      [!] 超过 2MB，考虑减少帧数或降 fps（README 里内嵌的 gif 越小越好）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
