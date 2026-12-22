#!/usr/bin/env python3
"""
M104-Progress — Repo-Wide Unified Project Progress & Options Dashboard Generator
(`全仓统一进度与选项仪表盘生成器`).

Aggregates ONE deterministic, zero-hardcoded-metric Markdown dashboard
(`reports/bevy_showcase/UNIFIED_PROJECT_PROGRESS.md`, English-first / Chinese-auxiliary)
directly from live machine-readable repository & governance sources:
  (a) Bevy 8-Pillar Progress SSOT (`reports/bevy_showcase/UNIFIED_PROGRESS_SNAPSHOT.json`)
  (b) Monotonic Critic Ratchet Policy (`tools/check_critic_ratchet.py` + `tools/critic_policy.json`)
  (c) Progress Anti-Drift Gate (`tools/check_progress_sync.py`)
  (d) Godot & Lore Governance Facts (`tools/check_docs.py` + `tools/check_status_freshness.py`)
  (e) Unmerged Branch Git Inventory (`origin/main..HEAD` + upstream-equivalent anchor scan)
  (f) Read-Only Sibling Research Adoption Matrix (Reports 74 / 75 / 76)

Usage (EN-first / ZH-aux):
    python tools/unified_progress_dashboard.py
    python tools/unified_progress_dashboard.py --include-live-git --stdout
    python tools/unified_progress_dashboard.py --out E:\\tmp\\jianghu\\verify_dashboard.md
    python tools/unified_progress_dashboard.py --check
    python tools/unified_progress_dashboard.py --strict
"""

from __future__ import annotations

import argparse
import dataclasses
import hashlib
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

# Ensure clean UTF-8 output under Windows PowerShell / piped stdout.
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO_ROOT = Path(__file__).resolve().parent.parent
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools import check_critic_ratchet as cr  # noqa: E402
from tools import check_docs as cd  # noqa: E402
from tools import check_progress_sync as ps  # noqa: E402
from tools import check_status_freshness as csf  # noqa: E402

DEFAULT_REPORTS_DIR = REPO_ROOT / "reports" / "bevy_showcase"
DEFAULT_SNAPSHOT_PATH = DEFAULT_REPORTS_DIR / "UNIFIED_PROGRESS_SNAPSHOT.json"
DEFAULT_LEDGER_MD_PATH = DEFAULT_REPORTS_DIR / "M97_GAP_COMPLETION_LEDGER.md"
DEFAULT_POLICY_PATH = REPO_ROOT / "tools" / "critic_policy.json"
DEFAULT_CLIENT_SRC_DIR = REPO_ROOT / "rust" / "crates" / "jianghu_client" / "src"
DEFAULT_OUTPUT_PATH = DEFAULT_REPORTS_DIR / "UNIFIED_PROJECT_PROGRESS.md"
DEFAULT_SIBLING_REPORTS_DIR = Path(
    os.environ.get("JIANGHU_SIBLING_REPORTS_DIR", r"E:\Dev\Bevy\survival-lab-audit\reports")
)

SIBLING_REPORT_SPECS: tuple[tuple[str, str, str, str], ...] = (
    (
        "Report 74",
        "74-frontier-dual-gpu-slm-acoustics-poc.md",
        "Dual-GPU 8060S Async System-2 SLM & 3D OBVHS Acoustics (`slm_acoustic_core`)",
        "双卡8060S异步小模型对话与3D声学光线追踪 (`slm_acoustic_core`)",
    ),
    (
        "Report 75",
        "75-swarm-v17-blakey-cinema-and-cc0-apose-chargen-v21.md",
        "`ResidentDNA v2.1` (`SynthesisOptions`) + `45 deg` A-Pose CC0 Rig + Zero-Sliver OGC",
        "`ResidentDNA v2.1` 约束合成 + 45度A-Pose CC0素模 + 零穿模OGC",
    ),
    (
        "Report 76",
        "76-prod-v48-unified-progress-twomode-gameplay-and-gap-closure.md",
        "Prod `v48` Unified Delivery: Two-Mode Gameplay, Dual-GPU Parity, `lisp_film`, `Q-004`, `124/124` Critic",
        "生产版v48统一交付：双视角玩法、双卡一致、`lisp_film`、`Q-004`与124项质检",
    ),
)

_GIT_RECORD_SEP = "\x1e"
_GIT_FIELD_SEP = "\x1f"


@dataclass
class CommitEntry:
    sha_short: str
    sha_full: str
    date: str
    subject: str
    kind: str  # "CODE" or "STATUS_RECORD"
    files: tuple[str, ...]
    subsystems: tuple[str, ...]


@dataclass
class GitBranchInventory:
    available: bool
    branch: str = "unknown"
    head_short: str = "unknown"
    head_subject: str = ""
    upstream_ref: str = "origin/main"
    upstream_short: str = "unknown"
    upstream_subject: str = ""
    merge_base_short: str = "unknown"
    raw_ahead_count: int = 0
    raw_behind_count: int = 0
    anchor_short: str = ""
    anchor_subject: str = ""
    commits: list[CommitEntry] = field(default_factory=list)
    code_commit_count: int = 0
    status_commit_count: int = 0
    subsystem_counts: dict[str, int] = field(default_factory=dict)
    integration_status: str = "UNAVAILABLE"
    error: str = ""


@dataclass
class DocsGovernanceSummary:
    facts: dict[str, int]
    godot_gates: list[str]
    bevy_gates: list[str]
    all_python_gates: list[str]
    scanned_docs: int
    total_findings: int
    gate_findings: int
    non_gate_findings: int
    roster_gaps: int
    non_readme_findings: int
    readme_findings: list[dict[str, Any]]
    all_findings: list[dict[str, Any]]
    roster_gap_details: list[dict[str, Any]]
    gate_roster_ok: bool
    full_ok: bool


@dataclass
class FreshnessSummary:
    available: bool
    ok: bool
    threshold: int
    lab_count: int
    stale_labs: list[str]
    rows: list[dict[str, Any]]
    error: str = ""


@dataclass
class SiblingReportDigest:
    report_id: str
    filename: str
    title_en: str
    title_zh: str
    present: bool
    date: str
    parsed_highlights: list[str]


@dataclass
class DashboardData:
    snapshot_valid: bool
    snapshot_errors: list[str]
    snapshot: dict[str, Any]
    progress_sync: ps.SyncCheckResult
    critic_ratchet: cr.RatchetGateResult
    critic_policy: dict[str, Any]
    critic_downgrade_errors: list[str]
    docs_gov: DocsGovernanceSummary
    freshness: FreshnessSummary
    git_inventory: GitBranchInventory
    sibling_reports: list[SiblingReportDigest]
    core_gates_ok: bool
    all_checks_ok: bool
    core_passed: int
    core_total: int
    overall_verdict_code: str
    overall_verdict_en: str
    overall_verdict_zh: str
    core_verdict_code: str
    failures: list[str]
    advisories: list[str]
    dashboard_digest: str


