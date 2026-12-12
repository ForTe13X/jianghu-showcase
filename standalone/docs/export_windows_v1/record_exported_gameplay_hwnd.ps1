param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][string]$ProfileDir,
    [string]$OutputDir = $PSScriptRoot,
    [string]$Stem = 'export_gameplay_hwnd_v1',
    [int]$StartDelayMs = 3500
)

$ErrorActionPreference = 'Stop'
$exePath = (Resolve-Path -LiteralPath $Exe).Path
$packPath = Join-Path (Split-Path -Parent $exePath) 'Jianghu.pck'
if (-not (Test-Path -LiteralPath $packPath)) { throw 'Jianghu.pck is missing beside the EXE' }
$exeHash = (Get-FileHash -LiteralPath $exePath -Algorithm SHA256).Hash
$packHash = (Get-FileHash -LiteralPath $packPath -Algorithm SHA256).Hash
if ($exeHash -ne '3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1' -or
    $packHash -ne '7557C6DBA0B05BC631F7C9B87B2BD12C005916380FFFA870AE81F70A2D8A864D') {
    throw 'EXE/PCK hash differs from the checked release pair'
}
$outputPath = (Resolve-Path -LiteralPath $OutputDir).Path
New-Item -ItemType Directory -Force -Path $ProfileDir | Out-Null
$profilePath = (Resolve-Path -LiteralPath $ProfileDir).Path

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class JianghuTargetKeys {
    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool PostMessage(IntPtr hwnd, uint message, IntPtr wParam, IntPtr lParam);
}
'@

$videoPath = Join-Path $outputPath "$Stem.avi"
$args = @(
    '--windowed', '--resolution', '1280x720', '--rendering-method', 'gl_compatibility',
    '--write-movie', $videoPath, '--fixed-fps', '60', '--quit-after', '600',
    '--log-file', (Join-Path $outputPath "${Stem}_godot.log")
)
$game = Start-Process -FilePath $exePath -ArgumentList $args `
    -WorkingDirectory (Split-Path -Parent $exePath) -Environment @{ APPDATA = $profilePath } `
    -PassThru -RedirectStandardOutput (Join-Path $outputPath "${Stem}_stdout.log") `
    -RedirectStandardError (Join-Path $outputPath "${Stem}_stderr.log")

try {
    $hwnd = [IntPtr]::Zero
    for ($n = 0; $n -lt 100; $n++) {
        Start-Sleep -Milliseconds 100
        $game.Refresh()
        if ($game.HasExited) { throw "Jianghu exited before its window appeared: $($game.ExitCode)" }
        if ($game.MainWindowHandle -ne [IntPtr]::Zero -and
            $game.MainWindowTitle -eq 'Jianghu · Standalone Reimplementation') {
            $hwnd = $game.MainWindowHandle
            break
        }
    }
    if ($hwnd -eq [IntPtr]::Zero -or $game.MainWindowTitle -ne 'Jianghu · Standalone Reimplementation') {
        throw 'Target window title/handle did not match the Jianghu EXE'
    }
    $focusSet = [JianghuTargetKeys]::SetForegroundWindow($hwnd)
    $events = New-Object 'System.Collections.Generic.List[string]'
    function Send-TargetKey([int]$vk, [int]$scan, [string]$label) {
        $downParam = [IntPtr]([int64](1 -bor ($scan -shl 16)))
        $upParam = [IntPtr]([int64](0xC0000001 -bor ($scan -shl 16)))
        $down = [JianghuTargetKeys]::PostMessage($hwnd, 0x100, [IntPtr]$vk, $downParam)
        Start-Sleep -Milliseconds 60
        $up = [JianghuTargetKeys]::PostMessage($hwnd, 0x101, [IntPtr]$vk, $upParam)
        $events.Add(('{0}:{1}/{2}' -f $label, $down, $up))
        Start-Sleep -Milliseconds 90
    }
    Start-Sleep -Milliseconds $StartDelayMs
    Send-TargetKey 13 28 'Enter'
    Start-Sleep -Milliseconds 900
    for ($i = 1; $i -le 3; $i++) { Send-TargetKey 68 32 "D$i" }
    for ($i = 1; $i -le 5; $i++) { Send-TargetKey 65 30 "A$i" }
    Start-Sleep -Milliseconds 350
    Send-TargetKey 69 18 'E'
    Write-Output "TARGET_PID=$($game.Id) HWND=$hwnd TITLE=$($game.MainWindowTitle) FOCUS_SET=$focusSet"
    Write-Output "TARGET_EVENTS=$($events -join ',')"
    $finished = $game.WaitForExit(60000)
    if (-not $finished) { throw 'Jianghu did not exit within the 60-second capture limit' }
    Write-Output "EXIT=$($game.ExitCode)"
    Write-Output "VIDEO=$videoPath"
} finally {
    if (-not $game.HasExited) { Stop-Process -Id $game.Id -Force }
}
