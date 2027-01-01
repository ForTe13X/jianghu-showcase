"""Child environment for tools/bevy_dev.ps1. Portable across Windows workstations with an off-C: data guard."""
from __future__ import annotations

import os
from pathlib import Path
import shutil
import sys

TOOLS = Path(__file__).absolute().parent
REPO = TOOLS.parent
SYSTEM_DRIVE = Path(os.environ.get("SystemDrive", "C:") + "\\").drive.upper()


def _allowed_data_drive(drive: str) -> bool:
    norm = drive.upper()
    if len(norm) != 2 or norm[1] != ":" or not norm[0].isalpha():
        return False
    if norm == SYSTEM_DRIVE:
        return False
    override = os.environ.get("JIANGHU_ALLOWED_DRIVES", "").strip()
    if override:
        allowed = {
            (tok.strip().upper().rstrip(":\\/") + ":")
            for tok in override.split(",")
            if tok.strip()
        }
        allowed.discard(SYSTEM_DRIVE)
        return norm in allowed
    return True


def _check_path(path: Path, *, allow_system_drive: bool) -> Path:
    """Reject relative, UNC, traversal, colon-stream, or reparse-point paths before descending."""
    if not path.is_absolute() or ".." in path.parts:
        raise ValueError(f"expected absolute local path without traversal, got {path}")
    if os.name == "nt":
        drive = path.drive.upper()
        if len(drive) != 2 or drive[1] != ":" or not drive[0].isalpha():
            raise ValueError(f"expected local drive path (not UNC/relative), got {path}")
        if not allow_system_drive and not _allowed_data_drive(drive):
            raise ValueError(
                f"expected absolute local off-{SYSTEM_DRIVE} path, got {path}"
            )
    node = Path(path.anchor)
    for part in path.parts[1:]:
        if ":" in part:
            raise ValueError(f"unexpected path component {part}")
        node /= part
        try:
            st = node.lstat()
        except FileNotFoundError:
            break
        attrs = getattr(st, "st_file_attributes", 0)
        if attrs & 0x400:  # FILE_ATTRIBUTE_REPARSE_POINT
            raise ValueError(f"refusing redirected path {node}")
    return path


def checked(path: Path) -> Path:
    """Strict off-C: guard for writable workspace, cache, temp, build, and capture paths."""
    return _check_path(path, allow_system_drive=False)


def checked_executable(path: Path) -> Path:
    """Path hygiene guard for read-only host tool binaries (blocks UNC, traversal, reparse points)."""
    return _check_path(path, allow_system_drive=True)


def require_file(path: Path) -> Path:
    if not checked(path).is_file():
        raise FileNotFoundError(f"missing local prerequisite {path}")
    return path


def require_executable(path: Path) -> Path:
    if not checked_executable(path).is_file():
        raise FileNotFoundError(f"missing local tool executable {path}")
    return path


def resolve_temp_dir() -> Path:
    """Resolve an off-C: temporary/scratch directory for Bevy builds, captures, and tests."""
    explicit = os.environ.get("JIANGHU_TEMP", "").strip()
    if explicit:
        return checked(Path(explicit))
    for env_key in ("TEMP", "TMP", "TMPDIR"):
        raw = os.environ.get(env_key, "").strip()
        if not raw:
            continue
        cand = Path(raw)
        try:
            checked(cand)
        except ValueError:
            continue
        return cand if cand.name.lower() == "jianghu" else (cand / "jianghu")
    if os.name == "nt" and _allowed_data_drive(REPO.drive):
        return checked(Path(REPO.anchor) / "tmp" / "jianghu")
    return checked(Path(r"E:\tmp\jianghu"))


TEMP = resolve_temp_dir()


def _first_valid_exe(candidates: list[Path | str | None]) -> Path | None:
    for item in candidates:
        if not item:
            continue
        p = Path(item)
        try:
            if checked_executable(p).is_file():
                return p
        except (OSError, ValueError):
            continue
    return None


def _import_tool_paths():
    try:
        from tools.art import tool_paths as tp
        return tp
    except ModuleNotFoundError:
        art_dir = str(TOOLS / "art")
        if art_dir not in sys.path:
            sys.path.insert(0, art_dir)
        import tool_paths as tp  # type: ignore[import-not-found]
        return tp