def _run_git(repo: Path, args: list[str]) -> tuple[bool, str, str]:
    try:
        proc = subprocess.run(
            ["git"] + args,
            cwd=str(repo),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
    except OSError as exc:
        return False, "", str(exc)
    return proc.returncode == 0, proc.stdout.rstrip("\n"), proc.stderr.strip()


def _classify_subsystem(rel_path: str) -> str:
    norm = rel_path.replace("\\", "/")
    if norm == "rust/STATUS.md":
        return "rust/STATUS.md"
    if norm == "rust/CONTRACT.md":
        return "rust/CONTRACT.md"
    if norm.startswith("rust/crates/"):
        parts = norm.split("/")
        if len(parts) >= 3:
            return parts[2]
    if norm.startswith("rust/assets/"):
        return "rust/assets"
    if norm.startswith("tools/"):
        return "tools"
    if norm.startswith("docs/"):
        return "docs"
    if norm.startswith("reports/"):
        return "reports"
    if norm.startswith("godot/"):
        return "godot"
    return norm.split("/")[0] if "/" in norm else norm


def _parse_commit_log(raw_log: str) -> list[CommitEntry]:
    entries: list[CommitEntry] = []
    for chunk in raw_log.split(_GIT_RECORD_SEP):
        chunk = chunk.strip("\r\n")
        if not chunk:
            continue
        lines = [ln.rstrip("\r") for ln in chunk.split("\n")]
        header = lines[0]
        parts = header.split(_GIT_FIELD_SEP)
        if len(parts) < 4:
            continue
        sha_full, sha_short, date_str, subject = parts[0], parts[1], parts[2], parts[3]
        files = tuple(sorted({ln.strip() for ln in lines[1:] if ln.strip()}))
        subsystems = tuple(sorted({_classify_subsystem(f) for f in files}))
        kind = "STATUS_RECORD" if (len(files) == 1 and files[0] == "rust/STATUS.md") else "CODE"
        entries.append(
            CommitEntry(
                sha_short=sha_short,
                sha_full=sha_full,
                date=date_str,
                subject=subject,
                kind=kind,
                files=files,
                subsystems=subsystems,
            )
        )
    return entries


def collect_git_inventory(repo: Path, upstream_ref: str = "origin/main") -> GitBranchInventory:
    """Collect read-only branch divergence & post-anchor unmerged commit inventory."""
    ok_top, _, err_top = _run_git(repo, ["rev-parse", "--is-inside-work-tree"])
    if not ok_top:
        return GitBranchInventory(
            available=False,
            upstream_ref=upstream_ref,
            integration_status="NO_GIT_WORKTREE",
            error=err_top or "Not a git repository",
        )

    _, branch, _ = _run_git(repo, ["branch", "--show-current"])
    branch = branch.strip() or "(detached HEAD)"
    ok_head, head_line, err_head = _run_git(repo, ["log", "-1", "--format=%h" + _GIT_FIELD_SEP + "%s", "HEAD"])
    if not ok_head:
        return GitBranchInventory(
            available=False,
            branch=branch,
            upstream_ref=upstream_ref,
            integration_status="NO_HEAD_COMMIT",
            error=err_head or "Unable to resolve HEAD",
        )
    head_short, _, head_subject = head_line.partition(_GIT_FIELD_SEP)

    resolved_ref = upstream_ref
    ok_up, up_line, _ = _run_git(repo, ["log", "-1", "--format=%h" + _GIT_FIELD_SEP + "%s", resolved_ref])
    if not ok_up and resolved_ref == "origin/main":
        resolved_ref = "main"
        ok_up, up_line, _ = _run_git(repo, ["log", "-1", "--format=%h" + _GIT_FIELD_SEP + "%s", resolved_ref])
    if not ok_up:
        return GitBranchInventory(
            available=True,
            branch=branch,
            head_short=head_short,
            head_subject=head_subject,
            upstream_ref=upstream_ref,
            integration_status="UPSTREAM_REF_NOT_FOUND",
            error=f"Upstream ref `{upstream_ref}` not found",
        )
    upstream_short, _, upstream_subject = up_line.partition(_GIT_FIELD_SEP)

    _, mb_full, _ = _run_git(repo, ["merge-base", resolved_ref, "HEAD"])
    merge_base_short = mb_full[:8] if mb_full else "unknown"

    ok_cnt, lr_out, _ = _run_git(repo, ["rev-list", "--left-right", "--count", f"{resolved_ref}...HEAD"])
    raw_behind, raw_ahead = 0, 0
    if ok_cnt and lr_out:
        toks = lr_out.split()
        if len(toks) == 2 and toks[0].isdigit() and toks[1].isdigit():
            raw_behind, raw_ahead = int(toks[0]), int(toks[1])

    # Use `git cherry -v <upstream> HEAD` to detect squash-merged upstream-equivalent anchors
    # dynamically without hardcoding commit SHAs.
    anchor_full = ""
    anchor_short = ""
    anchor_subject = ""
    ok_cherry, cherry_out, _ = _run_git(repo, ["cherry", "-v", resolved_ref, "HEAD"])
    if ok_cherry and cherry_out:
        for line in cherry_out.splitlines():
            line = line.strip()
            if line.startswith("- "):
                rest = line[2:].strip()
                sha_part, _, subj_part = rest.partition(" ")
                if sha_part:
                    anchor_full = sha_part
                    anchor_short = sha_part[:8]
                    anchor_subject = subj_part.strip()

    rev_range = f"{anchor_full}..HEAD" if anchor_full else f"{resolved_ref}..HEAD"
    fmt = f"{_GIT_RECORD_SEP}%H{_GIT_FIELD_SEP}%h{_GIT_FIELD_SEP}%ad{_GIT_FIELD_SEP}%s"
    ok_log, log_out, _ = _run_git(
        repo,
        ["log", "--reverse", "--date=short", f"--format={fmt}", "--name-only", rev_range],
    )
    commits = _parse_commit_log(log_out) if (ok_log and log_out) else []
    code_count = sum(1 for c in commits if c.kind == "CODE")
    status_count = sum(1 for c in commits if c.kind == "STATUS_RECORD")

    sub_counts: dict[str, int] = {}
    for c in commits:
        for sub in c.subsystems:
            sub_counts[sub] = sub_counts.get(sub, 0) + 1
    sub_counts = dict(sorted(sub_counts.items(), key=lambda kv: (-kv[1], kv[0])))

    if not commits and raw_ahead == 0:
        integ_status = "IN_SYNC_WITH_UPSTREAM"
    elif anchor_short and commits:
        integ_status = "UNMERGED_POST_ANCHOR_COMMITS_AHEAD_OF_UPSTREAM"
    elif commits:
        integ_status = "UNMERGED_COMMITS_AHEAD_OF_UPSTREAM"
    else:
        integ_status = "SQUASH_DIVERGED_NO_NEW_COMMITS_POST_ANCHOR"

    return GitBranchInventory(
        available=True,
        branch=branch,
        head_short=head_short,
        head_subject=head_subject,
        upstream_ref=resolved_ref,
        upstream_short=upstream_short,
        upstream_subject=upstream_subject,
        merge_base_short=merge_base_short,
        raw_ahead_count=raw_ahead,
        raw_behind_count=raw_behind,
        anchor_short=anchor_short,
        anchor_subject=anchor_subject,
        commits=commits,
        code_commit_count=code_count,
        status_commit_count=status_count,
        subsystem_counts=sub_counts,
        integration_status=integ_status,
    )


def collect_docs_governance(repo: Path) -> DocsGovernanceSummary:
    """Measure live Godot + Bevy/Unified doc & gate facts via `tools/check_docs.py`."""
    facts = cd.measure(repo)
    godot_gates = cd.list_gate_names(repo)
    bevy_gates = cd.list_bevy_gate_names(repo)
    all_python_gates = cd.list_all_python_gate_names(repo)
    findings, scanned = cd.scan_paths(cd.DOC_TARGETS, facts, repo=repo)
    gaps = cd.scan_roster_paths(cd.DOC_TARGETS, godot_gates, repo=repo)

    all_findings_d = [
        {
            "file": f.file,
            "line": f.line,
            "fact": f.fact,
            "claimed": f.claimed,
            "actual": f.actual,
            "lower_bound": f.lower_bound,
        }
        for f in findings
    ]
    readme_findings = [d for d in all_findings_d if d["file"] == "README.md"]
    non_readme_findings = sum(1 for d in all_findings_d if d["file"] != "README.md")
    gate_findings = sum(1 for d in all_findings_d if d["fact"] in cd.GATE_COUNT_FACTS)
    non_gate_findings = len(all_findings_d) - gate_findings
    gap_details = [
        {
            "file": g.file,
            "line": g.line,
            "missing": list(g.missing),
            "named": g.named,
            "total": g.total,
        }
        for g in gaps
    ]

    gate_roster_ok = (gate_findings == 0) and (len(gaps) == 0) and (non_readme_findings == 0)
    full_ok = (len(findings) == 0) and (len(gaps) == 0)
    return DocsGovernanceSummary(
        facts=facts,
        godot_gates=godot_gates,
        bevy_gates=bevy_gates,
        all_python_gates=all_python_gates,
        scanned_docs=scanned,
        total_findings=len(findings),
        gate_findings=gate_findings,
        non_gate_findings=non_gate_findings,
        roster_gaps=len(gaps),
        non_readme_findings=non_readme_findings,
        readme_findings=readme_findings,
        all_findings=all_findings_d,
        roster_gap_details=gap_details,
        gate_roster_ok=gate_roster_ok,
        full_ok=full_ok,
    )


def collect_status_freshness(repo: Path, threshold: int = csf.DEFAULT_THRESHOLD) -> FreshnessSummary:
    """Measure per-lab Godot `STATUS.md` freshness via `tools/check_status_freshness.py`."""
    labs = csf.discover_labs(repo)
    if not labs:
        return FreshnessSummary(
            available=True,
            ok=True,
            threshold=threshold,
            lab_count=0,
            stale_labs=[],
            rows=[],
        )
    try:
        rows, code = csf.check(repo, threshold=threshold)
    except csf.GitError as exc:
        return FreshnessSummary(
            available=False,
            ok=False,
            threshold=threshold,
            lab_count=len(labs),
            stale_labs=[],
            rows=[],
            error=str(exc),
        )
    formatted_rows = [
        {
            "lab": r["lab"],
            "behind_count": len(r["behind"]),
            "never": r["never"],
            "failed": r["failed"],
            "status_sha": r["status_sha"][:8] if r["status_sha"] else "",
        }
        for r in rows
    ]
    stale = [r["lab"] for r in rows if r["failed"]]
    return FreshnessSummary(
        available=True,
        ok=(code == 0),
        threshold=threshold,
        lab_count=len(rows),
        stale_labs=stale,
        rows=formatted_rows,
    )


def _extract_sibling_highlights(report_id: str, text: str) -> tuple[str, list[str]]:
    m_date = re.search(r"\*\*Date:\*\*\s*`?(\d{4}-\d{2}-\d{2})`?", text)
    date_s = m_date.group(1) if m_date else "unknown"
    highlights: list[str] = []

    if report_id == "Report 74":
        m_32 = re.search(r"Subsystem A[^\n]*?`32` Moving Sources[^\n]*?\|\s*\*\*`([0-9.]+ ms)`\*\*", text)
        m_128 = re.search(r"Scaling Ceiling \(`128` Moving Sources\)[^\n]*?\|\s*\*\*`([0-9.]+ ms)`\*\*", text)
        m_npc = re.search(r"`1,000` Concurrent NPC Evaluations[^\n]*?\|\s*\*\*`([0-9.]+ ms)`\*\*", text)
        m_fw = re.search(r"\*\*`(\d+/\d+)` classes blocked \(`(\d+/\d+)` hostile rejected\)\*\*", text)
        m_st = re.search(r"\*\*`(\d+ / \d+)` stalls \(`([0-9.]+ FPS)`\)", text)
        if m_32:
            highlights.append(f"32-source OBVHS acoustics mean `{m_32.group(1)}`")
        if m_128:
            highlights.append(f"128-source ceiling `{m_128.group(1)}`")
        if m_npc:
            highlights.append(f"1,000 concurrent NPCs `{m_npc.group(1)}`")
        if m_fw:
            highlights.append(f"SLM firewall `{m_fw.group(1)}` blocked (`{m_fw.group(2)}` hostile, `0` FP)")
        if m_st:
            highlights.append(f"Latency-cliff ablation `{m_st.group(1)}` stalls at `{m_st.group(2)}`")
    elif report_id == "Report 75":
        m_1m = re.search(r"`1M` synth in \*\*`([0-9.]+ ms)`\*\*", text)
        m_sk = re.search(r"`(0/10,000)` male skirt/heel mismatches", text)
        m_glb = re.search(r"GLB_V21_CONTRACT_AUDIT passed=(\d+/\d+) apose45=(\w+) cc0_clean=(\w+)", text)
        m_ogc = re.search(r"shirt_vs_jacket_overlap_tris`\s*\|\s*`([\d,]+)`\s*\|\s*\*\*`(\d+)`\*\*", text)
        if m_1m:
            highlights.append(f"`ResidentDNA v2.1` `1M` synth `{m_1m.group(1)}` (`64 B`, `SynthesisOptions`)")
        if m_sk:
            highlights.append(f"Constraint coherence `{m_sk.group(1)}` male skirt/heel mismatches")
        if m_glb:
            highlights.append(f"CC0 45-deg A-pose GLB audit `{m_glb.group(1)}` PASS (`apose45={m_glb.group(2)}`)")
        if m_ogc:
            highlights.append(f"Zero-sliver OGC `f108` `{m_ogc.group(1)} -> {m_ogc.group(2)}` overlap tris")
    elif report_id == "Report 76":
        m_crit = re.search(r"Verdict:\*\*\s*\*\*`(\d+\s*/\s*\d+\s+PASS)`\*\*[^\n]*?Harmonic Balance\s*`([0-9.]+ / 100)`", text)
        m_net = re.search(r"`([0-9.]+%)`\s*Raw\s*[−-]\s*`([0-9.]+%)`\s*Open Gaps\s*=\s*`([0-9.]+%)`\s*Net Completion", text)
        m_once = re.search(r"`adapter\.rs`\s*`OnceLock`\s*DXC Cache", text)
        m_lisp = re.search(r"`lisp_film`\s*\(`(8/8)` blocklist,\s*`(< 0\.5 ms)` hot-reload\)", text)
        if m_crit:
            highlights.append(f"Master Critic `{m_crit.group(1)}` (Harmonic `{m_crit.group(2)}`)")
        if m_net:
            highlights.append(f"Sibling Report-70 Net `{m_net.group(3)}` (`{m_net.group(1)}` Raw - `{m_net.group(2)}` Gaps)")
        if m_lisp:
            highlights.append(f"`lisp_film` spec plane (`{m_lisp.group(1)}` blocklist, `{m_lisp.group(2)}` hot-reload)")
        if m_once:
            highlights.append("P1 quick-win: `OnceLock` DXC path cache (`adapter.rs`)")

    return date_s, highlights


_COMMITTED_SIBLING_ROW_RE = re.compile(
    r"^\|\s*\*\*(Report \d+)\*\*\s*\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|\s*"
    r"\*\*(READ-ONLY OK|UNAVAILABLE)\*\*\s*\|\s*(.+?)\s*\|$"
)


def parse_committed_sibling_reports(markdown_text: str) -> list[SiblingReportDigest] | None:
    """
    Parse Section 6.1 external sibling report rows from an existing committed dashboard.

    Used strictly by `--check` on standalone clean clones where the external sibling
    repository (`survival-lab-audit`) is absent on disk, so `--check` still verifies
    100% byte-exact parity and digest integrity across every repo-owned governance
    surface without false-failing due to missing external sibling files.
    """
    rows_by_id: dict[str, tuple[str, str, bool, list[str]]] = {}
    for line in markdown_text.splitlines():
        m = _COMMITTED_SIBLING_ROW_RE.match(line.strip())
        if not m:
            continue
        rid, date_s, filename, avail, hl_raw = m.groups()
        present = avail == "READ-ONLY OK"
        highlights = (
            [tok.strip() for tok in hl_raw.split(";") if tok.strip()]
            if present and hl_raw.strip() != "(report not present at path)"
            else []
        )
        rows_by_id[rid] = (date_s, filename, present, highlights)

    reconstructed: list[SiblingReportDigest] = []
    for report_id, expected_filename, title_en, title_zh in SIBLING_REPORT_SPECS:
        row = rows_by_id.get(report_id)
        if row is None or row[1] != expected_filename:
            return None
        date_s, filename, present, highlights = row
        reconstructed.append(
            SiblingReportDigest(
                report_id=report_id,
                filename=filename,
                title_en=title_en,
                title_zh=title_zh,
                present=present,
                date=date_s,
                parsed_highlights=highlights,
            )
        )
    return reconstructed


def compute_dashboard_digest(
    *,
    snapshot: dict[str, Any],
    progress_sync: ps.SyncCheckResult,
    critic_result: cr.RatchetGateResult,
    docs_gov: DocsGovernanceSummary,
    freshness: FreshnessSummary,
    git_inv: GitBranchInventory,
    sibling_reports: list[SiblingReportDigest],
) -> str:
    """Compute the deterministic 16-hex SHA-256 provenance digest for dashboard inputs."""
    digest_payload = {
        "snapshot_hash": snapshot.get("state_hash_hex", ""),
        "milestone_tag": snapshot.get("milestone_tag", ""),
        "honest_bps": snapshot.get("rollup", {}).get("honest_overall_bps"),
        "progress_sync_ok": progress_sync.ok,
        "progress_sync_violations": progress_sync.violations,
        "critic_ok": critic_result.ok,
        "critic_axes": [(ev.rule.section, ev.rule.policy_key, ev.measured, ev.passed) for ev in critic_result.evaluations],
        "docs_facts": docs_gov.facts,
        "docs_findings": docs_gov.all_findings,
        "docs_gaps": docs_gov.roster_gap_details,
        "freshness_ok": freshness.ok,
        "freshness_rows": freshness.rows,
        "git_head": git_inv.head_short,
        "git_upstream": git_inv.upstream_short,
        "git_anchor": git_inv.anchor_short,
        "git_commit_shas": [c.sha_short for c in git_inv.commits],
        "sibling_present": [(s.report_id, s.present, s.date, s.parsed_highlights) for s in sibling_reports],
    }
    digest_bytes = json.dumps(digest_payload, sort_keys=True, ensure_ascii=False).encode("utf-8")
    return hashlib.sha256(digest_bytes).hexdigest()[:16]


def collect_sibling_reports(sibling_dir: Path | None) -> list[SiblingReportDigest]:
    """Read-only extraction of verified metrics from sibling Reports 74, 75, 76."""
    digests: list[SiblingReportDigest] = []
    for report_id, filename, title_en, title_zh in SIBLING_REPORT_SPECS:
        fpath = (sibling_dir / filename) if sibling_dir is not None else None
        if fpath is not None and fpath.is_file():
            text = fpath.read_text(encoding="utf-8", errors="replace")
            date_s, highlights = _extract_sibling_highlights(report_id, text)
            digests.append(
                SiblingReportDigest(
                    report_id=report_id,
                    filename=filename,
                    title_en=title_en,
                    title_zh=title_zh,
                    present=True,
                    date=date_s,
                    parsed_highlights=highlights,
                )
            )
        else:
            digests.append(
                SiblingReportDigest(
                    report_id=report_id,
                    filename=filename,
                    title_en=title_en,
                    title_zh=title_zh,
                    present=False,
                    date="unavailable",
                    parsed_highlights=[],
                )
            )
    return digests


def collect_dashboard_data(
    *,
    repo_root: Path = REPO_ROOT,
    snapshot_path: Path = DEFAULT_SNAPSHOT_PATH,
    ledger_md_path: Path = DEFAULT_LEDGER_MD_PATH,
    policy_path: Path = DEFAULT_POLICY_PATH,
    reports_dir: Path = DEFAULT_REPORTS_DIR,
    client_src_dir: Path = DEFAULT_CLIENT_SRC_DIR,
    sibling_reports_dir: Path | None = DEFAULT_SIBLING_REPORTS_DIR,
    upstream_ref: str = "origin/main",
    include_live_git: bool = False,
    freshness_override: FreshnessSummary | None = None,
    git_override: GitBranchInventory | None = None,
) -> DashboardData:
    """Gather all live machine-readable governance, progress, git, and sibling signals."""
    # (a) Snapshot JSON
    snapshot_errors: list[str] = []
    snapshot: dict[str, Any] = {}
    if not snapshot_path.is_file():
        snapshot_errors.append(f"Missing snapshot JSON: {snapshot_path}")
    else:
        try:
            raw_snap = json.loads(snapshot_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            snapshot_errors.append(f"Invalid JSON in {snapshot_path}: {exc}")
        else:
            snapshot, schema_errs = ps._normalize_snapshot(raw_snap)
            snapshot_errors.extend(schema_errs)
            if not schema_errs:
                snapshot["formula"] = str(raw_snap.get("formula", ""))
                snapshot_errors.extend(ps.verify_report70_invariants(snapshot))
    snapshot_valid = len(snapshot_errors) == 0 and bool(snapshot)

    # (b) Critic Ratchet Gate
    critic_result, critic_policy, critic_downgrade_errors = cr.run_critic_ratchet_check(
        policy_path=policy_path,
        reports_dir=reports_dir,
    )

    # (c) Progress Sync Anti-Drift Gate
    progress_sync = ps.run_progress_sync_check(
        snapshot_path=snapshot_path,
        ledger_md_path=ledger_md_path,
        client_src_dir=client_src_dir,
    )

    # (d) Godot & Lore Governance Facts
    docs_gov = collect_docs_governance(repo_root)
    freshness = (
        freshness_override
        if freshness_override is not None
        else collect_status_freshness(repo_root)
    )

    # (e) Git Branch Inventory (opt-in via `--include-live-git` so committed dashboards
    # remain commit-invariant and never self-invalidate `--check` when HEAD advances).
    if git_override is not None:
        git_inv = git_override
    elif include_live_git:
        git_inv = collect_git_inventory(repo_root, upstream_ref=upstream_ref)
    else:
        git_inv = GitBranchInventory(
            available=False,
            upstream_ref=upstream_ref,
            integration_status="OMITTED_COMMIT_INVARIANT",
            error="",
        )

    # (f) Sibling Research Digests (read-only)
    sibling_reports = collect_sibling_reports(sibling_reports_dir)

    # Compute Honest Zero-Greenwashing Verdicts
    failures: list[str] = []
    advisories: list[str] = []

    if not snapshot_valid:
        for err in snapshot_errors:
            failures.append(f"[SNAPSHOT] {err}")

    if not progress_sync.ok:
        for v in progress_sync.violations:
            failures.append(f"[PROGRESS_SYNC] {v}")

    if not critic_result.ok:
        for err in critic_downgrade_errors:
            failures.append(f"[CRITIC_RATCHET] {err}")
        for err in critic_result.parse_errors:
            failures.append(f"[CRITIC_RATCHET] {err}")
        for ev in critic_result.evaluations:
            if not ev.passed:
                failures.append(
                    f"[CRITIC_RATCHET] `{ev.rule.section}.{ev.rule.policy_key}` failed: "
                    f"measured={ev.measured} vs gate {ev.rule.comparator} {ev.threshold} (margin={ev.margin})"
                )

    if not freshness.ok:
        if freshness.error:
            failures.append(f"[STATUS_FRESHNESS] {freshness.error}")
        elif freshness.stale_labs:
            failures.append(
                f"[STATUS_FRESHNESS] Stale Godot lab STATUS.md beyond threshold {freshness.threshold}: "
                + ", ".join(freshness.stale_labs)
            )
        else:
            failures.append("[STATUS_FRESHNESS] Lab STATUS freshness check failed.")

    if not docs_gov.gate_roster_ok:
        if docs_gov.gate_findings > 0:
            failures.append(
                f"[CHECK_DOCS] {docs_gov.gate_findings} gate-count mismatch(es) in live docs."
            )
        if docs_gov.roster_gaps > 0:
            for g in docs_gov.roster_gap_details:
                failures.append(
                    f"[CHECK_DOCS] `{g['file']}:{g['line']}` missing gate(s) from roster: {', '.join(g['missing'])}"
                )
        if docs_gov.non_readme_findings > 0:
            failures.append(
                f"[CHECK_DOCS] {docs_gov.non_readme_findings} doc-number finding(s) in non-README live docs."
            )
    elif docs_gov.total_findings > 0:
        advisories.append(
            f"[CHECK_DOCS] {docs_gov.total_findings} pre-existing non-gate doc drift finding(s) in `README.md` "
            f"(0 gate-count mismatches, 0 gate-roster gaps; 5/5 non-README live docs clean)."
        )

    if git_inv.available and git_inv.commits:
        advisories.append(
            f"[GIT_INTEGRATION] Branch `{git_inv.branch}` (`{git_inv.head_short}`) has "
            f"{len(git_inv.commits)} unmerged commit(s) ({git_inv.code_commit_count} code + "
            f"{git_inv.status_commit_count} status records) ahead of upstream-equivalent baseline "
            f"`{git_inv.anchor_short or git_inv.upstream_short}`."
        )

    core_checks = (
        snapshot_valid,
        progress_sync.ok,
        critic_result.ok,
        freshness.ok,
        docs_gov.gate_roster_ok,
    )
    core_passed = sum(1 for c in core_checks if c)
    core_total = len(core_checks)
    core_gates_ok = all(core_checks)
    all_checks_ok = core_gates_ok and docs_gov.full_ok

    if not core_gates_ok:
        core_verdict_code = "ATTENTION / FAIL"
        overall_verdict_code = "ATTENTION / FAIL"
        overall_verdict_en = (
            f"ATTENTION / FAIL — {core_total - core_passed} of {core_total} core governance gate(s) failed"
        )
        overall_verdict_zh = (
            f"警示 / 未通过 — {core_total} 项核心治理门禁中有 {core_total - core_passed} 项失败"
        )
    elif not all_checks_ok:
        core_verdict_code = "PASS"
        overall_verdict_code = "ATTENTION (CORE GATES PASS; DOC DRIFT OPEN)"
        overall_verdict_en = (
            f"ATTENTION — Core governance gates PASS ({core_passed}/{core_total}); "
            f"{docs_gov.total_findings} pre-existing live-doc drift finding(s) open in README.md"
        )
        overall_verdict_zh = (
            f"关注 — 核心门禁全绿（{core_passed}/{core_total}），"
            f"但 README.md 仍有 {docs_gov.total_findings} 处既有文档数字漂移"
        )
    else:
        core_verdict_code = "PASS"
        overall_verdict_code = "PASS"
        overall_verdict_en = (
            f"PASS — All {core_total}/{core_total} core governance gates and all live docs green"
        )
        overall_verdict_zh = (
            f"通过 — 全仓 {core_total}/{core_total} 核心治理门禁与活文档零漂移"
        )

    dashboard_digest = compute_dashboard_digest(
        snapshot=snapshot,
        progress_sync=progress_sync,
        critic_result=critic_result,
        docs_gov=docs_gov,
        freshness=freshness,
        git_inv=git_inv,
        sibling_reports=sibling_reports,
    )

    return DashboardData(
        snapshot_valid=snapshot_valid,
        snapshot_errors=snapshot_errors,
        snapshot=snapshot,
        progress_sync=progress_sync,
        critic_ratchet=critic_result,
        critic_policy=critic_policy,
        critic_downgrade_errors=critic_downgrade_errors,
        docs_gov=docs_gov,
        freshness=freshness,
        git_inventory=git_inv,
        sibling_reports=sibling_reports,
        core_gates_ok=core_gates_ok,
        all_checks_ok=all_checks_ok,
        core_passed=core_passed,
        core_total=core_total,
        overall_verdict_code=overall_verdict_code,
        overall_verdict_en=overall_verdict_en,
        overall_verdict_zh=overall_verdict_zh,
        core_verdict_code=core_verdict_code,
        failures=failures,
        advisories=advisories,
        dashboard_digest=dashboard_digest,
    )


def _fmt_pct_bps(bps: Any) -> str:
    if isinstance(bps, int) and not isinstance(bps, bool):
        return ps.fmt_pct_x10(bps)
    return "N/A"


def _pillar_by_code(snapshot: dict[str, Any], code: str) -> dict[str, Any] | None:
    for p in snapshot.get("pillars", []):
        if isinstance(p, dict) and p.get("code") == code:
            return p
    return None


def render_dashboard_markdown(data: DashboardData) -> str:
    """Render deterministic, EN-first / ZH-aux Unified Project Progress & Options Dashboard."""
    snap = data.snapshot
    rollup = snap.get("rollup", {})
    geo = snap.get("geo", {})
    pillars = snap.get("pillars", [])
    milestone = snap.get("milestone_tag", "UNKNOWN")
    state_hash = snap.get("state_hash_hex", "MISSING")
    formula = snap.get("formula") or "0.40*DepthMean + 0.35*Worst3Depth + 0.25*BreadthMean"

    honest_pct = _fmt_pct_bps(rollup.get("honest_overall_bps"))
    unclosed_pct = _fmt_pct_bps(rollup.get("unclosed_gap_bps"))
    breadth_pct = _fmt_pct_bps(rollup.get("breadth_mean_bps"))
    depth_pct = _fmt_pct_bps(rollup.get("depth_mean_bps"))
    worst3_pct = _fmt_pct_bps(rollup.get("worst3_depth_bps"))
    inflation_pct = _fmt_pct_bps(rollup.get("proxy_inflation_bps"))
    crit_n = rollup.get("critical_gap_count", "?")
    high_n = rollup.get("high_gap_count", "?")
    mod_n = rollup.get("moderate_gap_count", "?")
    low_n = rollup.get("low_gap_count", "?")

    critic_passed = sum(1 for ev in data.critic_ratchet.evaluations if ev.passed)
    critic_total = len(cr.POLICY_RULE_SPECS)
    critic_status = "PASS" if data.critic_ratchet.ok else "ATTENTION / FAIL"
    sync_status = "PASS" if data.progress_sync.ok else "ATTENTION / FAIL"
    fresh_status = "PASS" if data.freshness.ok else "ATTENTION / FAIL"
    docs_gate_status = "PASS" if data.docs_gov.gate_roster_ok else "ATTENTION / FAIL"
    docs_full_status = (
        "PASS"
        if data.docs_gov.full_ok
        else ("ATTENTION" if data.docs_gov.gate_roster_ok else "ATTENTION / FAIL")
    )

    lines: list[str] = [
        "# Xingzhe Jianghu — Unified Project Progress, Governance & Options Dashboard (`全仓统一进度、治理与选项总览`)",
        "",
        "> **Auto-Generated Single-Source-of-Truth Dashboard (机器直采统一总览 — 零硬编码百分比)**  ",
        "> Generated deterministically by `tools/unified_progress_dashboard.py` directly from live JSON SSOT, monotonic critic ratchet reports, anti-drift gates, Godot/Lore governance measurements, git commit history, and read-only sibling research reports.",
        "",
        "## 1. Executive Governance & Progress Verdict (综合治理与进度结论)",
        "",
        f"- **Repo-Wide Overall Verdict (全仓综合状态)**: **`{data.overall_verdict_code}`** — {data.overall_verdict_en} (`{data.overall_verdict_zh}`)",
        f"- **Core Governance Gates Verdict (核心门禁结论)**: **`{data.core_verdict_code}`** (`{data.core_passed}/{data.core_total}` core gates green)",
        f"- **Bevy 3D Honest Full-Game Completion (缺口折算综合完成度)**: **`{honest_pct}`** (`{rollup.get('honest_overall_bps', '?')} bps`) | **Unclosed Gap (待闭环缺口)**: **`{unclosed_pct}`** (`{rollup.get('unclosed_gap_bps', '?')} bps`)",
        f"- **Breadth vs. Depth Anti-Greenwashing Guard (表层广度 vs 深度实装防虚高)**: Breadth `{breadth_pct}` vs. Depth `{depth_pct}` | Worst-3 Tail `{worst3_pct}` | Proxy Inflation Guard `+{inflation_pct}` | Open Gaps: **`{crit_n}` Critical · `{high_n}` High · `{mod_n}` Moderate · `{low_n}` Low**",
        f"- **Deterministic Provenance (确定性溯源锚点)**: Milestone `{milestone}` · Snapshot `StateHash` `{state_hash}` · Formula `{formula}` · Dashboard Digest `{data.dashboard_digest}`",
        f"- **World Atlas Coverage (九州版图与可玩域)**: `{geo.get('geo_circuits_full', '?')}/{geo.get('geo_circuits_total', '?')}` circuits (`{_fmt_pct_bps(geo.get('geo_coverage_bps'))}` geo), `{geo.get('geo_regions_playable', '?')}/{geo.get('geo_regions_total', '?')}` playable regions, AR7 `{geo.get('ar7_verified', '?')}/{geo.get('ar7_total', '?')}`, `{geo.get('quest_pins', '?')}` quest pins",
        "",
        "| Governance Surface (治理平面) | Live Gate / Source (实测来源) | Status (状态) | Measured Evidence (实测证据) |",
        "|---|---|:---:|---|",
        f"| **SSOT Progress Anti-Drift** (进度防漂移) | `tools/check_progress_sync.py` | **`{sync_status}`** | `{len(data.progress_sync.checks_passed)}` checks passed, `{len(data.progress_sync.violations)}` drift violation(s); hash `{state_hash}` |",
        f"| **Monotonic Critic Ratchet** (单调棘轮质检) | `tools/check_critic_ratchet.py` + `tools/critic_policy.json` | **`{critic_status}`** | **`{critic_passed}/{critic_total}`** locked axes passed (`{len(data.critic_ratchet.parse_errors)}` parse error(s), `{len(data.critic_downgrade_errors)}` downgrade error(s)) |",
        f"| **Godot Lab STATUS Freshness** (Lab交接新鲜度) | `tools/check_status_freshness.py` | **`{fresh_status}`** | `{data.freshness.lab_count}` lab(s), threshold `{data.freshness.threshold}`, `{len(data.freshness.stale_labs)}` stale |",
        f"| **Godot vs. Bevy Gate Reconciliation** (双轨门禁分界) | `tools/check_docs.py` (gates & roster) | **`{docs_gate_status}`** | Godot `{data.docs_gov.facts['gate_total']}` gates (`{data.docs_gov.facts['gate_python']}` Py + `--import` + GUT) + Bevy/Unified `{data.docs_gov.facts['bevy_python_gates']}` Py gates; `{data.docs_gov.gate_findings}` gate finding(s), `{data.docs_gov.roster_gaps}` roster gap(s) |",
        f"| **Live-Doc Number Scan (Full)** (活文档全量数字扫描) | `tools/check_docs.py` (`{data.docs_gov.scanned_docs}` docs) | **`{docs_full_status}`** | `{data.docs_gov.total_findings}` total finding(s) (`{data.docs_gov.non_readme_findings}` in non-README docs, `{len(data.docs_gov.readme_findings)}` pre-existing in `README.md`) |",
    ]

    if data.failures:
        lines.extend(
            [
                "",
                "### Active Failures & Regression Diagnostics (活动失败与回退诊断 — ATTENTION / FAIL)",
                "",
            ]
        )
        for item in data.failures:
            lines.append(f"- **FAIL**: {item}")

    if data.advisories:
        lines.extend(
            [
                "",
                "### Candid Advisories & Pending Hygiene (诚实提示与待办清理)",
                "",
            ]
        )
        for item in data.advisories:
            lines.append(f"- **ADVISORY**: {item}")

    # Section 2: Bevy 8-Pillar Progress Ledger
    lines.extend(
        [
            "",
            f"## 2. Bevy 3D Eight-Pillar Progress Ledger (`{milestone}` SSOT — 八大支柱诚实进度)",
            "",
            "| Pillar Code (支柱) | Title (EN / 中文) | Breadth | Depth | Effective | Depth Gap | Overstate | Severity | Report-70 Ref | Open Sub-Gaps (待闭环子缺口) |",
            "|---|---|---:|---:|---:|---:|---:|:---:|---|---|",
        ]
    )

    for p in pillars:
        code = p.get("code", "?")
        title_en = p.get("title_en", code)
        title_zh = p.get("title_zh", "")
        b_s = _fmt_pct_bps(p.get("breadth_bps"))
        d_s = _fmt_pct_bps(p.get("depth_bps"))
        e_s = _fmt_pct_bps(p.get("effective_bps"))
        g_s = _fmt_pct_bps(p.get("depth_gap_bps"))
        o_s = _fmt_pct_bps(p.get("overstatement_bps"))
        sev = str(p.get("severity", "?")).upper()
        ref = p.get("report70_ref", "")
        gap_en = p.get("open_gaps_en", "")
        lines.append(
            f"| `{code}` | {title_en} ({title_zh}) | `{b_s}` | **`{d_s}`** | **`{e_s}`** | `-{g_s}` | `+{o_s}` | **{sev}** | {ref} | {gap_en} |"
        )

    # Highest-leverage open sub-gaps ordered by lowest depth_bps
    ranked_pillars = sorted(
        [p for p in pillars if isinstance(p, dict) and isinstance(p.get("depth_bps"), int)],
        key=lambda p: (p["depth_bps"], str(p.get("code", ""))),
    )
    if ranked_pillars:
        lines.extend(
            [
                "",
                "### Prioritized Open Sub-Gaps (按深度短板排序的高杠杆待闭环缺口)",
                "",
            ]
        )
        for idx, p in enumerate(ranked_pillars, start=1):
            lines.append(
                f"{idx}. **`{p['code']}`** (Depth `{_fmt_pct_bps(p['depth_bps'])}`, "
                f"Gap `-{_fmt_pct_bps(p.get('depth_gap_bps'))}`, `{str(p.get('severity', '?')).upper()}`): "
                f"{p.get('open_gaps_en', '')}  \n"
                f"   *ZH*: {p.get('open_gaps_zh', '')}"
            )

    # Section 3: Monotonic Critic Ratchet Scorecard
    pol_id = data.critic_policy.get("policy_id", "unknown")
    pol_anchor = data.critic_policy.get("milestone_anchor", "unknown")
    lines.extend(
        [
            "",
            f"## 3. Monotonic Critic Ratchet Scorecard (`{critic_passed}/{critic_total}` Axes — 单调棘轮质检记分牌)",
            "",
            f"- **Policy**: `{pol_id}` (anchor `{pol_anchor}`) · **Verdict**: **`{critic_status}`** (`{critic_passed}/{critic_total}` passed)",
            "",
            "| Domain (维度) | Axis Metric (指标) | Measured (实测) | Locked Gate (门禁) | Margin (余量) | Status |",
            "|---|---|---:|---:|---:|:---:|",
        ]
    )
    for ev in data.critic_ratchet.evaluations:
        r = ev.rule
        unit_s = f" {r.unit}" if r.unit and not r.unit.startswith(("/", "%")) else r.unit
        sign = "+" if ev.margin >= 0 else ""
        st_s = "**PASS**" if ev.passed else "**FAIL**"
        lines.append(
            f"| `{r.section}` | {r.label_en} ({r.label_zh}) | `{ev.measured}{unit_s}` | "
            f"`{r.comparator} {ev.threshold}{unit_s}` | `{sign}{ev.margin}` | {st_s} |"
        )

    # Section 4: Godot & Lore Governance Facts
    dg = data.docs_gov
    lines.extend(
        [
            "",
            "## 4. Godot & Lore Governance Facts (`check_docs.py` & `check_status_freshness.py`)",
            "",
            f"- **Godot GUT Unit Test Baseline (GUT 单测基线)**: `{dg.facts['test_total']}` test definitions across `{dg.facts['test_files']}` test files (`{dg.facts['refcounted_files']}` with `test_is_refcounted_not_node()`).",
            f"- **Separated Gate Architecture (双轨门禁结构)**:",
            f"  - **Godot Legacy Baseline**: `{dg.facts['gate_total']}` gates = `{dg.facts['gate_python']}` Python gates (`{'`, `'.join(dg.godot_gates)}`) + `--import` + GUT.",
            f"  - **Bevy/Unified Governance Plane**: `{dg.facts['bevy_python_gates']}` Python gates (`{'`, `'.join(dg.bevy_gates)}`).",
            f"  - **Total `tools/check_*.py` on Disk**: `{len(dg.all_python_gates)}` scripts (strictly disjoint + exhaustive partition).",
            f"- **Repository Knowledge Corpus (架构决策与报告)**: `{dg.facts['adr']}` ADRs (`docs/adr/*.md`) · `{dg.facts['reports']}` top-level aggregated reports (`reports/*.md`).",
            f"- **Live-Doc Gate/Roster Check**: `{dg.gate_findings}` gate-count mismatch(es), `{dg.roster_gaps}` roster gap(s), `{dg.non_readme_findings}` finding(s) across the 5 non-README live docs (`ROADMAP.md`, `RUN_TESTS.md`, `CLAUDE.md`, `PROJECT_CHARTER.md`, `docs/EXEC_PLAN.md`).",
        ]
    )

    if dg.readme_findings:
        lines.extend(
            [
                f"- **Pre-Existing `README.md` Non-Gate Drift (既有只读脏文件漂移 — 未擅自修改)**: `{len(dg.readme_findings)}` finding(s) honestly preserved (D-20 unweakened):",
            ]
        )
        for rf in dg.readme_findings:
            lines.append(
                f"  - `README.md:{rf['line']}` `[{rf['fact']}]`: claimed `{rf['claimed']}` vs measured `{rf['actual']}`"
            )

    if data.freshness.available and data.freshness.rows:
        lines.extend(
            [
                "",
                "### Godot Lab `STATUS.md` Freshness (各 Lab 交接文档新鲜度)",
                "",
                "| Lab | Commits Behind (落后代码提交) | Last STATUS SHA | Threshold | Status |",
                "|---|---:|---|---:|:---:|",
            ]
        )
        for r in data.freshness.rows:
            st_s = "**FAIL**" if r["failed"] else "**PASS**"
            sha_s = f"`{r['status_sha']}`" if r["status_sha"] else "`NEVER`"
            lines.append(
                f"| `{r['lab']}` | `{r['behind_count']}` | {sha_s} | `<= {data.freshness.threshold}` | {st_s} |"
            )

    # Section 5: Unmerged External Branch Commits Inventory
    gi = data.git_inventory
    lines.extend(
        [
            "",
            "## 5. Unmerged Local Branch Inventory (`origin/main..HEAD` — 未合入本地分支提交清单)",
            "",
        ]
    )
    if not gi.available:
        if gi.integration_status == "OMITTED_COMMIT_INVARIANT":
            lines.extend(
                [
                    f"- **Commit-Invariant Mode (提交不变模式 — 默认)**: Live `git` branch name, `HEAD` SHA, and `{gi.upstream_ref}..HEAD` commit divergence are excluded from committed `UNIFIED_PROJECT_PROGRESS.md` so committing or squash-merging the dashboard never self-invalidates `--check`.",
                    f"- **Live Branch Audit (实时分支分叉审计)**: Run `python tools/unified_progress_dashboard.py --include-live-git --stdout` (comparing against `{gi.upstream_ref}`) to inspect live unmerged commits on any working branch.",
                ]
            )
        else:
            lines.append(f"- **Git Inventory Unavailable**: {gi.error}")
    else:
        lines.extend(
            [
                f"- **Current Branch / HEAD (当前分支)**: `{gi.branch}` @ `{gi.head_short}` — {gi.head_subject}",
                f"- **Upstream Reference (上游主线)**: `{gi.upstream_ref}` @ `{gi.upstream_short}` — {gi.upstream_subject}",
                f"- **Raw Divergence vs. Post-Anchor Delta (原始分叉与真实增量)**: raw `origin/main..HEAD` = `{gi.raw_ahead_count}` commit(s) (behind `{gi.raw_behind_count}`, merge-base `{gi.merge_base_short}` due to squash-merged PRs on `{gi.upstream_ref}`); upstream-equivalent patch anchor = "
                + (
                    f"`{gi.anchor_short}` ({gi.anchor_subject})"
                    if gi.anchor_short
                    else "`none` (direct linear range)"
                ),
                f"- **Post-Anchor Unmerged Commits (锚点之后未合入提交)**: **`{len(gi.commits)}`** total = **`{gi.code_commit_count}` functional code commit(s)** + **`{gi.status_commit_count}` paired `rust/STATUS.md` verification-ledger commit(s)** · **Integration Status**: `{gi.integration_status}`",
            ]
        )
        if gi.subsystem_counts:
            sub_summary = ", ".join(f"`{k}` ({v})" for k, v in gi.subsystem_counts.items())
            lines.append(f"- **Touched Subsystems (触碰子系统分布)**: {sub_summary}")

        if gi.commits:
            lines.extend(
                [
                    "",
                    "| # | SHA | Date | Type | Files | Subsystems | Commit Subject (提交主题) |",
                    "|---:|---|---|---|---:|---|---|",
                ]
            )
            for idx, c in enumerate(gi.commits, start=1):
                subs_s = ", ".join(f"`{s}`" for s in c.subsystems)
                lines.append(
                    f"| {idx} | `{c.sha_short}` | `{c.date}` | `{c.kind}` | `{len(c.files)}` | {subs_s} | {c.subject} |"
                )

    # Section 6: Sibling Research Adoption Matrix (Reports 74 / 75 / 76)
    lines.extend(
        [
            "",
            "## 6. Sibling Research Adoption & High-ROI Options Matrix (兄弟仓 74/75/76 号报告对照与高杠杆路线选项)",
            "",
            "> Read-only cross-reference against `E:\\Dev\\Bevy\\survival-lab-audit\\reports\\` (Reports `74`, `75`, `76`). All Jianghu pillar depths below are pulled live from the SSOT snapshot.",
            "",
            "### 6.1 Verified Sibling Report Sources (兄弟仓源报告实测摘要)",
            "",
            "| Report | Date | Source File | Availability | Live Extracted Highlights (源报告提取实测指标) |",
            "|---|---|---|:---:|---|",
        ]
    )
    for sr in data.sibling_reports:
        avail = "**READ-ONLY OK**" if sr.present else "**UNAVAILABLE**"
        hl = "; ".join(sr.parsed_highlights) if sr.parsed_highlights else "(report not present at path)"
        lines.append(f"| **{sr.report_id}** | `{sr.date}` | `{sr.filename}` | {avail} | {hl} |")

    def _p_depth_tag(code: str) -> str:
        p = _pillar_by_code(snap, code)
        if not p:
            return f"`{code}` (N/A)"
        return f"`{code}` (`{_fmt_pct_bps(p.get('depth_bps'))}` depth)"

    branch_ref_s = f" on `{gi.branch}`" if gi.available else ""
    unmerged_tail_s = (
        f" + `{gi.code_commit_count}` unmerged West Lake/Qinghe gameplay commits on `{gi.branch}`"
        if (gi.available and gi.code_commit_count > 0)
        else " + West Lake crossing & Qinghe tea-shop street gameplay"
    )

    lines.extend(
        [
            "",
            "### 6.2 Jianghu Current Baseline vs. Next High-ROI Options (行者江湖现状对照与高杠杆选项)",
            "",
            "| Option / Capability (能力选项) | Sibling Anchor | Target Jianghu Pillar (对应支柱) | What Jianghu Already Has (现有基线) | High-ROI Next Option (下一步高杠杆收益) | Priority |",
            "|---|---|---|---|---|:---:|",
            f"| **Zero-Recompile Spec Plane (`lisp_film` / JSON + `8/8` Law-5 Blocklist)** | Report 76 (W1) | {_p_depth_tag('DUAL_VIEW_TOOLING')} | `lisp_rules.rs` sim rules + compiled Rust `showcase.rs` rails & cuts; dual view-mode `[F10]` & `[F11]` | Hot-reload `< 0.5 ms` JSON/Lisp camera/weather/encounter spec plane with `8/8` Law-5 blocklist & last-known-good fallback | **P0 (Active M104)** |",
            f"| **Persistent User Options & Bidirectional HUD Menu** | Report 76 (W2) | {_p_depth_tag('DUAL_VIEW_TOOLING')} | Individual runtime hotkeys (`[F10]`/`[F11]`/`[F7]`/`[F9]`/`[F3]`) without unified persistent options struct/menu | Deterministic integer `UserOptions` persisted strictly on `E:` + bidirectional `[O]`/`[Esc]` HUD options menu | **P0 (Active M104)** |",
            f"| **`slm_acoustic_core` (3D OBVHS Acoustics + Dual-GPU `8060S` Async System-2 SLM)** | Report 74 & 76 (Q-020/Q-021) | {_p_depth_tag('LIVING_SOCIETY_ECONOMY')} | Offline `48 kHz` capture synth (`audio_synth.rs`, `ZoneTheme`, M78 wildlife cues) + deterministic 13-thinker desiring cohort | Real-time `< 0.04 ms` 3D OBVHS wall-occlusion/reverb DSP + non-blocking `8060S` SLM social dialogue behind `8/8` FNV-1a provenance firewall (0 System-1 stalls) | **P1 (Next Wave)** |",
            f"| **`rust_resident_dna v2.1` (`SynthesisOptions` + `45 deg` A-Pose Corrective Math)** | Report 75 & 76 (Phase 37) | {_p_depth_tag('CHARGEN_BIOMECH_V2')} | `64 B` pure-integer `ResidentDNA` (`132/132` unique), `song_citizen_72j_base.glb`, live `CharGenMorphWeights` | Port constraint-aware `SynthesisOptions` (`0/10k` wardrobe mismatches) & `45 deg` A-pose shoulder corrective math into pure-integer `resident_dna.rs`; keep sculpted/HM08 visual bar (do not replace with procedural bmesh placeholders) | **P1 (Next Wave)** |",
            f"| **`OnceLock` DXC Cache & Dual-GPU `4090 + 8060S` DX12 Parity** | Report 76 (§4 & §7.1) | {_p_depth_tag('DUAL_VIEW_TOOLING')} | Single-GPU capture pipeline (`bevy_capture.py` + `bevy_guard.py`){branch_ref_s} | Cache Windows DXC discovery via `std::sync::OnceLock`, enforce 2-pass `-9.0 dBFS` broadcast audio (`0` clip), and add `8060S` DX12 parity capture check | **P1 (Quick Win)** |",
            f"| **`Q-004` Deep Gameplay Arcs & West Lake / Qinghe Integration** | Report 76 (W3) | {_p_depth_tag('LIVING_SOCIETY_ECONOMY')} | `100k/20M` SoA, 48-commodity DAG, 4-stage culinary, banquets, bounty board{unmerged_tail_s} | Reconcile & merge West Lake crossing / Qinghe tea-shop commits, then layer multi-chapter 31-region biopic campaign quests & inter-circuit famine/flood/smuggling crises | **P1 (Integration)** |",
            "",
        ]
    )
    return "\n".join(lines)


def build_arg_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=(
            "M104-Progress Unified Project Progress & Options Dashboard Generator "
            "(全仓统一进度与选项仪表盘生成器): renders UNIFIED_PROJECT_PROGRESS.md "
            "directly from live machine-readable governance & progress sources."
        )
    )
    parser.add_argument("--repo", type=Path, default=REPO_ROOT, help="Repository root path")
    parser.add_argument("--snapshot", type=Path, default=DEFAULT_SNAPSHOT_PATH, help="UNIFIED_PROGRESS_SNAPSHOT.json path")
    parser.add_argument("--ledger-md", type=Path, default=DEFAULT_LEDGER_MD_PATH, help="M97_GAP_COMPLETION_LEDGER.md path")
    parser.add_argument("--policy", type=Path, default=DEFAULT_POLICY_PATH, help="tools/critic_policy.json path")
    parser.add_argument("--reports-dir", type=Path, default=DEFAULT_REPORTS_DIR, help="Directory holding live M97/M99/M100 reports")
    parser.add_argument("--client-root", type=Path, default=DEFAULT_CLIENT_SRC_DIR, help="Rust jianghu_client/src directory")
    parser.add_argument(
        "--sibling-reports-dir",
        type=Path,
        default=DEFAULT_SIBLING_REPORTS_DIR,
        help="Read-only sibling survival-lab-audit reports directory",
    )
    parser.add_argument("--upstream-ref", type=str, default="origin/main", help="Git upstream ref for divergence inventory")
    parser.add_argument(
        "--include-live-git",
        action="store_true",
        help="Include volatile live git branch/HEAD/unmerged-commit inventory (omitted by default for commit-invariant --check)",
    )
    parser.add_argument("--out", type=Path, default=DEFAULT_OUTPUT_PATH, help="Output Markdown dashboard path")
    parser.add_argument("--stdout", action="store_true", help="Print rendered Markdown to stdout without writing a file")
    parser.add_argument(
        "--check",
        action="store_true",
        help="Verify --out exists and matches freshly rendered Markdown byte-for-byte (exit 1 on drift)",
    )
    parser.add_argument(
        "--strict",
        action="store_true",
        help="Exit 1 if any core governance gate fails (ATTENTION / FAIL)",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_arg_parser().parse_args(argv)
    data = collect_dashboard_data(
        repo_root=args.repo,
        snapshot_path=args.snapshot,
        ledger_md_path=args.ledger_md,
        policy_path=args.policy,
        reports_dir=args.reports_dir,
        client_src_dir=args.client_root,
        sibling_reports_dir=args.sibling_reports_dir,
        upstream_ref=args.upstream_ref,
        include_live_git=args.include_live_git,
    )
    markdown = render_dashboard_markdown(data)

    if args.stdout:
        print(markdown, end="")
    elif args.check:
        if not args.out.is_file():
            print(f"[FAIL] Dashboard missing at {args.out}")
            return 1
        existing = args.out.read_text(encoding="utf-8")
        if existing == markdown:
            print(
                f"[PASS] Unified Dashboard byte-exact at {args.out} | "
                f"Verdict={data.overall_verdict_code} | Core={data.core_verdict_code} ({data.core_passed}/{data.core_total}) | "
                f"Digest={data.dashboard_digest}"
            )
        else:
            # Standalone clean-clone resilience: when external sibling Reports 74/75/76
            # are absent on disk, preserve ONLY the committed Section 6.1 sibling rows
            # and verify 100% byte-exact parity + digest across every repo-owned surface.
            standalone_matched = False
            standalone_data = data
            if all(not sr.present for sr in data.sibling_reports):
                committed_siblings = parse_committed_sibling_reports(existing)
                if committed_siblings is not None and any(sr.present for sr in committed_siblings):
                    standalone_digest = compute_dashboard_digest(
                        snapshot=data.snapshot,
                        progress_sync=data.progress_sync,
                        critic_result=data.critic_ratchet,
                        docs_gov=data.docs_gov,
                        freshness=data.freshness,
                        git_inv=data.git_inventory,
                        sibling_reports=committed_siblings,
                    )
                    standalone_data = dataclasses.replace(
                        data,
                        sibling_reports=committed_siblings,
                        dashboard_digest=standalone_digest,
                    )
                    if existing == render_dashboard_markdown(standalone_data):
                        standalone_matched = True
            if standalone_matched:
                print(
                    f"[PASS] Unified Dashboard byte-exact (standalone clone mode: external sibling reports 74/75/76 unavailable) at {args.out} | "
                    f"Verdict={standalone_data.overall_verdict_code} | Core={standalone_data.core_verdict_code} "
                    f"({standalone_data.core_passed}/{standalone_data.core_total}) | Digest={standalone_data.dashboard_digest}"
                )
            else:
                print(f"[FAIL] Dashboard drift detected at {args.out} (digest={data.dashboard_digest})")
                return 1
    else:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(markdown, encoding="utf-8", newline="\n")
        snap_pct = _fmt_pct_bps(data.snapshot.get("rollup", {}).get("honest_overall_bps"))
        if data.git_inventory.available:
            git_line = (
                f"  [BRANCH]  {data.git_inventory.branch}@{data.git_inventory.head_short} vs "
                f"{data.git_inventory.upstream_ref}@{data.git_inventory.upstream_short} "
                f"(post-anchor unmerged={len(data.git_inventory.commits)}: "
                f"{data.git_inventory.code_commit_count} code + {data.git_inventory.status_commit_count} status)"
            )
        else:
            git_line = (
                f"  [GIT]     Commit-invariant mode (pass --include-live-git for live "
                f"{args.upstream_ref}..HEAD inventory)"
            )
        print(
            "=== M104-Progress Unified Project Progress Dashboard (全仓统一进度仪表盘) ===\n"
            f"  [WRITTEN] {args.out}\n"
            f"  [VERDICT] Overall={data.overall_verdict_code} | CoreGates={data.core_verdict_code} "
            f"({data.core_passed}/{data.core_total})\n"
            f"  [SSOT]    Milestone={data.snapshot.get('milestone_tag', '?')} | Honest={snap_pct} | "
            f"StateHash={data.snapshot.get('state_hash_hex', '?')} | Digest={data.dashboard_digest}\n"
            f"{git_line}"
        )

    if args.strict and not data.core_gates_ok:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
