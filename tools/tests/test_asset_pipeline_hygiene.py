"""Wave-5 Track 5 asset pipeline hygiene, manifest drift, and portable tool tests."""
from __future__ import annotations

from contextlib import redirect_stdout
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from tools import bevy_guard as guard
from tools import cook_ktx2_pbr as ktx_cook
from tools import upgrade_wave5_hero_glbs as wave5
from tools.art import fit_pier
from tools.art import tool_paths

REPO_ROOT = Path(__file__).resolve().parents[2]
MODELS_ROOT = REPO_ROOT / "rust" / "assets" / "models"
SYNC_PBR_PS1 = REPO_ROOT / "tools" / "art" / "sync_pbr_ingredients.ps1"


def audit_model_manifest_drift(
    manifest_path: Path,
    *,
    repo_root: Path = REPO_ROOT,
    models_root: Path = MODELS_ROOT,
) -> list[str]:
    """Compare a single model manifest against on-disk GLB metrics and return drift findings."""
    doc = json.loads(manifest_path.read_text(encoding="utf-8"))
    raw_assets = doc if isinstance(doc, list) else doc.get("assets", [])
    pairs = (
        list(raw_assets.items())
        if isinstance(raw_assets, dict)
        else [(str(i), v) for i, v in enumerate(raw_assets)]
    )

    pack_dir: Path | None = None
    if isinstance(doc, dict):
        for pk in ("pack", "pack_name"):
            if pk in doc and (models_root / str(doc[pk])).is_dir():
                pack_dir = models_root / str(doc[pk])
                break
    if pack_dir is None:
        stem = manifest_path.name.replace("_manifest.json", "")
        for cand_dir in sorted(models_root.iterdir()):
            if cand_dir.is_dir() and (
                cand_dir.name == stem or cand_dir.name.startswith(stem.split("_")[0] + "_")
            ):
                pack_dir = cand_dir
                break

    findings: list[str] = []
    for key_label, item in pairs:
        if not isinstance(item, dict):
            continue
        raw_p: str | None = None
        for k in ("file", "glb", "path", "rel_path", "output", "filename", "glb_path"):
            v = item.get(k)
            if isinstance(v, str) and v.endswith(".glb"):
                raw_p = v
                break
        if not raw_p and isinstance(item.get("stem"), str):
            raw_p = item["stem"] + ".glb"
        if not raw_p and isinstance(key_label, str) and not key_label.isdigit():
            raw_p = key_label if key_label.endswith(".glb") else f"{key_label}.glb"
        if not raw_p:
            continue

        resolved: Path | None = None
        for base in (repo_root, manifest_path.parent, pack_dir, models_root, repo_root / "rust" / "assets"):
            if base is None:
                continue
            cand = base / raw_p
            if cand.is_file():
                resolved = cand
                break
        if resolved is None:
            hits = list(models_root.rglob(Path(raw_p).name))
            resolved = hits[0] if hits else None
        if resolved is None:
            findings.append(f"{manifest_path.name}[{key_label}]: missing GLB {raw_p}")
            continue

        sz = resolved.stat().st_size
        info = wave5.inspect_glb(resolved)
        diffs: list[str] = []

        for k, v in item.items():
            kl = k.lower()
            if kl in ("bytes", "file_bytes", "size_bytes", "glb_bytes", "file_size", "size") and isinstance(v, (int, float)) and not isinstance(v, bool):
                if int(v) != sz:
                    diffs.append(f"{k}={v} != disk {sz}")
            elif kl in ("size_kb", "kb", "glb_kb", "file_kb", "size_kib", "kib") and isinstance(v, (int, float)) and not isinstance(v, bool):
                if abs(float(v) - sz / 1024.0) > 0.25:
                    diffs.append(f"{k}={v} != disk {sz / 1024.0:.1f}")
            elif kl in ("tris", "triangles", "tri_count", "total_tris") and isinstance(v, int) and not isinstance(v, bool):
                if v != info["tris"]:
                    diffs.append(f"{k}={v} != disk {info['tris']}")
            elif kl in ("verts", "vertices", "vert_count", "total_verts") and isinstance(v, int) and not isinstance(v, bool):
                if v != info["verts"]:
                    diffs.append(f"{k}={v} != disk {info['verts']}")
            elif kl in ("materials", "material_count") and isinstance(v, int) and not isinstance(v, bool):
                if v != info["materials"]:
                    diffs.append(f"{k}={v} != disk {info['materials']}")
            elif kl in ("packed_images", "images", "image_count") and isinstance(v, int) and not isinstance(v, bool):
                if v != info["images"]:
                    diffs.append(f"{k}={v} != disk {info['images']}")
            elif kl in ("bounds_m", "size_m", "dimensions_m", "extent_xyz_m", "extents_m") and isinstance(v, list) and len(v) == 3 and all(isinstance(x, (int, float)) for x in v):
                if max(abs(float(v[c]) - info["bounds_m"][c]) for c in range(3)) > 0.02:
                    diffs.append(f"{k}={v} != disk {info['bounds_m']}")
            elif kl == "bounds_y" and isinstance(v, list) and len(v) == 2 and all(isinstance(x, (int, float)) for x in v):
                act_by = [round(info["min_m"][1], 3), round(info["max_m"][1], 3)]
                if max(abs(float(v[0]) - act_by[0]), abs(float(v[1]) - act_by[1])) > 0.02:
                    diffs.append(f"{k}={v} != disk {act_by}")
            elif kl in ("y_min", "y_min_m") and isinstance(v, (int, float)) and not isinstance(v, bool):
                if abs(float(v) - info["y_min_m"]) > 0.01:
                    diffs.append(f"{k}={v} != disk {info['y_min_m']}")
            elif kl in ("y_max", "y_max_m") and isinstance(v, (int, float)) and not isinstance(v, bool):
                if abs(float(v) - info["max_m"][1]) > 0.01:
                    diffs.append(f"{k}={v} != disk {info['max_m'][1]:.3f}")
            elif kl == "span_max_m" and isinstance(v, (int, float)) and not isinstance(v, bool):
                act_span = round(max(info["bounds_m"]), 3)
                if abs(float(v) - act_span) > 0.02:
                    diffs.append(f"{k}={v} != disk {act_span}")
            elif kl in ("has_tangents", "tangents") and isinstance(v, bool):
                if v != info["has_tangents"]:
                    diffs.append(f"{k}={v} != disk {info['has_tangents']}")
            elif kl == "sha256_16" and isinstance(v, str):
                act_sha = hashlib.sha256(resolved.read_bytes()).hexdigest()[:16]
                if v != act_sha:
                    diffs.append(f"{k}={v} != disk {act_sha}")

        if diffs:
            findings.append(f"{manifest_path.name}[{key_label}] ({resolved.name}): " + ", ".join(diffs))
    return findings