def find_blender() -> Path | None:
    """Locate Blender portably via BLENDER_EXE / JIANGHU_BLENDER / PATH / standard installs."""
    tp = _import_tool_paths()
    found = tp.find_blender()
    return _first_valid_exe([found]) if found is not None else None


def find_rust_toolchain() -> tuple[Path | None, Path | None, Path | None]:
    """Locate cargo, rustc, and rustdoc portably without hardcoding a foreign host's paths."""
    ext = ".exe" if os.name == "nt" else ""
    bin_dirs: list[Path] = []
    for env_key in ("JIANGHU_RUST_BIN",):
        raw = os.environ.get(env_key, "").strip()
        if raw:
            bin_dirs.append(Path(raw))
    tc_root = os.environ.get("JIANGHU_TOOLCHAIN_ROOT", "").strip()
    if tc_root:
        bin_dirs.append(Path(tc_root) / "bin")
    cargo_home = os.environ.get("CARGO_HOME", "").strip()
    if cargo_home:
        bin_dirs.append(Path(cargo_home) / "bin")
    if os.name == "nt" and _allowed_data_drive(REPO.drive):
        bin_dirs.append(Path(REPO.anchor) / "Dev" / "cargo" / "bin")

    cargo_cands: list[Path | str | None] = [d / f"cargo{ext}" for d in bin_dirs]
    cargo_cands.append(shutil.which("cargo"))
    cargo = _first_valid_exe(cargo_cands)

    rustc_cands: list[Path | str | None] = []
    if cargo is not None:
        rustc_cands.append(cargo.with_name(f"rustc{ext}"))
    rustc_cands.extend(d / f"rustc{ext}" for d in bin_dirs)
    rustc_cands.append(os.environ.get("RUSTC"))
    rustc_cands.append(shutil.which("rustc"))
    rustc = _first_valid_exe(rustc_cands)

    rustdoc_cands: list[Path | str | None] = []
    if cargo is not None:
        rustdoc_cands.append(cargo.with_name(f"rustdoc{ext}"))
    rustdoc_cands.extend(d / f"rustdoc{ext}" for d in bin_dirs)
    rustdoc_cands.append(os.environ.get("RUSTDOC"))
    rustdoc_cands.append(shutil.which("rustdoc"))
    rustdoc = _first_valid_exe(rustdoc_cands)

    return cargo, rustc, rustdoc


def find_c_toolchain() -> tuple[list[Path], Path | None, Path | None]:
    """Discover optional host C/C++ linker directories (MSVC or GNU/MinGW) portably."""
    # Check explicit MSVC override first
    for env_key in ("JIANGHU_VC_ROOT", "VCToolsInstallDir"):
        raw = os.environ.get(env_key, "").strip()
        if not raw:
            continue
        vc_root = Path(raw)
        vc_bin = vc_root / "bin" / "Hostx64" / "x64"
        if (vc_bin / "link.exe").is_file():
            sdk_raw = os.environ.get("JIANGHU_SDK_ROOT", "").strip()
            sdk_root = Path(sdk_raw) if sdk_raw else None
            return [vc_bin], vc_root, sdk_root

    # Check GNU/MinGW toolchain (e.g. Strawberry Perl C toolchain or PATH gcc)
    mingw_cands: list[Path | str | None] = [
        Path(os.environ["JIANGHU_MINGW_BIN"]) / "gcc.exe" if os.environ.get("JIANGHU_MINGW_BIN") else None,
        Path(r"E:\Strawberry\c\bin\gcc.exe"),
        shutil.which("gcc"),
    ]
    gcc = _first_valid_exe(mingw_cands)
    if gcc is not None:
        return [gcc.parent], None, None
    return [], None, None


def find_ffmpeg_pair() -> tuple[Path | None, Path | None]:
    """Locate ffmpeg and ffprobe, prioritizing explicit env vars and E:/H: kits over C: PATH.

    `capture/encoder.rs` requires Windows capture binaries on `E:` or `H:`, so local `E:`/`H:`
    validation kits and off-`C:` PATH entries MUST beat a `C:` system PATH binary (e.g.
    Jellyfin-FFmpeg).
    """
    tp = _import_tool_paths()
    ext = ".exe" if os.name == "nt" else ""

    explicit_ff = os.environ.get("JIANGHU_FFMPEG", "").strip()
    if explicit_ff:
        ffmpeg = checked_executable(Path(explicit_ff))
    else:
        ffmpeg = _first_valid_exe(tp._ffmpeg_candidates("ffmpeg", include_system_drive=True))

    explicit_fp = os.environ.get("JIANGHU_FFPROBE", "").strip()
    if explicit_fp:
        ffprobe = checked_executable(Path(explicit_fp))
    else:
        fp_cands: list[Path | str | None] = []
        if ffmpeg is not None:
            fp_cands.append(ffmpeg.with_name(f"ffprobe{ext}"))
        fp_cands.extend(tp._ffmpeg_candidates("ffprobe", include_system_drive=True))
        ffprobe = _first_valid_exe(fp_cands)

    return ffmpeg, ffprobe


