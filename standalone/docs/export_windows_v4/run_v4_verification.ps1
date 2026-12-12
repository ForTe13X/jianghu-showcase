param(
    [ValidateSet('All', 'PackProbe', 'Menu', 'PackedGameplay')]
    [string]$Mode = 'All',
    [string]$Godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe',
    [string]$Ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe',
    [string]$Ffprobe = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffprobe.exe',
    [string]$RuntimeRoot
)

$ErrorActionPreference = 'Stop'
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
$evidence = $PSScriptRoot
$exe = Join-Path $project 'build\windows\Jianghu.exe'
$pack = Join-Path $project 'build\windows\Jianghu.pck'
$expectedExeHash = '3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1'
$expectedPackHash = '332574B32ABEE449EA40473EDF2DF8E1002632369A103D89080E1A5BB2078C83'
if (-not $RuntimeRoot) {
    $RuntimeRoot = Join-Path (Split-Path -Parent $project) 'jianghu-export-v4-runtime'
}
$RuntimeRoot = [IO.Path]::GetFullPath($RuntimeRoot)
if ($RuntimeRoot.StartsWith($project + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'RuntimeRoot must be outside the project so profiles cannot enter the release PCK.'
}
foreach ($file in @($Godot, $Ffmpeg, $Ffprobe, $exe, $pack)) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing required file: $file" }
}
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $expectedExeHash -or
    (Get-FileHash -LiteralPath $pack -Algorithm SHA256).Hash -ne $expectedPackHash) {
    throw 'Build pair no longer matches the V4 hashes. Review and update this harness for the new pair.'
}
Write-Output "V4_PAIR_EXE_SHA256=$expectedExeHash"
Write-Output "V4_PAIR_PCK_SHA256=$expectedPackHash"

function New-IsolatedRun([string]$label) {
    $suffix = [guid]::NewGuid().ToString('N').Substring(0, 8)
    $runRoot = Join-Path $RuntimeRoot ("${label}_" + (Get-Date -Format 'yyyyMMddTHHmmss') + "_$suffix")
    $work = Join-Path $runRoot 'off_project_work'
    $roaming = Join-Path $runRoot 'appdata_roaming'
    $local = Join-Path $runRoot 'appdata_local'
    $temp = Join-Path $runRoot 'temp'
    foreach ($dir in @($work, $roaming, $local, $temp)) {
        New-Item -ItemType Directory -Force -Path $dir | Out-Null
    }
    return @{ Root = $runRoot; Work = $work; Roaming = $roaming; Local = $local; Temp = $temp }
}

function Invoke-CapturedProcess([string]$file, [string[]]$arguments, [hashtable]$run,
        [string]$stdout, [string]$stderr) {
    $environment = @{
        APPDATA = $run.Roaming
        LOCALAPPDATA = $run.Local
        TEMP = $run.Temp
        TMP = $run.Temp
    }
    $process = Start-Process -FilePath $file -ArgumentList $arguments -WorkingDirectory $run.Work `
        -Environment $environment -RedirectStandardOutput $stdout -RedirectStandardError $stderr `
        -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "Process exited $($process.ExitCode): $file. Read $stdout and $stderr"
    }
}

function Assert-NewOutput([string[]]$paths) {
    foreach ($path in $paths) {
        if (Test-Path -LiteralPath $path) {
            throw "Existing evidence is immutable; move it aside before a separate V4 run: $path"
        }
    }
}

function Convert-And-Decode([string]$avi, [string]$mp4, [hashtable]$run, [string]$stem) {
    $encodeOut = Join-Path $evidence "$stem.ffmpeg.stdout.log"
    $encodeErr = Join-Path $evidence "$stem.ffmpeg.stderr.log"
    $decodeOut = Join-Path $evidence "$stem.decode.stdout.log"
    $decodeErr = Join-Path $evidence "$stem.decode.stderr.log"
    Assert-NewOutput @($mp4, $encodeOut, $encodeErr, $decodeOut, $decodeErr)
    Invoke-CapturedProcess $Ffmpeg @('-hide_banner', '-loglevel', 'error', '-y', '-i', $avi,
        '-c:v', 'libx264', '-crf', '18', '-preset', 'medium', '-pix_fmt', 'yuv420p',
        '-an', '-movflags', '+faststart', $mp4) $run $encodeOut $encodeErr
    Invoke-CapturedProcess $Ffmpeg @('-hide_banner', '-loglevel', 'error', '-i', $mp4,
        '-f', 'null', 'NUL') $run $decodeOut $decodeErr
    if ((Get-Item -LiteralPath $encodeErr).Length -ne 0 -or
        (Get-Item -LiteralPath $decodeErr).Length -ne 0) {
        throw "FFmpeg reported a problem in $encodeErr or $decodeErr"
    }
    $probeOut = Join-Path $evidence "$stem.ffprobe.json"
    $probeErr = Join-Path $evidence "$stem.ffprobe.stderr.log"
    Assert-NewOutput @($probeOut, $probeErr)
    Invoke-CapturedProcess $Ffprobe @('-v', 'error', '-select_streams', 'v:0',
        '-show_entries', 'stream=codec_name,width,height,r_frame_rate,nb_frames,duration',
        '-of', 'json', $mp4) $run $probeOut $probeErr
    if ((Get-Item -LiteralPath $probeErr).Length -ne 0) { throw "FFprobe reported a problem: $probeErr" }
    Write-Output "$stem SHA256=$((Get-FileHash -LiteralPath $mp4 -Algorithm SHA256).Hash)"
    Write-Output "$stem STREAM=$(Get-Content -LiteralPath $probeOut -Raw)"
}

