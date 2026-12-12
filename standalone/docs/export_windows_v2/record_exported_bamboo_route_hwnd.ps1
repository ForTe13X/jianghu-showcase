param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$ProfileDir,
    [string]$OutputDir = $PSScriptRoot,
    [string]$Stem = 'export_bamboo_route_v1',
    [int]$StartDelayMs = 3500,
    [int]$DetailHoldMs = 1500,
    [int]$JourneyHoldMs = 2500,
    [switch]$ContinueTravel
)

$ErrorActionPreference = 'Stop'
$exePath = (Resolve-Path -LiteralPath $Exe).Path
$packPath = Join-Path (Split-Path -Parent $exePath) 'Jianghu.pck'
if (-not (Test-Path -LiteralPath $packPath)) { throw 'Jianghu.pck is missing beside the EXE' }
$exeHash = (Get-FileHash -LiteralPath $exePath -Algorithm SHA256).Hash
$packHash = (Get-FileHash -LiteralPath $packPath -Algorithm SHA256).Hash
if ($exeHash -ne '3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1' -or
    $packHash -ne '5DF4E7E2547843161CE421063CBC8EC16AFD52DDF47A5AEB0609BC15EDE0A145') {
    throw 'EXE/PCK hash differs from the checked release pair'
}
$outputPath = (Resolve-Path -LiteralPath $OutputDir).Path
if (Test-Path -LiteralPath $ProfileDir) {
    if (Get-ChildItem -LiteralPath $ProfileDir -Force | Select-Object -First 1) {
        throw 'ProfileDir is not empty; use a fresh isolated APPDATA path'
    }
} else {
    New-Item -ItemType Directory -Force -Path $ProfileDir | Out-Null
}
$profilePath = (Resolve-Path -LiteralPath $ProfileDir).Path

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class JianghuTargetKeysV2 {
    [DllImport("user32.dll")]
    public static extern bool IsWindow(IntPtr hwnd);
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint processId);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool PostMessage(IntPtr hwnd, uint message, IntPtr wParam, IntPtr lParam);
}
'@