def _resolve_off_c_dir(env_key: str, default_path: Path) -> Path:
    raw = os.environ.get(env_key, "").strip()
    if raw:
        return checked(Path(raw))
    return checked(default_path)


def _dedup_paths(paths: list[Path]) -> list[Path]:
    seen: set[str] = set()
    out: list[Path] = []
    for p in paths:
        norm = os.path.normcase(str(p))
        if norm not in seen:
            seen.add(norm)
            out.append(p)
    return out


def configure(adapter: str) -> None:
    """Configure a bounded, deterministic, off-C: child environment on the short-lived supervisor."""
    temp_dir = resolve_temp_dir()
    checked(REPO)
    checked(Path.cwd())
    target_default = REPO / "rust" / "target"
    target = _resolve_off_c_dir("CARGO_TARGET_DIR", target_default)

    default_cargo_home = (
        Path(REPO.anchor) / "Dev" / "cargo"
        if (os.name == "nt" and _allowed_data_drive(REPO.drive) and (Path(REPO.anchor) / "Dev" / "cargo").is_dir())
        else temp_dir / "cargo"
    )
    cargo_home = _resolve_off_c_dir("CARGO_HOME", default_cargo_home)

    default_rustup_home = (
        Path(REPO.anchor) / "Dev" / "rustup"
        if (os.name == "nt" and _allowed_data_drive(REPO.drive) and (Path(REPO.anchor) / "Dev" / "rustup").is_dir())
        else temp_dir / "rustup"
    )
    rustup_home = _resolve_off_c_dir("RUSTUP_HOME", default_rustup_home)

    for name in ("", "home", "nv_cache", "dxvk_cache"):
        checked(temp_dir / name if name else temp_dir).mkdir(exist_ok=True, parents=True)

    python = require_executable(Path(sys.executable))
    cargo_exe, rustc_exe, rustdoc_exe = find_rust_toolchain()
    c_bins, vc_root, sdk_root = find_c_toolchain()
    ffmpeg, ffprobe = find_ffmpeg_pair()
    blender = find_blender()

    for key in (
        "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "CARGO_MAKEFLAGS", "MAKEFLAGS",
        "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "PYTHONHOME", "PYTHONPATH",
        "RUSTUP_TOOLCHAIN", "FFREPORT", "RAYON_RS_NUM_CPUS",
    ):
        os.environ.pop(key, None)

    for key in (
        "CARGO_BUILD_JOBS", "RUST_TEST_THREADS", "RAYON_NUM_THREADS",
        "RUSTC_WORKER_THREADS", "NUM_JOBS", "NUMBER_OF_PROCESSORS",
        "OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS", "MKL_NUM_THREADS",
        "NUMEXPR_NUM_THREADS", "BLIS_NUM_THREADS",
    ):
        os.environ[key] = "1"

    path_dirs: list[Path] = []
    if cargo_exe is not None:
        path_dirs.append(cargo_exe.parent)
    if rustc_exe is not None:
        path_dirs.append(rustc_exe.parent)
    path_dirs.extend(c_bins)
    path_dirs.append(python.parent)
    if ffmpeg is not None:
        path_dirs.append(ffmpeg.parent)
    if ffprobe is not None:
        path_dirs.append(ffprobe.parent)
    if blender is not None:
        path_dirs.append(blender.parent)
    path_dirs = _dedup_paths([checked_executable(d) for d in path_dirs])

    home = str(temp_dir / "home")
    updates: dict[str, str] = {
        "PATH": os.pathsep.join(map(str, path_dirs)),
        "HOME": home,
        "USERPROFILE": home,
        "LOCALAPPDATA": home,
        "APPDATA": home,
        "TMP": str(temp_dir),
        "TEMP": str(temp_dir),
        "TMPDIR": str(temp_dir),
        "CUDA_CACHE_PATH": str(temp_dir / "nv_cache"),
        "DXVK_STATE_CACHE_PATH": str(temp_dir / "dxvk_cache"),
        "__GL_SHADER_DISK_CACHE_PATH": str(temp_dir / "nv_cache"),
        "CARGO_HOME": str(cargo_home),
        "CARGO_TARGET_DIR": str(target),
        "RUSTUP_HOME": str(rustup_home),
        "PYTHONDONTWRITEBYTECODE": "1",
        "PYTHONNOUSERSITE": "1",
        "PYTHONUTF8": "1",
        "WGPU_ADAPTER_NAME": adapter,
    }
    if cargo_exe is not None:
        updates["JIANGHU_CARGO"] = str(cargo_exe)
    if rustc_exe is not None:
        updates["RUSTC"] = str(rustc_exe)
    if rustdoc_exe is not None:
        updates["RUSTDOC"] = str(rustdoc_exe)
    if ffmpeg is not None:
        updates["JIANGHU_FFMPEG"] = str(ffmpeg)
    if ffprobe is not None:
        updates["JIANGHU_FFPROBE"] = str(ffprobe)
    if blender is not None:
        updates["BLENDER_EXE"] = str(blender)

    if vc_root is not None:
        vc_bin = vc_root / "bin" / "Hostx64" / "x64"
        lib_dirs = [vc_root / "lib" / "x64"]
        if sdk_root is not None:
            lib_dirs.extend([sdk_root / "ucrt" / "x64", sdk_root / "um" / "x64"])
            updates["JIANGHU_SDK_ROOT"] = str(sdk_root)
        updates.update(
            VCToolsInstallDir=f"{vc_root}\\",
            VCINSTALLDIR=f"{vc_root}\\",
            VSCMD_ARG_HOST_ARCH="x64",
            VSCMD_ARG_TGT_ARCH="x64",
            LIB=os.pathsep.join(map(str, lib_dirs)),
            INCLUDE=str(vc_root / "include"),
            CC=str(vc_bin / "cl.exe"),
            CXX=str(vc_bin / "cl.exe"),
            AR=str(vc_bin / "lib.exe"),
            CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=str(vc_bin / "link.exe"),
        )
    else:
        for msvc_key in (
            "VCToolsInstallDir", "VCINSTALLDIR", "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER",
        ):
            os.environ.pop(msvc_key, None)

    os.environ.update(updates)