class TestToolPathsHygiene(unittest.TestCase):
    def setUp(self) -> None:
        scratch = tool_paths.resolve_temp_dir("jianghu")
        scratch.mkdir(parents=True, exist_ok=True)
        self.tmp = Path(tempfile.mkdtemp(prefix="pipeline_hygiene_", dir=str(scratch)))
        self.addCleanup(lambda: shutil.rmtree(self.tmp, ignore_errors=True))

    def test_zero_foreign_host_paths_in_upgraded_pipeline_scripts(self) -> None:
        forbidden = (r"E:\Tools", r"H:\Dev", r"H:\Tools", "survival-lab-audit")
        targets = (
            REPO_ROOT / "tools" / "art" / "tool_paths.py",
            REPO_ROOT / "tools" / "art" / "sync_pbr_ingredients.ps1",
            REPO_ROOT / "tools" / "cook_ktx2_pbr.py",
            REPO_ROOT / "tools" / "upgrade_wave5_hero_glbs.py",
            REPO_ROOT / "tools" / "bevy_guard.py",
        )
        for path in targets:
            # Skip docstrings describing what is avoided; check executable code lines only.
            lines = path.read_text(encoding="utf-8").splitlines()
            for lineno, line in enumerate(lines, 1):
                stripped = line.strip()
                if stripped.startswith("#") or stripped.startswith('"""') or stripped.startswith("`"):
                    continue
                if "without hardcoding" in stripped or "foreign workstation" in stripped:
                    continue
                for bad in forbidden:
                    self.assertNotIn(
                        bad.lower(),
                        stripped.lower(),
                        f"Forbidden foreign host path {bad!r} found at {path.name}:{lineno}: {stripped}",
                    )

    def test_tool_paths_env_overrides_and_e_drive_ffmpeg_priority(self) -> None:
        fake_bin = self.tmp / "bin"
        fake_bin.mkdir()
        fake_blender = fake_bin / "blender.exe"
        fake_toktx = fake_bin / "toktx.exe"
        fake_ff = fake_bin / "ffmpeg.exe"
        fake_fp = fake_bin / "ffprobe.exe"
        for p in (fake_blender, fake_toktx, fake_ff, fake_fp):
            p.write_bytes(b"stub")

        fake_pbr = self.tmp / "kit" / "rust" / "assets" / "pbr" / "portable"
        fake_pbr.mkdir(parents=True)
        (fake_pbr / "manifest.json").write_text("[]", encoding="utf-8")

        with mock.patch.dict(
            os.environ,
            {
                "BLENDER_EXE": str(fake_blender),
                "KTX_BIN_DIR": str(fake_bin),
                "JIANGHU_FFMPEG": str(fake_ff),
                "JIANGHU_FFPROBE": str(fake_fp),
                "JIANGHU_PBR_SOURCE": str(self.tmp / "kit"),
            },
        ):
            self.assertEqual(tool_paths.find_blender(), fake_blender)
            self.assertEqual(wave5.find_blender(), str(fake_blender))
            self.assertEqual(tool_paths.find_ktx_tool("toktx"), fake_toktx)
            self.assertEqual(tool_paths.find_ffmpeg_pair(), (fake_ff, fake_fp))
            self.assertEqual(tool_paths.find_pbr_source(), fake_pbr)

    @unittest.skipUnless(os.name == "nt", "Windows drive priority check")
    def test_host_tool_discovery_prefers_e_ffmpeg_over_c_path(self) -> None:
        ff, fp = tool_paths.find_ffmpeg_pair()
        if ff is not None:
            # If any E: validation kit is installed on this host, C: PATH must never win.
            if Path(r"E:\Jianghu\validation\jianghu-bevy-hardware-20261222\v360\bin\ffmpeg.exe").is_file():
                self.assertEqual(ff.drive.upper(), "E:")
                self.assertIsNotNone(fp)
                self.assertEqual(fp.drive.upper(), "E:")
        guard_ff, guard_fp = guard.find_ffmpeg_pair()
        self.assertEqual((guard_ff, guard_fp), (ff, fp))


