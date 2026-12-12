#!/usr/bin/env python3
r"""STATUS 新鲜度门（CLAUDE.md「Session 结束三件套」的第三件 + ROADMAP §F 出口判据的机器化）。

背景：`STATUS.md` 是 session 之间**唯一**的交接载体。它一旦落后于实际交付，不只是"不准"——
实测已经出过「一条已反转的『不要做』指挥后来者去拆掉正在支撑存档兼容的迁移注册」这种
**主动破坏**。P2 花过一整棒人工复位，11 棒之内原样复发 → 缺的是机械化检查，不是提醒。

ROADMAP §F 的出口判据原文：
    `git log <STATUS 末次提交>..HEAD -- <lab>` 无「只改代码不改 STATUS」残留
本门就是这一条的可执行版。

用法（与 check_gd.py / check_rng.py / check_lab_boundary.py 一致）：
    python tools/check_status_freshness.py                      # 全量：报告每个 lab 的落后数
    python tools/check_status_freshness.py --threshold 0        # 收紧到 ROADMAP 原文字面（零容忍）
    python tools/check_status_freshness.py --exclude skeleton_lab --exclude loot_lab
    python tools/check_status_freshness.py --list-commits       # 逐条列出未被记账的提交

exit 0 = 全部 lab 在阈值内；exit 1 = 至少一个 lab 超阈值（打印 lab 名 + 落后数 + 提交）。

--------------------------------------------------------------------------------
判据一：「一个 lab 的代码在哪儿」
--------------------------------------------------------------------------------
- 默认 = `godot/labs/<lab>/`（该 lab 目录下的一切）。
- **`core_lab` 特例**：它的 CLAUDE.md 有显式例外条款——代码直接写 `godot/core/`，
  `godot/labs/core_lab/` 下只有文档 + `bench/`。故它的代码路径额外含 `godot/core/`。
  这个映射写在 `LAB_EXTRA_CODE_PATHS` 里，是**手写**的（同 check_lab_boundary 的
  WHITELIST 纪律：把已经写在文档里的人工判据抄成机器可查的常量，不做机械推导）。
- `godot/tests/` **不计入任何 lab**：测试目录不为单个 lab 所有（同 check_lab_boundary
  的扫描范围定案）。`tools/` 同理。
- 以 `_` 开头的目录（`_TEMPLATE`）不是真实 lab，跳过。

--------------------------------------------------------------------------------
判据二：「怎么算距离」
--------------------------------------------------------------------------------
落后数 = 区间 `<STATUS.md 末次提交>..HEAD` 内，**触碰了该 lab 代码路径下至少一个非文档
文件**的提交条数。

三个刻意的选择：

1. **计"提交条数"而非"天数/文件数"**。天数会被节假日噪声污染；文件数会让一次大重构
   看起来像十次失职。提交条数直接对应「有多少次交付没被记账」，也正是 ROADMAP 判据里
   `git log ...` 那条命令数出来的东西。

2. **纯文档提交不算「代码变了」**（`DOC_SUFFIXES`）。一个只改了 `CONTRACT.md` /
   `CLAUDE.md` / `SPEC.md` 的提交不会推高落后数。这是**故意的漏报**：任务书要求
   「宁可漏报不要误报」——误报会训练人忽略这道门，而这道门的全部价值在于它响的时候
   有人当真。代价是 CONTRACT 单独漂移（如 `CURRENT_SAVE_VERSION` 写 2 而代码是 3）
   本门抓不到；那是硬约束 #5 的范畴，靠 review 与 GUT 反漂移测试兜（见
   `test_save_manager.gd::test_contract_documents_current_save_version`）。

3. **只看已提交历史，不看工作区**。未提交的改动还没进交接面，此刻要求它进 STATUS
   属误报。（收工前的 `git status` 是人的职责，不是本门的。）

**STATUS.md 从未被提交过** → 报 `NEVER`，无条件计违规（这比"落后 N 条"更严重：
该 lab 的交接面从未存在过）。

--------------------------------------------------------------------------------
判据三：阈值
--------------------------------------------------------------------------------
`DEFAULT_THRESHOLD = 2`。

CLAUDE.md 的「Session 结束三件套」要求**每个 session 收尾更新该 lab 的 STATUS.md**，
故理论健康值是 0。不把默认阈值定成 0 的理由是它会在**正常的在途状态**下就响：

- 本仓库实测一个 session 通常产 1 个代码提交，偶尔 2（「主棒 + 紧随其后的小修正」，
  如 `116fd7d` S2 之后的 `2b92b00` 节点顺序修正）。
- 另有**跨 lab 顺带改动**：一棒的主体在 A lab，却往 B lab 的 `data/` 写了一个文件
  （实测 `d72dded` S3 把 `jingang_trial.json` 写进了 world_tile_lab）。这类改动天然
  落后 B lab 的 STATUS 一条，直到有人去补记。

于是 ≤2 = 「最多一个 session 在途」，≥3 = **至少跨过一次 session 边界仍未收尾**——
那时 STATUS 已经在误导下一个 session 了，正是本门要抓的那件事。

阈值是**默认值不是定案**：收工前想按 ROADMAP 原文字面验收就 `--threshold 0`；
正在被别的 session 持有的 lab 用 `--exclude <lab>` 豁免（同 EXEC_PLAN 的
「owns 独占」纪律——正在改的 lab 本来就不该被要求已经收尾）。

**报告面 vs 失败面是分开的**：无论是否超阈值，每个 lab 的落后数都会打印。落后 1 条
的 lab 看得见（该补记），但不会让门变红。
"""