def command(tool: str, args: list[str]) -> list[str]:
    if tool == "preflight":
        ff = os.environ.get("JIANGHU_FFMPEG", "").strip()
        fp = os.environ.get("JIANGHU_FFPROBE", "").strip()
        if not ff:
            raise FileNotFoundError("missing ffmpeg executable (set JIANGHU_FFMPEG or add ffmpeg to PATH)")
        if not fp:
            raise FileNotFoundError("missing ffprobe executable (set JIANGHU_FFPROBE or add ffprobe to PATH)")
        require_executable(Path(ff))
        require_executable(Path(fp))
        return command(
            "python",
            [
                "-c",
                "import numpy; from PIL import Image; "
                "print('[bevy_guard] NumPy', numpy.__version__, 'Pillow', Image.__version__)",
            ],
        )
    if tool in ("cargo", "rustfmt"):
        cargo_raw = os.environ.get("JIANGHU_CARGO", "").strip()
        cargo_path = Path(cargo_raw) if cargo_raw else find_rust_toolchain()[0]
        if cargo_path is None:
            raise FileNotFoundError("missing cargo executable (set CARGO_HOME/JIANGHU_RUST_BIN or add cargo to PATH)")
        cargo_exe = require_executable(cargo_path)
        if tool == "rustfmt":
            formatter = cargo_exe.with_name("rustfmt" + cargo_exe.suffix)
            return [str(require_executable(formatter)), *args]
        if args[:1] != ["fmt"]:
            rustc_raw = os.environ.get("RUSTC", "").strip()
            if rustc_raw:
                require_executable(Path(rustc_raw))
            msvc_linker = os.environ.get("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER", "").strip()
            if msvc_linker:
                require_executable(Path(msvc_linker))
                sdk_raw = os.environ.get("JIANGHU_SDK_ROOT", "").strip()
                if sdk_raw:
                    sdk = Path(sdk_raw)
                    require_executable(sdk / "um" / "x64" / "kernel32.lib")
                    require_executable(sdk / "ucrt" / "x64" / "ucrt.lib")
        # Normal package checks skip the media fixtures. Only a real
        # recording or a test pass that requests those fixtures needs both tools.
        media_tests = (
            args[:1] == ["test"]
            and ("--include-ignored" in args or "--ignored" in args)
            and any(x in args for x in ("capture::", "jianghu_capture", "jianghu_client", "--workspace"))
        )
        if "--record" in args or media_tests:
            ff = os.environ.get("JIANGHU_FFMPEG", "").strip()
            fp = os.environ.get("JIANGHU_FFPROBE", "").strip()
            if not ff or not fp:
                raise FileNotFoundError("recording/capture requires ffmpeg and ffprobe")
            require_executable(Path(ff))
            require_executable(Path(fp))
        if "--record" in args or "--qa-probe-fast" in args:
            # Avoid probing multiple graphics backends for unattended captures.
            # LWR-14 hard guardrail: NEVER run large wgpu compute/capture on AMD 8060S
            # over Windows Vulkan 26.11.2 LLPC (pin strictly to DX12).
            adapter_lower = os.environ.get("WGPU_ADAPTER_NAME", "").lower()
            if "8060s" in adapter_lower:
                os.environ["WGPU_BACKEND"] = "dx12"
            else:
                os.environ.setdefault("WGPU_BACKEND", "vulkan")
            if ("--qa-probe-fast" in args and "--profile=test" in args
                    and os.environ["WGPU_BACKEND"] == "vulkan"):
                # Keep the same SPIR-V debug setting as a release capture.
                # Extra debug records can cost a full driver compile in
                # the first warmup frame. Validation is a separate flag.
                os.environ.setdefault("WGPU_DEBUG", "0")
        elif "8060s" in os.environ.get("WGPU_ADAPTER_NAME", "").lower():
            os.environ["WGPU_BACKEND"] = "dx12"
        return [str(cargo_exe), *args]
    if tool == "python":
        return [str(require_executable(Path(sys.executable))), "-B", "-s", "-X", "utf8", *args]
    if tool == "blender":
        bl_raw = os.environ.get("BLENDER_EXE", "").strip()
        bl_path = Path(bl_raw) if bl_raw else find_blender()
        if bl_path is None:
            raise FileNotFoundError("missing blender executable (set BLENDER_EXE or install Blender)")
        return [str(require_executable(bl_path)), *args]
    if tool == "ffmpeg":
        ff = os.environ.get("JIANGHU_FFMPEG", "").strip()
        if not ff:
            raise FileNotFoundError("missing ffmpeg executable (set JIANGHU_FFMPEG or add ffmpeg to PATH)")
        exe = require_executable(Path(ff))
        # Limit the contact sheet's decoder, filter pool and encoder independently.
        return [
            str(exe), "-nostdin", "-threads", "1", "-filter_threads", "1",
            *args[:-1], "-threads", "1", args[-1],
        ]
    raise ValueError(f"unknown tool {tool!r}")