class TestReadOnlyCookAudit(unittest.TestCase):
    def setUp(self) -> None:
        scratch = tool_paths.resolve_temp_dir("jianghu")
        scratch.mkdir(parents=True, exist_ok=True)
        self.tmp = Path(tempfile.mkdtemp(prefix="cook_audit_ro_", dir=str(scratch)))
        self.addCleanup(lambda: shutil.rmtree(self.tmp, ignore_errors=True))

    def test_cook_ktx2_pbr_audit_is_strictly_read_only_without_write_reports(self) -> None:
        m100_before = ktx_cook.DEFAULT_AUDIT_MD.read_bytes()
        m107_before = ktx_cook.M107_AUDIT_MD.read_bytes()
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = ktx_cook.main(["--audit", "--no-encode", "--cook-dir", str(self.tmp / "cook")])
        self.assertEqual(rc, 0, buf.getvalue())
        self.assertEqual(ktx_cook.DEFAULT_AUDIT_MD.read_bytes(), m100_before)
        self.assertEqual(ktx_cook.M107_AUDIT_MD.read_bytes(), m107_before)
        self.assertNotIn("M100 Audit MD ->", buf.getvalue())
        self.assertNotIn("M107 Audit MD ->", buf.getvalue())

    def test_cook_ktx2_pbr_write_reports_opt_in_emits_valid_markdown(self) -> None:
        out_m100 = self.tmp / "m100_out.md"
        out_m107 = self.tmp / "m107_out.md"
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = ktx_cook.main(
                [
                    "--audit",
                    "--no-encode",
                    "--write-reports",
                    "--cook-dir",
                    str(self.tmp / "cook"),
                    "--report-md",
                    str(out_m100),
                    "--m107-md",
                    str(out_m107),
                ]
            )
        self.assertEqual(rc, 0, buf.getvalue())
        self.assertTrue(out_m100.is_file())
        self.assertTrue(out_m107.is_file())
        self.assertIn("Overall Audit Verdict", out_m100.read_text(encoding="utf-8"))
        self.assertIn("16/16", out_m107.read_text(encoding="utf-8"))