if ($Mode -in @('All', 'PackProbe')) {
    $stem = 'pack_probe_journey_v4'
    $stdout = Join-Path $evidence "$stem.stdout.log"
    $stderr = Join-Path $evidence "$stem.stderr.log"
    Assert-NewOutput @($stdout, $stderr)
    $run = New-IsolatedRun 'pack_probe'
    Invoke-CapturedProcess $Godot @('--headless', '--main-pack', $pack, '-s',
        'res://docs/export_windows_v4/pack_probe_journey_v4.gd') $run $stdout $stderr
    if (-not (Select-String -LiteralPath $stdout -Pattern 'PACK_PROBE_JOURNEY_V4_PASS' -Quiet)) {
        throw "Pack probe did not report its pass marker: $stdout"
    }
    if ((Get-Item -LiteralPath $stderr).Length -ne 0) { throw "Pack probe emitted stderr: $stderr" }
    $run.Root | Set-Content -LiteralPath (Join-Path $evidence 'pack_probe_profile_path.txt')
    Write-Output "PACK_PROBE_OK profile=$($run.Root)"
}

if ($Mode -in @('All', 'Menu')) {
    $stem = 'export_menu_v4'
    $avi = Join-Path $evidence "$stem.avi"
    $mp4 = Join-Path $evidence "$stem.mp4"
    $png = Join-Path $evidence "$stem.png"
    $stdout = Join-Path $evidence "$stem.stdout.log"
    $stderr = Join-Path $evidence "$stem.stderr.log"
    Assert-NewOutput @($avi, $png, $stdout, $stderr)
    $run = New-IsolatedRun 'export_menu'
    Invoke-CapturedProcess $exe @('--resolution', '1280x720', '--fixed-fps', '60',
        '--write-movie', $avi, '--quit-after', '120') $run $stdout $stderr
    if ((Get-Item -LiteralPath $stderr).Length -ne 0) { throw "Exported EXE emitted stderr: $stderr" }
    Convert-And-Decode $avi $mp4 $run $stem
    $frameOut = Join-Path $evidence "$stem.frame.stdout.log"
    $frameErr = Join-Path $evidence "$stem.frame.stderr.log"
    Assert-NewOutput @($frameOut, $frameErr)
    Invoke-CapturedProcess $Ffmpeg @('-hide_banner', '-loglevel', 'error', '-ss', '1',
        '-i', $mp4, '-frames:v', '1', $png) $run $frameOut $frameErr
    if ((Get-Item -LiteralPath $frameErr).Length -ne 0) { throw "Menu still extraction failed: $frameErr" }
    $run.Root | Set-Content -LiteralPath (Join-Path $evidence 'export_menu_profile_path.txt')
    Write-Output "EXE_MENU_OK profile=$($run.Root)"
}

if ($Mode -in @('All', 'PackedGameplay')) {
    $stem = 'pck_escort_roundtrip_v1'
    $avi = Join-Path $evidence "$stem.avi"
    $mp4 = Join-Path $evidence "$stem.mp4"
    $stdout = Join-Path $evidence "$stem.stdout.log"
    $stderr = Join-Path $evidence "$stem.stderr.log"
    $stillsDir = Join-Path $evidence 'in_game_stills'
    Assert-NewOutput @($avi, $stdout, $stderr, $stillsDir)
    $run = New-IsolatedRun 'pck_escort'
    Invoke-CapturedProcess $Godot @('--main-pack', $pack, '--resolution', '1280x720',
        '--fixed-fps', '60', '--write-movie', $avi,
        'res://docs/export_windows_v4/capture_pck_escort_roundtrip_v1.tscn') $run $stdout $stderr
    if (-not (Select-String -LiteralPath $stdout -Pattern 'Escort/Grave Main complete: saved Escort return' -Quiet)) {
        throw "Packed Main route did not reach its saved return: $stdout"
    }
    Convert-And-Decode $avi $mp4 $run $stem
    $stills = @(Get-ChildItem -LiteralPath $run.Root -Recurse -File -Filter 'pck_escort_*_v1.png')
    $expected = @('pck_escort_forward_start_v1.png', 'pck_escort_forward_mid_v1.png',
        'pck_escort_forward_end_v1.png', 'pck_escort_reverse_start_v1.png',
        'pck_escort_reverse_mid_v1.png', 'pck_escort_reverse_end_v1.png',
        'pck_escort_return_world_v1.png')
    $actual = @($stills | ForEach-Object Name | Sort-Object)
    if (@(Compare-Object ($expected | Sort-Object) $actual).Count -ne 0) {
        throw "Expected seven native PCK stills; found: $($actual -join ', ')"
    }
    New-Item -ItemType Directory -Path $stillsDir | Out-Null
    $stills | Copy-Item -Destination $stillsDir
    $run.Root | Set-Content -LiteralPath (Join-Path $evidence 'pck_escort_profile_path.txt')
    Write-Output "PCK_GAMEPLAY_OK profile=$($run.Root) stills=$stillsDir"
}