def _detect_cargo_bin(args: list[str]) -> str:
    """Resolve the target binary name (`jianghu_poc` or `jianghu_client`) from Cargo CLI args."""
    cargo_args = args[: args.index("--")] if "--" in args else args
    for flag in ("--bin", "-p", "--package"):
        for i, tok in enumerate(cargo_args):
            if tok == flag and i + 1 < len(cargo_args):
                return cargo_args[i + 1]
            if tok.startswith(f"{flag}="):
                return tok.split("=", 1)[1]
    return "jianghu_client"


def cargo_linker_helper() -> Path | None:
    """Identify the exact MSVC helper without changing Cargo's linker selection."""
    # Rust can discover the Build Tools itself. Asking the launcher to
    # set up LIB, CC or a different SDK merely to identify vctip changes
    # the build. In that case the owner can specify just the observed root.
    root = (os.environ.get("VCToolsInstallDir", "").strip()
            or os.environ.get("JIANGHU_VC_HELPER_ROOT", "").strip())
    if not root:
        return None
    folder = Path(root) / "bin" / "Hostx64" / "x64"
    linker = checked_executable(folder / "link.exe")
    helper = checked_executable(folder / "vctip.exe")
    return helper if linker.is_file() and helper.is_file() else None


def quick_link_arg(env):
    """Skip the automatic MSVC PDB for short-lived local test binaries.

    LINK.EXE writes it even with strip=debuginfo. RUSTFLAGS would change
    the dependency fingerprint. Caller flags always take precedence.
    """
    if os.name == "nt" and {
        "LINK", "_LINK_", "JIANGHU_QA_PDB", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_PROFILE_TEST_DEBUG", "CARGO_BUILD_TARGET", "CARGO_BUILD_RUSTFLAGS",
        "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER", "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS",
    }.isdisjoint(env):
        return "/DEBUG:NONE"
    return None