class TestFitPierHygiene(unittest.TestCase):
    def test_fit_pier_passes_and_negative_controls_catch_drift(self) -> None:
        saved = fit_pier.OUTPUT.read_bytes()
        regen = fit_pier.fit(fit_pier.SOURCE.read_bytes())
        ok, detail = fit_pier.verify_output(saved, regen)
        self.assertTrue(ok, detail)

        # Negative control 1: flip a geometry vertex byte in a non-PNG bufferView
        meta, raw_buf = fit_pier.unpack(saved)
        img_bv = meta["images"][-1]["bufferView"]
        tampered = bytearray(raw_buf)
        non_png_bv = next(bv for i, bv in enumerate(meta["bufferViews"]) if i != img_bv and bv["byteLength"] > 8)
        tampered[non_png_bv.get("byteOffset", 0)] ^= 0xFF
        bad_glb = fit_pier.pack(meta, tampered)
        ok_bad, msg_bad = fit_pier.verify_output(bad_glb, regen)
        self.assertFalse(ok_bad, "verify_output failed to catch geometry corruption")
        self.assertIn("drifted", msg_bad)

        # Negative control 2: corrupt the plaque PNG raster (>0.25% pixels altered)
        from PIL import Image

        corrupt_img = Image.new("RGB", (650, 128), (255, 0, 255))
        png_io = io.BytesIO()
        corrupt_img.save(png_io, "PNG")
        png_bytes = png_io.getvalue()
        meta2, raw_buf2 = fit_pier.unpack(saved)
        bv = meta2["bufferViews"][img_bv]
        old_start = bv["byteOffset"]
        old_end = old_start + bv["byteLength"]
        new_buf = bytearray(raw_buf2[:old_start])
        new_buf.extend(png_bytes)
        delta = len(png_bytes) - bv["byteLength"]
        pad = (-len(new_buf)) % 4
        new_buf.extend(b"\0" * pad)
        shift = (old_start + len(png_bytes) + pad) - old_end
        if shift != 0:
            for idx, bview in enumerate(meta2["bufferViews"]):
                if idx > img_bv:
                    bview["byteOffset"] = bview.get("byteOffset", 0) + shift
        new_buf.extend(raw_buf2[old_end:])
        new_buf.extend(b"\0" * (-len(new_buf) % 4))
        bv["byteLength"] = len(png_bytes)
        meta2["buffers"][0]["byteLength"] = len(new_buf)
        bad_png_glb = fit_pier.pack(meta2, new_buf)
        ok_png, msg_png = fit_pier.verify_output(bad_png_glb, regen)
        self.assertFalse(ok_png, "verify_output failed to catch corrupted plaque PNG")
        self.assertIn("tolerance", msg_png)


class TestModelManifestZeroDrift(unittest.TestCase):
    def test_all_tracked_model_manifests_match_disk_glbs_zero_drift(self) -> None:
        manifests = sorted(
            set(list(MODELS_ROOT.rglob("manifest*.json")) + list(MODELS_ROOT.rglob("*_manifest*.json")))
        )
        self.assertGreaterEqual(len(manifests), 29)
        all_findings: list[str] = []
        for m in manifests:
            all_findings.extend(audit_model_manifest_drift(m))
        self.assertEqual(
            all_findings,
            [],
            "Tracked model manifests drifted from disk GLBs:\n" + "\n".join(all_findings),
        )

    def test_negative_control_catches_stale_manifest_entry(self) -> None:
        scratch = tool_paths.resolve_temp_dir("jianghu")
        scratch.mkdir(parents=True, exist_ok=True)
        tmp = Path(tempfile.mkdtemp(prefix="manifest_neg_", dir=str(scratch)))
        self.addCleanup(lambda: shutil.rmtree(tmp, ignore_errors=True))

        real_man = MODELS_ROOT / "m94_wave5a_cities_manifest.json"
        doc = json.loads(real_man.read_text(encoding="utf-8"))
        doc["assets"][0]["tris"] = 999
        doc["assets"][0]["bytes"] = 12345
        bad_man = tmp / "m94_wave5a_cities_manifest.json"
        bad_man.write_text(json.dumps(doc), encoding="utf-8")

        findings = audit_model_manifest_drift(bad_man)
        self.assertEqual(len(findings), 1)
        self.assertIn("tris=999", findings[0])
        self.assertIn("bytes=12345", findings[0])


