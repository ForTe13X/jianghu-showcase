"""Child environment for tools/bevy_dev.ps1. Invoke with isolated, E-resident Python."""
from __future__ import annotations

import os
from pathlib import Path
import sys

TOOLS = Path(__file__).absolute().parent
REPO = TOOLS.parent
RUST = Path(r"E:\Dev\Bevy\toolchain-jianghu-1.97.1")
VC = Path(r"H:\Dev\Bevy\toolchain-probe\msvc\14.44.35207")
SDK = RUST / "sdk" / "c"
CACHE = Path(r"E:\LivingTownCache\cargo")
TEMP = Path(r"E:\tmp\jianghu")
MEDIA = Path(r"E:\Tools\ffmpeg\bin")
QA = RUST / "qa"
BUNDLED_FFMPEG = Path(
    r"E:\LivingTownCache\envs\embodied_ml\Lib\site-packages\imageio_ffmpeg"
    r"\binaries\ffmpeg-win-x86_64-v9.0.2.exe"
)


def checked(path: Path) -> Path:
    """Reject redirects before descending into them, even for a missing leaf."""
    if not path.is_absolute() or path.drive.upper() not in ("E:", "H:") or ".." in path.parts:
        raise ValueError(f"expected absolute local E or H path, got {path}")
    node = Path(path.anchor)
    for part in path.parts[1:]:
        if ":" in part:
            raise ValueError(f"unexpected path component {part}")
        node /= part
        try:
            attrs = node.lstat().st_file_attributes
        except FileNotFoundError:
            break
        if attrs & 0x400:  # FILE_ATTRIBUTE_REPARSE_POINT
            raise ValueError(f"refusing redirected path {node}")
    return path


def require_file(path: Path) -> Path:
    if not checked(path).is_file():
        raise FileNotFoundError(f"missing local prerequisite {path}")
    return path


def configure(adapter: str) -> None:
    # Mutate the short-lived supervisor only. The calling shell keeps its environment.
    rust_bin = RUST / "bin"
    vc_bin = VC / "bin" / "Hostx64" / "x64"
    lib = (VC / "lib" / "x64", SDK / "ucrt" / "x64", SDK / "um" / "x64")
    target = REPO / "rust" / "target"
    for path in (REPO, Path.cwd(), rust_bin, vc_bin, CACHE, target, *lib, MEDIA, QA / "bin", QA / "lib"):
        checked(path)
    for name in ("", "home", "nv_cache", "dxvk_cache"):
        checked(TEMP / name).mkdir(exist_ok=True, parents=True)
    python = require_file(Path(sys.executable))
    # An absolute standalone binary can be used without launching the venv's interpreter.
    ffmpeg = (Path(os.environ["JIANGHU_FFMPEG"]) if os.environ.get("JIANGHU_FFMPEG")
              else QA / "bin" / "ffmpeg.exe" if checked(QA / "bin" / "ffmpeg.exe").is_file()
              else MEDIA / "ffmpeg.exe" if checked(MEDIA / "ffmpeg.exe").is_file()
              else BUNDLED_FFMPEG)
    checked(ffmpeg)
    ffprobe = ffmpeg.with_name("ffprobe.exe")
    for candidate in (ffprobe, QA / "bin" / "ffprobe.exe", MEDIA / "ffprobe.exe"):
        if checked(candidate).is_file():
            ffprobe = candidate
            break
    for key in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER",
                "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "CARGO_MAKEFLAGS", "MAKEFLAGS",
                "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "PYTHONHOME", "PYTHONPATH",
                "RUSTUP_TOOLCHAIN", "FFREPORT", "RAYON_RS_NUM_CPUS"):
        os.environ.pop(key, None)
    for key in ("CARGO_BUILD_JOBS", "RUST_TEST_THREADS", "RAYON_NUM_THREADS",
                "RUSTC_WORKER_THREADS", "NUM_JOBS", "NUMBER_OF_PROCESSORS",
                "OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS", "MKL_NUM_THREADS",
                "NUMEXPR_NUM_THREADS", "BLIS_NUM_THREADS"):
        os.environ[key] = "1"
    home = str(TEMP / "home")
    os.environ.update(
        PATH=os.pathsep.join(map(str, (rust_bin, vc_bin, python.parent, QA / "bin", MEDIA, ffmpeg.parent))),
        HOME=home, USERPROFILE=home, LOCALAPPDATA=home, APPDATA=home,
        TMP=str(TEMP), TEMP=str(TEMP), TMPDIR=str(TEMP),
        CUDA_CACHE_PATH=str(TEMP / "nv_cache"), DXVK_STATE_CACHE_PATH=str(TEMP / "dxvk_cache"),
        __GL_SHADER_DISK_CACHE_PATH=str(TEMP / "nv_cache"),
        CARGO_HOME=str(CACHE), CARGO_TARGET_DIR=str(target), RUSTUP_HOME=home,
        RUSTC=str(rust_bin / "rustc.exe"), RUSTDOC=str(rust_bin / "rustdoc.exe"),
        VCToolsInstallDir=f"{VC}\\", VCINSTALLDIR=f"{VC}\\",
        VisualStudioVersion="17.0", VSCMD_VER="17.14.43",
        VSCMD_ARG_HOST_ARCH="x64", VSCMD_ARG_TGT_ARCH="x64",
        LIB=os.pathsep.join(map(str, lib)), INCLUDE=str(VC / "include"),
        CC=str(vc_bin / "cl.exe"), CXX=str(vc_bin / "cl.exe"), AR=str(vc_bin / "lib.exe"),
        CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=str(vc_bin / "link.exe"),
        PYTHONPATH=str(QA / "lib"), PYTHONDONTWRITEBYTECODE="1", PYTHONNOUSERSITE="1", PYTHONUTF8="1",
        JIANGHU_FFMPEG=str(ffmpeg), JIANGHU_FFPROBE=str(ffprobe), WGPU_ADAPTER_NAME=adapter,
    )