$videoPath = Join-Path $outputPath "$Stem.avi"
foreach ($existingPath in @($videoPath,
        (Join-Path $outputPath "${Stem}_godot.log"),
        (Join-Path $outputPath "${Stem}_stdout.log"),
        (Join-Path $outputPath "${Stem}_stderr.log"))) {
    if (Test-Path -LiteralPath $existingPath) {
        throw "Capture output already exists: $existingPath"
    }
}
$args = @(
    '--windowed', '--resolution', '1280x720', '--rendering-method', 'gl_compatibility',
    '--write-movie', $videoPath, '--fixed-fps', '60', '--quit-after', '1200',
    '--log-file', (Join-Path $outputPath "${Stem}_godot.log")
)
$game = Start-Process -FilePath $exePath -ArgumentList $args `
    -WorkingDirectory (Split-Path -Parent $exePath) -Environment @{ APPDATA = $profilePath } `
    -PassThru -RedirectStandardOutput (Join-Path $outputPath "${Stem}_stdout.log") `
    -RedirectStandardError (Join-Path $outputPath "${Stem}_stderr.log")

function Test-JianghuTitle([string]$title) {
    return $title -eq 'Jianghu · Standalone Reimplementation' -or (
        $title.StartsWith('MovieWriter: Frame ') -and
        $title.EndsWith(' - Jianghu · Standalone Reimplementation'))
}

try {
    $hwnd = [IntPtr]::Zero
    $lastCandidate = [IntPtr]::Zero
    $stablePolls = 0
    for ($n = 0; $n -lt 150; $n++) {
        Start-Sleep -Milliseconds 100
        $game.Refresh()
        if ($game.HasExited) { throw "Jianghu exited before its window appeared: $($game.ExitCode)" }
        $candidate = $game.MainWindowHandle
        [uint32]$candidateOwner = 0
        if ($candidate -eq [IntPtr]::Zero -or
            -not (Test-JianghuTitle $game.MainWindowTitle) -or
            -not [JianghuTargetKeysV2]::IsWindow($candidate)) {
            $stablePolls = 0
            continue
        }
        [void][JianghuTargetKeysV2]::GetWindowThreadProcessId($candidate, [ref]$candidateOwner)
        if ($candidateOwner -ne [uint32]$game.Id) {
            $stablePolls = 0
            continue
        }
        $stablePolls = if ($candidate -eq $lastCandidate) { $stablePolls + 1 } else { 1 }
        $lastCandidate = $candidate
        if ($stablePolls -ge 8) {
            $hwnd = $candidate
            break
        }
    }
    if ($hwnd -eq [IntPtr]::Zero) {
        throw "Jianghu HWND never stabilized: current=$($game.MainWindowHandle) title=$($game.MainWindowTitle)"
    }
    function Confirm-TargetWindow {
        $game.Refresh()
        $currentHandle = $game.MainWindowHandle
        $currentTitle = $game.MainWindowTitle
        $isWindow = [JianghuTargetKeysV2]::IsWindow($hwnd)
        if ($game.HasExited -or $currentHandle -ne $hwnd -or
            -not (Test-JianghuTitle $currentTitle) -or
            -not $isWindow) {
            throw "Verified Jianghu target window changed: exited=$($game.HasExited) current=$currentHandle expected=$hwnd title=$currentTitle is_window=$isWindow"
        }
        [uint32]$ownerPid = 0
        [void][JianghuTargetKeysV2]::GetWindowThreadProcessId($hwnd, [ref]$ownerPid)
        if ($ownerPid -ne [uint32]$game.Id) {
            throw "Target HWND owner PID changed: $ownerPid"
        }
    }
    Confirm-TargetWindow
    $inputClock = [System.Diagnostics.Stopwatch]::StartNew()
    $events = New-Object 'System.Collections.Generic.List[string]'
    function Send-TargetKey([int]$vk, [int]$scan, [string]$label) {
        Confirm-TargetWindow
        $atMs = $inputClock.ElapsedMilliseconds
        $downParam = [IntPtr]([int64](1 -bor ($scan -shl 16)))
        $upParam = [IntPtr]([int64](0xC0000001 -bor ($scan -shl 16)))
        $down = [JianghuTargetKeysV2]::PostMessage($hwnd, 0x100, [IntPtr]$vk, $downParam)
        Start-Sleep -Milliseconds 60
        Confirm-TargetWindow
        $up = [JianghuTargetKeysV2]::PostMessage($hwnd, 0x101, [IntPtr]$vk, $upParam)
        $events.Add(('{0}@{1}ms:{2}/{3}' -f $label, $atMs, $down, $up))
        if (-not $down -or -not $up) {
            throw "Targeted key delivery failed: $label (down=$down, up=$up)"
        }
        Start-Sleep -Milliseconds 90
    }
    Start-Sleep -Milliseconds $StartDelayMs
    Send-TargetKey 13 28 'Enter'
    Start-Sleep -Milliseconds 900
    for ($i = 1; $i -le 3; $i++) { Send-TargetKey 68 32 "D$i" }
    for ($i = 1; $i -le 5; $i++) { Send-TargetKey 65 30 "A$i" }
    Start-Sleep -Milliseconds 350
    Send-TargetKey 69 18 'E'
    Start-Sleep -Milliseconds $DetailHoldMs
    Send-TargetKey 13 28 'ConfirmWestGate'
    Start-Sleep -Milliseconds $JourneyHoldMs
    if ($ContinueTravel) { Send-TargetKey 13 28 'ContinueJourney' }
    Write-Output "TARGET_PID=$($game.Id) HWND=$hwnd TITLE=$($game.MainWindowTitle) OWNER_PID=$($game.Id)"
    Write-Output "RELEASE_HASHES=EXE:$exeHash,PCK:$packHash"
    Write-Output "ISOLATED_APPDATA=$profilePath"
    Write-Output "CAPTURE_SETTINGS=StartDelayMs:$StartDelayMs,DetailHoldMs:$DetailHoldMs,JourneyHoldMs:$JourneyHoldMs,ContinueTravel:$ContinueTravel"
    Write-Output "TARGET_EVENTS=$($events -join ',')"
    $finished = $game.WaitForExit(120000)
    if (-not $finished) { throw 'Jianghu did not exit within the 120-second capture limit' }
    Write-Output "EXIT=$($game.ExitCode)"
    Write-Output "VIDEO=$videoPath"
    if ($game.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $videoPath)) {
        throw 'Godot did not finish the engine-rendered movie successfully'
    }
} finally {
    if (-not $game.HasExited) { Stop-Process -Id $game.Id -Force }
}