import argparse
import subprocess
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent
LABS_REL = "godot/labs"
STATUS_NAME = "STATUS.md"

# 一个 session 在途的容忍量；理论健康值是 0，见模块 docstring「判据三」。
DEFAULT_THRESHOLD = 2

# 手写例外：某些 lab 的代码不在自己目录下（同 check_lab_boundary 的 WHITELIST 纪律，
# 把文档里已写明的人工判据抄成常量，不做机械推导）。
#   core_lab —— 其 CLAUDE.md 的显式例外条款：「代码直接写 godot/core/」。
LAB_EXTRA_CODE_PATHS = {
    "core_lab": ["godot/core"],
}

# 这些后缀的文件改动**不算**「代码变了」（刻意漏报，见模块 docstring「判据二」第 2 条）。
DOC_SUFFIXES = {".md"}

# 提交分隔标记（选控制字符，正常路径名不可能含它）。
_SEP = "\x01"


class GitError(RuntimeError):
    pass


def git(repo: Path, args: list) -> str:
    """跑一条 git 命令，返回 stdout（strip 尾部换行）。非 0 退出码 → GitError。"""
    proc = subprocess.run(
        ["git"] + args,
        cwd=str(repo),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if proc.returncode != 0:
        raise GitError("git %s 失败（exit %d）：%s" % (" ".join(args), proc.returncode, proc.stderr.strip()))
    return proc.stdout.rstrip("\n")


def discover_labs(repo: Path) -> list:
    """返回按名字排序的 lab 名列表：`godot/labs/` 下含 STATUS.md、且不以 `_` 开头的目录。"""
    labs_root = repo / LABS_REL
    if not labs_root.is_dir():
        return []
    out = []
    for d in sorted(labs_root.iterdir()):
        if not d.is_dir() or d.name.startswith("_") or d.name.startswith("."):
            continue
        if (d / STATUS_NAME).is_file():
            out.append(d.name)
    return out


def code_paths(lab: str) -> list:
    """该 lab 的代码路径（git pathspec，仓库相对，正斜杠）。"""
    return ["%s/%s" % (LABS_REL, lab)] + list(LAB_EXTRA_CODE_PATHS.get(lab, []))


def status_path(lab: str) -> str:
    return "%s/%s/%s" % (LABS_REL, lab, STATUS_NAME)


def last_commit_touching(repo: Path, paths: list) -> str:
    """末次触碰 paths 的提交 sha；从未被触碰过 → ""。"""
    out = git(repo, ["log", "-1", "--format=%H", "--"] + paths)
    return out.strip()


def _parse_log_with_names(text: str) -> list:
    """解析 `git log --format=<SEP>%H<SEP>%s --name-only` 的输出为 [(sha, subject, [files])]。"""
    commits = []
    cur = None
    for raw in text.split("\n"):
        line = raw.rstrip("\r")
        if line.startswith(_SEP):
            body = line[len(_SEP):]
            sha, _, subject = body.partition(_SEP)
            cur = (sha.strip(), subject, [])
            commits.append(cur)
        elif line.strip() and cur is not None:
            cur[2].append(line.strip())
    return commits


def is_code_change(files: list) -> bool:
    """这批（已被 pathspec 限定在 lab 代码路径内的）文件里，有没有非文档文件。"""
    return any(Path(f).suffix.lower() not in DOC_SUFFIXES for f in files)


def commits_behind(repo: Path, lab: str) -> tuple:
    """返回 (status_sha, [(sha, subject), ...])。

    列表 = STATUS 末次提交之后、触碰该 lab 代码路径且**含非文档文件**的提交（新→旧）。
    `status_sha == ""` 表示 STATUS.md 从未被提交过，此时扫全历史。
    """
    paths = code_paths(lab)
    status_sha = last_commit_touching(repo, [status_path(lab)])
    rev_range = ["%s..HEAD" % status_sha] if status_sha else ["HEAD"]
    fmt = "--format=%s%%H%s%%s" % (_SEP, _SEP)
    text = git(repo, ["log", fmt, "--name-only"] + rev_range + ["--"] + paths)
    behind = [(sha, subj) for sha, subj, files in _parse_log_with_names(text) if is_code_change(files)]
    return status_sha, behind


def check(repo: Path, threshold: int = DEFAULT_THRESHOLD, exclude=()) -> tuple:
    """返回 (rows, exit_code)。row = dict(lab, status_sha, behind, excluded, failed)。"""
    excluded = set(exclude or ())
    rows = []
    failed_any = False
    for lab in discover_labs(repo):
        status_sha, behind = commits_behind(repo, lab)
        never = status_sha == ""
        is_excluded = lab in excluded
        failed = (not is_excluded) and (never or len(behind) > threshold)
        failed_any = failed_any or failed
        rows.append({
            "lab": lab,
            "status_sha": status_sha,
            "never": never,
            "behind": behind,
            "excluded": is_excluded,
            "failed": failed,
        })
    return rows, (1 if failed_any else 0)


def format_report(rows: list, threshold: int, list_commits: bool = False) -> str:
    lines = []
    width = max([len(r["lab"]) for r in rows], default=4)
    for r in rows:
        n = len(r["behind"])
        if r["excluded"]:
            mark, note = "EXEMPT", "（--exclude 豁免）"
        elif r["never"]:
            mark, note = "NEVER ", "（STATUS.md 从未提交）"
        elif r["failed"]:
            mark, note = "STALE ", "（超阈值 %d）" % threshold
        else:
            mark, note = "ok    ", ""
        lines.append("  %s %-*s 落后 %d 个代码提交%s" % (mark, width, r["lab"], n, note))
        if (list_commits or r["failed"]) and r["behind"]:
            for sha, subj in r["behind"]:
                lines.append("           %s %s" % (sha[:7], subj))
    stale = [r["lab"] for r in rows if r["failed"]]
    lines.append(
        "check_status_freshness: %d 个 lab，阈值 %d，%d 个超标%s"
        % (len(rows), threshold, len(stale), ("：" + "、".join(stale)) if stale else "")
    )
    if stale:
        lines.append(
            "        修法：覆盖式重写这些 lab 的 STATUS.md（只写 已知问题 / 下次建议 / 不要做），"
            "并核对「不要做」里有没有已被后续交付反转的条目——那是最危险的一类腐烂。"
        )
    return "\n".join(lines)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        prog="check_status_freshness.py",
        description="STATUS.md 新鲜度门：比较每个 lab 的 STATUS 末次提交与其代码路径的提交距离。",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__,
    )
    parser.add_argument(
        "--threshold", type=int, default=DEFAULT_THRESHOLD,
        help="容忍的落后提交数（默认 %d；--threshold 0 = ROADMAP §F 原文字面的零容忍）" % DEFAULT_THRESHOLD,
    )
    parser.add_argument(
        "--exclude", action="append", default=[], metavar="LAB",
        help="豁免某个 lab（可重复）。用于「正在被别的 session 持有、还没到收尾」的 lab。",
    )
    parser.add_argument(
        "--list-commits", action="store_true",
        help="对每个 lab 都逐条列出未被记账的提交（默认只对超标的 lab 列）。",
    )
    parser.add_argument(
        "--repo", default=str(REPO), metavar="DIR",
        help="仓库根目录（默认 = 本脚本所在仓库；自测用）。",
    )
    args = parser.parse_args(argv)

    repo = Path(args.repo).resolve()
    try:
        rows, code = check(repo, args.threshold, args.exclude)
    except GitError as exc:
        print("check_status_freshness: %s" % exc)
        return 2
    if not rows:
        print("check_status_freshness: 未发现任何带 STATUS.md 的 lab（%s/%s）" % (repo, LABS_REL))
        return 0
    print(format_report(rows, args.threshold, args.list_commits))
    return code


if __name__ == "__main__":
    sys.exit(main())