def command(tool: str, args: list[str]) -> list[str]:
    if tool == "preflight":
        require_file(Path(os.environ["JIANGHU_FFMPEG"]))
        require_file(Path(os.environ["JIANGHU_FFPROBE"]))
        return command("python", ["-c", "import numpy; from PIL import Image; "
                                   "print('[bevy_guard] NumPy', numpy.__version__, 'Pillow', Image.__version__)"])
    if tool == "cargo":
        if args[:1] != ["fmt"]:
            require_file(Path(os.environ["RUSTC"]))
            require_file(Path(os.environ["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"]))
            require_file(SDK / "um" / "x64" / "kernel32.lib")
            require_file(SDK / "ucrt" / "x64" / "ucrt.lib")
        if "--record" in args or "capture::" in args:
            require_file(Path(os.environ["JIANGHU_FFMPEG"]))
            require_file(Path(os.environ["JIANGHU_FFPROBE"]))
        if "--record" in args:
            # Avoid probing multiple graphics backends for unattended captures.
            # Respect an explicit user selection. Interactive Play is unchanged.
            os.environ.setdefault("WGPU_BACKEND", "vulkan")
        return [str(require_file(RUST / "bin" / "cargo.exe")), *args]
    if tool == "python":
        return [sys.executable, "-B", "-s", "-X", "utf8", *args]
    if tool == "ffmpeg":
        exe = require_file(Path(os.environ["JIANGHU_FFMPEG"]))
        # Limit the contact sheet's decoder, filter pool and encoder independently.
        return [str(exe), "-nostdin", "-threads", "1", "-filter_threads", "1",
                *args[:-1], "-threads", "1", args[-1]]
    raise ValueError(f"unknown tool {tool!r}")


def main(timeout: str, memory: str, adapter: str, tool: str, *args: str) -> int:
    sys.path.insert(0, str(TOOLS))
    from bevy_windows_job import run

    logical_cpus = 1
    if tool.startswith("--logical-cpus="):
        logical_cpus = int(tool.split("=", 1)[1])
        if not args or not 1 <= logical_cpus <= 4:
            raise ValueError("require a tool and a CPU budget from 1 to 4")
        tool, *args = args
    configure(adapter)
    helper = checked(VC / "bin" / "Hostx64" / "x64" / "vctip.exe") if tool == "cargo" else None
    argv = command(tool, list(args))

    if tool == "cargo" and "--record" in args:
        from bevy_capture import CaptureProgress, TRACK, record

        def capture(cmd):
            # record has redirected both paths into fresh staging directories.
            trace = Path(cmd[cmd.index("--frames-dir") + 1]) / TRACK
            target = REPO / "rust" / "target"
            clients = tuple(target / mode / "jianghu_client.exe" for mode in ("release", "debug"))
            progress = CaptureProgress(trace, clients)
            return run(cmd, int(timeout), int(memory), linker_helper=helper, progress=progress,
                       logical_cpus=logical_cpus)

        return record(argv, capture)
    return run(argv, int(timeout), int(memory), linker_helper=helper, logical_cpus=logical_cpus)


if __name__ == "__main__":
    try:
        sys.exit(main(*sys.argv[1:]))
    except KeyboardInterrupt:
        print("[bevy_guard] cancelled", file=sys.stderr)
        sys.exit(130)
    except (OSError, RuntimeError, ValueError) as exc:
        print(f"[bevy_guard] {exc}", file=sys.stderr, flush=True)
        sys.exit(1)