def preview_link_arg(tool, args, env):
    if tool != "cargo" or not args or args[0] != "run" or "--" not in args:
        return None
    split = args.index("--")
    cargo, client = args[:split], args[split + 1:]
    # Offline foley and picture probes share the test-profile client.
    preview = "--qa-probe-fast" in client or (client and client[0] == "--remix-foley")
    if ("--profile=test" in cargo and "jianghu_client" in cargo and "--release" not in cargo
            and preview and "--record" not in client):
        return quick_link_arg(env)
    return None


def main(timeout: str, memory: str, adapter: str, tool: str, *args: str) -> int:
    sys.path.insert(0, str(TOOLS))
    from bevy_windows_job import run

    logical_cpus = 1
    wgpu_backend: str | None = None
    while tool.startswith("--"):
        if tool.startswith("--logical-cpus="):
            logical_cpus = int(tool.split("=", 1)[1])
            if not args or not 1 <= logical_cpus <= 4:
                raise ValueError("require a tool and a CPU budget from 1 to 4")
        elif tool.startswith("--wgpu-backend="):
            wgpu_backend = tool.split("=", 1)[1].strip().lower()
            if wgpu_backend not in ("vulkan", "dx12"):
                raise ValueError(f"unsupported wgpu backend {wgpu_backend!r}")
            if not args:
                raise ValueError("require a tool after --wgpu-backend")
        else:
            raise ValueError(f"unknown guard option {tool!r}")
        tool, *args = args
    # Inspect caller intent before configure installs its own SDK and
    # normalises Cargo's environment.
    preview_link = preview_link_arg(tool, args, os.environ)
    configure(adapter)
    if wgpu_backend is not None:
        os.environ["WGPU_BACKEND"] = wgpu_backend
    if "8060s" in adapter.lower():
        os.environ["WGPU_BACKEND"] = "dx12"
    helper = cargo_linker_helper() if tool == "cargo" else None
    argv = command(tool, list(args))

    def launch(cmd, progress=None):
        if preview_link:
            os.environ["_LINK_"] = preview_link
            print(f"[bevy_guard] preview link {preview_link} (JIANGHU_QA_PDB=1 keeps symbols)",
                  flush=True)
        try:
            return run(
                cmd, int(timeout), int(memory), linker_helper=helper, progress=progress,
                logical_cpus=logical_cpus,
            )
        finally:
            if preview_link:
                os.environ.pop("_LINK_", None)

    if tool == "cargo" and ("--record" in args or "--qa-probe-fast" in args):
        from bevy_capture import CaptureProgress, TRACK, record

        def capture(cmd):
            # Dynamic tours may rehearse before opening their private trace.
            # Once the file exists, previews need the same stall protection.
            trace = Path(cmd[cmd.index("--frames-dir") + 1]) / TRACK
            target = Path(os.environ.get("CARGO_TARGET_DIR", str(REPO / "rust" / "target")))
            bin_name = _detect_cargo_bin(list(args))
            clients = tuple(target / mode / f"{bin_name}.exe" for mode in ("release", "debug"))
            progress = CaptureProgress(trace, clients, rehearsal="--qa-probe-fast" in args)
            return launch(cmd, progress)

        def review_combat(movie, trace):
            script = require_file(TOOLS / "bevy_shot_review.py")
            cmd = command("python", [str(script), str(movie), str(trace)])
            return run(cmd, int(timeout), int(memory), logical_cpus=logical_cpus)

        return record(argv, capture, review_combat=review_combat)
    return launch(argv)


if __name__ == "__main__":
    try:
        sys.exit(main(*sys.argv[1:]))
    except KeyboardInterrupt:
        print("[bevy_guard] cancelled", file=sys.stderr)
        sys.exit(130)
    except (OSError, RuntimeError, ValueError) as exc:
        print(f"[bevy_guard] {exc}", file=sys.stderr, flush=True)
        sys.exit(1)
