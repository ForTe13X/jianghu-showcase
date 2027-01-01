"""Run one foreground Windows process tree in a private, non-inheritable Job.

CreateProcess receives the job at creation. No uncontained process runs while
the supervisor is configuring limits. No name-based process lookup or cleanup.
"""
from __future__ import annotations

import ctypes as ct
from ctypes import wintypes as w
from contextlib import ExitStack, contextmanager
import msvcrt
import os
import subprocess
import sys
import time

kernel = ct.WinDLL("kernel32", use_last_error=True)
SIZE = ct.c_size_t
PTR = ct.c_void_p
U64 = ct.c_ulonglong


class _BasicLimits(ct.Structure):
    _fields_ = [
        ("process_time", U64), ("job_time", U64), ("flags", w.DWORD),
        ("working_min", SIZE), ("working_max", SIZE), ("active_limit", w.DWORD),
        ("affinity", SIZE), ("priority", w.DWORD), ("scheduling", w.DWORD),
    ]


class _Limits(ct.Structure):
    _fields_ = [
        ("basic", _BasicLimits), ("io", U64 * 6), ("process_memory", SIZE),
        ("job_memory", SIZE), ("peak_process", SIZE), ("peak_job", SIZE),
    ]


class _Accounting(ct.Structure):
    _fields_ = [
        ("times", U64 * 4), ("faults", w.DWORD), ("total", w.DWORD),
        ("active", w.DWORD), ("terminated", w.DWORD),
    ]


class _StartupInfoEx(ct.Structure):
    _fields_ = [
        ("cb", w.DWORD), ("reserved", PTR), ("desktop", PTR), ("title", PTR),
        ("position_size_fill", w.DWORD * 7), ("flags", w.DWORD),
        ("show", w.WORD), ("reserved_size", w.WORD), ("reserved_data", PTR),
        ("stdin", w.HANDLE), ("stdout", w.HANDLE), ("stderr", w.HANDLE),
        ("attributes", PTR),
    ]


class _ProcessInfo(ct.Structure):
    _fields_ = [
        ("process", w.HANDLE), ("thread", w.HANDLE),
        ("pid", w.DWORD), ("tid", w.DWORD),
    ]


def _api(name, result, *args):
    api = getattr(kernel, name)
    api.argtypes, api.restype = args, result
    return api


_create_job = _api("CreateJobObjectW", w.HANDLE, PTR, w.LPCWSTR)
_set_job = _api("SetInformationJobObject", w.BOOL, w.HANDLE, ct.c_int, PTR, w.DWORD)
_query_job = _api("QueryInformationJobObject", w.BOOL, w.HANDLE, ct.c_int, PTR, w.DWORD, PTR)
_stop_job = _api("TerminateJobObject", w.BOOL, w.HANDLE, w.UINT)
_affinity = _api("GetProcessAffinityMask", w.BOOL, w.HANDLE, PTR, PTR)
_open = _api("OpenProcess", w.HANDLE, w.DWORD, w.BOOL, w.DWORD)
_close = _api("CloseHandle", w.BOOL, w.HANDLE)
_create_mutex = _api("CreateMutexW", w.HANDLE, PTR, w.BOOL, w.LPCWSTR)
_release_mutex = _api("ReleaseMutex", w.BOOL, w.HANDLE)
_init_attrs = _api("InitializeProcThreadAttributeList", w.BOOL, PTR, w.DWORD, w.DWORD, PTR)
_set_attr = _api("UpdateProcThreadAttribute", w.BOOL, PTR, w.DWORD, SIZE, PTR, SIZE, PTR, PTR)
_free_attrs = _api("DeleteProcThreadAttributeList", None, PTR)
_create = _api("CreateProcessW", w.BOOL, w.LPCWSTR, w.LPWSTR, PTR, PTR, w.BOOL,
               w.DWORD, PTR, w.LPCWSTR, PTR, PTR)
_wait = _api("WaitForMultipleObjects", w.DWORD, w.DWORD, PTR, w.BOOL, w.DWORD)
_exit_code = _api("GetExitCodeProcess", w.BOOL, w.HANDLE, PTR)
_in_job = _api("IsProcessInJob", w.BOOL, w.HANDLE, w.HANDLE, PTR)
_image = _api("QueryFullProcessImageNameW", w.BOOL, w.HANDLE, w.DWORD, PTR, PTR)


def _check(value):
    if not value:
        raise ct.WinError(ct.get_last_error())
    return value