@unittest.skipUnless(os.name == "nt", "Windows PowerShell sync script test")
class TestPortablePbrSyncScript(unittest.TestCase):
    def setUp(self) -> None:
        scratch = tool_paths.resolve_temp_dir("jianghu")
        scratch.mkdir(parents=True, exist_ok=True)
        self.tmp = Path(tempfile.mkdtemp(prefix="pbr_sync_", dir=str(scratch)))
        self.addCleanup(lambda: shutil.rmtree(self.tmp, ignore_errors=True))

    def _run_ps(self, *args: str) -> subprocess.CompletedProcess[str]:
        cmd = [
            "powershell",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            str(SYNC_PBR_PS1),
            *args,
        ]
        env = os.environ.copy()
        env["TEMP"] = str(self.tmp)
        env["TMP"] = str(self.tmp)
        return subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=60)

    def test_synthetic_manifest_verify_sync_and_tamper_detection(self) -> None:
        src = self.tmp / "src_portable"
        dst = self.tmp / "dst_pbr"
        (src / "shared_pbr").mkdir(parents=True)
        (src / "props").mkdir(parents=True)

        files = {
            "grass_ground-Diffuse.ktx2": b"\xabKTX 20\xbb\r\n\x1a\n" + b"A" * 96,
            "shared_pbr/aged-wood-Diffuse.ktx2": b"\xabKTX 20\xbb\r\n\x1a\n" + b"B" * 80,
            "props/market-crates.glb": b"glTF" + b"C" * 64,
        }
        manifest_groups = [[]]
        for rel, payload in files.items():
            p = src / rel
            p.write_bytes(payload)
            manifest_groups[0].append(
                {
                    "path": rel,
                    "size": len(payload),
                    "sha256": hashlib.sha256(payload).hexdigest(),
                }
            )
        (src / "manifest.json").write_text(json.dumps(manifest_groups, indent=2), encoding="utf-8")

        # 1. Dry-run verify passes on intact source without writing destination
        r_ver = self._run_ps("-SourceDir", str(src), "-DestDir", str(dst), "-Verify")
        self.assertEqual(r_ver.returncode, 0, r_ver.stdout + r_ver.stderr)
        self.assertIn("VERIFY PASS", r_ver.stdout)
        self.assertIn("3/3 SHA-256 OK", r_ver.stdout)
        self.assertFalse(dst.exists())

        # 2. -Verify -RequireSynced fails before sync
        r_req_pre = self._run_ps("-SourceDir", str(src), "-DestDir", str(dst), "-Verify", "-RequireSynced")
        self.assertNotEqual(r_req_pre.returncode, 0)

        # 3. Real sync copies all 3 files & verifies SHA-256
        r_sync = self._run_ps("-SourceDir", str(src), "-DestDir", str(dst))
        self.assertEqual(r_sync.returncode, 0, r_sync.stdout + r_sync.stderr)
        self.assertIn("SYNC PASS", r_sync.stdout)
        for rel, payload in files.items():
            self.assertEqual((dst / rel).read_bytes(), payload)

        # 4. -Verify -RequireSynced now passes with pending=0
        r_req_post = self._run_ps("-SourceDir", str(src), "-DestDir", str(dst), "-Verify", "-RequireSynced")
        self.assertEqual(r_req_post.returncode, 0, r_req_post.stdout + r_req_post.stderr)
        self.assertIn("synced=3/3, pending=0", r_req_post.stdout)

        # 5. Negative control: corrupting a source byte MUST fail SHA-256 verification
        (src / "props/market-crates.glb").write_bytes(b"glTF" + b"X" * 64)
        r_bad = self._run_ps("-SourceDir", str(src), "-DestDir", str(dst), "-Verify")
        self.assertNotEqual(r_bad.returncode, 0)
        self.assertIn("sha256 mismatch", r_bad.stderr)

    def test_real_local_portable_kit_verify_if_present(self) -> None:
        if tool_paths.find_pbr_source() is None:
            self.skipTest("no local portable PBR kit installed on this workstation")
        r = self._run_ps("-Verify")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("VERIFY PASS", r.stdout)
        self.assertIn("235/235 SHA-256 OK", r.stdout)


if __name__ == "__main__":
    unittest.main()