@contextmanager
def development_lease(wait_seconds=0):
    """Share bevy_dev.ps1's session lock across a complete Python QA tier."""
    mutex = _check(_create_mutex(None, False, r"Local\Jianghu.BevyDev"))
    try:
        # Block in the kernel. Return to Python between slices for Ctrl+C.
        deadline = time.monotonic() + wait_seconds
        handles = (w.HANDLE * 1)(mutex)
        while True:
            remaining = deadline - time.monotonic()
            timeout = max(0, min(500, int(1000 * remaining)))
            result = _wait(1, handles, False, timeout)
            if result != 258:  # WAIT_TIMEOUT
                break
            if not timeout or time.monotonic() >= deadline:
                raise BlockingIOError("another Bevy action is running in this session")
        if result not in (0, 0x80):  # WAIT_OBJECT_0 or WAIT_ABANDONED_0 grants ownership
            raise ct.WinError(ct.get_last_error())
        try:
            yield
        finally:
            _check(_release_mutex(mutex))
    finally:
        _check(_close(mutex))


class _Memory(ct.Structure):
    _fields_ = [("length", w.DWORD), ("load", w.DWORD), ("physical", U64),
                ("free", U64), ("commit", U64), ("remaining", U64), ("reserved", U64 * 3)]


_times = _api("GetSystemTimes", w.BOOL, PTR, PTR, PTR)
_memory = _api("GlobalMemoryStatusEx", w.BOOL, PTR)


def _ticks():
    t = (U64 * 3)()
    _check(_times(ct.byref(t, 0), ct.byref(t, 8), ct.byref(t, 16)))
    return t[0], t[1]+t[2]  # idle, kernel (including idle) + user


def _affinity_limit(available, system, budget):
    """Opt in only. Never expand a parent's mask or use over a quarter of the group."""
    if type(budget) is not int or not 1 <= budget <= 4:
        raise ValueError("expected a CPU budget from 1 to 4")
    allowed = available & system
    if not allowed:
        raise ValueError("empty affinity")
    pick = (allowed & (1 << 24)) or (allowed & -allowed)
    ceiling = min(budget, max(1, system.bit_count() // 4))
    # Prefer even-numbered siblings on the development host. Skip adjacent
    # CPUs on other machines too. Using fewer CPUs is always acceptable.
    for cpu in (*range(26, system.bit_length(), 2), *range(system.bit_length())):
        if pick.bit_count() >= ceiling:
            break
        bit = 1 << cpu
        if allowed & bit and not (pick | (pick << 1) | (pick >> 1)) & bit:
            pick |= bit
    return pick


_CPU_HINT = r"Local\Jianghu.BevyWorker."


def _placement(stack, available, system, budget):
    """Prefer separate logical CPUs for independent, already authorized jobs.

    A named handle only announces a preference. Nobody waits for a core.
    Nested launchers may inherit a fully occupied mask, in which case
    they share it. Never widen a parent's allowance or add an SMT sibling.
    """
    preferred = _affinity_limit(available, system, budget)
    pool = _affinity_limit(available, system, 4)
    spare = stack.enter_context(ExitStack())
    primary = used = 0
    while pool and used.bit_count() < preferred.bit_count():
        bit = _affinity_limit(preferred & pool or pool, system, 1)
        pool ^= bit
        ct.set_last_error(0)
        handle = _create_mutex(None, False, _CPU_HINT + str(bit.bit_length() - 1))
        if not handle:
            continue
        if ct.get_last_error() == 183:  # ERROR_ALREADY_EXISTS
            _check(_close(handle))
            continue
        (spare if primary else stack).callback(_close, handle)
        primary = primary or bit
        used |= bit
    return used or preferred, primary or _affinity_limit(preferred, system, 1), spare


class _Pressure:
    """Sample from the existing blocking wait. A job can slow down but never ramp itself up."""
    def __init__(self, memory_mib):
        self.budget = memory_mib
        self.prev = _ticks()
        self.hot = 0
        self.peak_cpu = 0.
        self.min_free = 1 << 31
        self.min_commit = 1 << 31

    def sample(self):
        idle, total = _ticks()
        di, dt = idle-self.prev[0], total-self.prev[1]
        self.prev = idle, total
        cpu = 100. * (1. - di/dt) if 0 <= di <= dt and dt > 0 else 100.
        ram = _Memory()
        ram.length = ct.sizeof(ram)
        _check(_memory(ct.byref(ram)))
        free, remaining = ram.free >> 20, ram.remaining >> 20
        self.min_free = min(self.min_free, free)
        self.min_commit = min(self.min_commit, remaining)
        self.peak_cpu = max(self.peak_cpu, cpu)
        self.hot = self.hot + 1 if cpu >= 35. else 0
        return (cpu >= 60. or self.hot >= 2 or ram.load >= 85 or
                remaining < self.budget + 1024)

    def summary(self):
        return (f"host samples: max CPU {self.peak_cpu:.1f}% "
                f"min free {self.min_free} MiB physical, {self.min_commit} MiB commit")


def _launch(job, argv):
    # Inherit just stdio. In particular, the job handle must die with this owner.
    with ExitStack() as stack:
        null = stack.enter_context(open(os.devnull, "rb"))
        handles = (w.HANDLE * 3)()
        for i, stream in enumerate((null, sys.stdout, sys.stderr)):
            fd = os.dup(stream.fileno())
            stack.callback(os.close, fd)
            os.set_inheritable(fd, True)
            handles[i] = msvcrt.get_osfhandle(fd)

        size = SIZE()
        _init_attrs(None, 2, 0, ct.byref(size))
        attrs = ct.create_string_buffer(size.value)
        _check(_init_attrs(attrs, 2, 0, ct.byref(size)))
        stack.callback(_free_attrs, attrs)
        jobs = (w.HANDLE * 1)(job)
        # PROC_THREAD_ATTRIBUTE_JOB_LIST and PROC_THREAD_ATTRIBUTE_HANDLE_LIST.
        for key, values in ((0x2000D, jobs), (0x20002, handles)):
            _check(_set_attr(attrs, 0, key, values, ct.sizeof(values), None, None))
        info = _StartupInfoEx()
        info.cb = ct.sizeof(info)
        info.flags = subprocess.STARTF_USESTDHANDLES
        info.stdin, info.stdout, info.stderr = handles
        info.attributes = ct.addressof(attrs)
        proc = _ProcessInfo()
        cmd = ct.create_unicode_buffer(subprocess.list2cmdline(argv))
        flags = 0x80000 | subprocess.BELOW_NORMAL_PRIORITY_CLASS  # EXTENDED_STARTUPINFO_PRESENT
        _check(_create(argv[0], cmd, None, None, True, flags, None, None,
                       ct.byref(info), ct.byref(proc)))
        _close(proc.thread)
        return proc.process


def _active(job):
    info = _Accounting()
    _check(_query_job(job, 1, ct.byref(info), ct.sizeof(info), None))
    return info.active


def _members(job):
    """Only inspect verified members. Cleanup always uses the private job handle."""
    class ProcessIds(ct.Structure):
        _fields_ = [("assigned", w.DWORD), ("count", w.DWORD), ("ids", SIZE * 16)]

    info = ProcessIds()
    _check(_query_job(job, 3, ct.byref(info), ct.sizeof(info), None))
    names = []
    for pid in info.ids[:info.count]:
        process = _open(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        if not process:
            names.append("unknown")
            continue
        try:
            member = w.BOOL()
            name = ct.create_unicode_buffer(1024)
            size = w.DWORD(len(name))
            if (_in_job(process, job, ct.byref(member)) and member.value
                    and _image(process, 0, name, ct.byref(size))):
                names.append(name.value)
            else:
                names.append("unknown")
        finally:
            _close(process)
    return names


def _drain(job, seconds):
    until = time.monotonic() + seconds
    while _active(job):
        if time.monotonic() >= until:
            return False
        time.sleep(0.025)
    return True


def run(argv, timeout_s, memory_mib, *, parent_pid=None, linker_helper=None, progress=None,
        logical_cpus=1):
    """Return the root's exit status. Reject a failed parent, deadline or leaked child."""
    if not (0 < timeout_s <= 86400 and 64 <= memory_mib <= 65536):
        raise ValueError("invalid job timeout or memory budget")
    if not os.path.isabs(argv[0]):
        raise ValueError("expected an absolute executable path")
    with ExitStack() as stack:
        parent = _check(_open(0x100000, False, parent_pid or os.getppid()))  # SYNCHRONIZE
        stack.callback(_close, parent)
        job = _check(_create_job(None, None))
        stack.callback(_close, job)
        available, system = SIZE(), SIZE()
        _check(_affinity(w.HANDLE(-1), ct.byref(available), ct.byref(system)))
        limits = _Limits()
        # KILL_ON_JOB_CLOSE | JOB_MEMORY | PRIORITY_CLASS | AFFINITY | ACTIVE_PROCESS
        limits.basic.flags = 0x2000 | 0x200 | 0x20 | 0x10 | 0x08
        limits.basic.active_limit = 16
        pressure = _Pressure(memory_mib) if logical_cpus > 1 else None
        budget = logical_cpus
        if pressure:
            time.sleep(.25)
            if pressure.sample() or pressure.hot:
                budget = 1
        limits.basic.affinity, single, spare = _placement(stack, available.value, system.value, budget)
        if pressure:
            print(f"[bevy_guard] CPU allowance {limits.basic.affinity.bit_count()}/{logical_cpus} "
                  f"{pressure.summary()}", file=sys.stderr, flush=True)
        limits.basic.priority = subprocess.BELOW_NORMAL_PRIORITY_CLASS
        limits.job_memory = memory_mib << 20
        _check(_set_job(job, 9, ct.byref(limits), ct.sizeof(limits)))  # ExtendedLimitInformation
        started = time.monotonic()
        process = _launch(job, argv)
        stack.callback(_close, process)
        handles = (w.HANDLE * 2)(parent, process)
        next_sample = started + 3
        next_report = started + 15
        next_check = started + 1
        try:
            # Return to Python periodically for Ctrl+C even when the PowerShell
            # host survives cancellation. The wait itself is a blocking OS wait.
            while True:
                remaining = timeout_s - (time.monotonic() - started)
                if remaining <= 0:
                    raise TimeoutError(f"exceeded {timeout_s}s for {os.path.basename(argv[0])}")
                state = _wait(2, handles, False, min(250, max(1, int(remaining * 1000))))
                if state != 258:  # WAIT_TIMEOUT
                    break
                # Reuse the blocking wait and private job. No watcher
                # thread, subprocess, global process search or timers.
                if pressure and time.monotonic() >= next_sample:
                    if pressure.sample() and limits.basic.affinity != single:
                        limits.basic.affinity = single
                        _check(_set_job(job, 9, ct.byref(limits), ct.sizeof(limits)))
                        spare.close()
                        print(f"[bevy_guard] reducing to one CPU {pressure.summary()}",
                              file=sys.stderr, flush=True)
                    next_sample = time.monotonic() + 3
                if progress is not None and time.monotonic() >= next_check:
                    progress(time.monotonic(), lambda: _members(job))
                    next_check = time.monotonic() + 4
                if "--record" in argv and time.monotonic() >= next_report:
                    _check(_query_job(job, 9, ct.byref(limits), ct.sizeof(limits), None))
                    elapsed = time.monotonic() - started
                    print(f"[bevy_guard] recording job {elapsed:.0f}s "
                          f"peak commit {limits.peak_job / 1048576:.1f}/{memory_mib} MiB",
                          file=sys.stderr, flush=True)
                    next_report = time.monotonic() + (15 if elapsed < 90 else 60)
            if state == 0:
                raise RuntimeError("launcher exited")
            if state != 1:
                raise ct.WinError(ct.get_last_error())
            code = w.DWORD()
            _check(_exit_code(process, ct.byref(code)))
            if not _drain(job, 0.25):
                members = _members(job)
                # MSVC leaves its helper running even after a successful tiny link.
                # The finally block reaps it before the next command. A basename
                # match, unqueryable member or any other descendant still fails.
                if members and (not linker_helper or any(
                        os.path.normcase(m) != os.path.normcase(linker_helper) for m in members)):
                    raise RuntimeError(f"command exited leaving live descendants: {members}")
                if members:
                    print(f"[bevy_guard] reaping owned linker helper {members}", file=sys.stderr)
            return code.value
        finally:
            if _active(job):
                _check(_stop_job(job, 1))
                if not _drain(job, 3):
                    raise RuntimeError("Windows did not finish terminating the job in 3s")
            _check(_query_job(job, 9, ct.byref(limits), ct.sizeof(limits), None))
            if pressure:
                accounting = _Accounting()
                _check(_query_job(job, 1, ct.byref(accounting), ct.sizeof(accounting), None))
                spent = sum(accounting.times[:2]) / 10_000_000
                print(f"[bevy_guard] job CPU {spent:.2f}s {pressure.summary()}", file=sys.stderr)
            print(f"[bevy_guard] {os.path.basename(argv[0])} {time.monotonic() - started:.2f}s "
                  f"peak commit {limits.peak_job / 1048576:.1f}/{memory_mib} MiB "
                  f"affinity {limits.basic.affinity:#x} · 0 active", file=sys.stderr, flush=True)
