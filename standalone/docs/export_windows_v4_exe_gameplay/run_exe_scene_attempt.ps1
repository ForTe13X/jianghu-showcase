param(
    [ValidateSet('SceneFlag', 'Positional', 'Both')]
    [string]$Mode = 'Both',
    [string]$RuntimeRoot = 'D:\Documents\Dev\jianghu-export-v4-exe-scene-runtime',
    [string]$EvidenceDir,
    [string]$Ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe',
    [string]$Ffprobe = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffprobe.exe'
)

$ErrorActionPreference = 'Stop'
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
if (-not $EvidenceDir) { $EvidenceDir = $PSScriptRoot }
$EvidenceDir = [IO.Path]::GetFullPath($EvidenceDir)
New-Item -ItemType Directory -Path $EvidenceDir -Force | Out-Null
$exe = Join-Path $project 'build\windows\Jianghu.exe'
$pack = Join-Path $project 'build\windows\Jianghu.pck'
$expectedExeHash = '3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1'
$expectedPackHash = '332574B32ABEE449EA40473EDF2DF8E1002632369A103D89080E1A5BB2078C83'
$scene = 'res://docs/export_windows_v4/capture_pck_escort_roundtrip_v1.tscn'
$marker = 'Escort/Grave Main complete: saved Escort return'
$RuntimeRoot = [IO.Path]::GetFullPath($RuntimeRoot)
if ($RuntimeRoot.StartsWith($project + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'RuntimeRoot must be outside the project.'
}
foreach ($file in @($exe, $pack, $Ffmpeg, $Ffprobe)) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing $file" }
}
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $expectedExeHash -or
    (Get-FileHash -LiteralPath $pack -Algorithm SHA256).Hash -ne $expectedPackHash) {
    throw 'The exact V4 release pair is no longer present.'
}

$attempts = if ($Mode -eq 'Both') { @('SceneFlag', 'Positional') } else { @($Mode) }
$success = $false
foreach ($attempt in $attempts) {
    $stamp = (Get-Date -Format 'yyyyMMddTHHmmss') + '_' + [guid]::NewGuid().ToString('N').Substring(0, 8)
    $runRoot = Join-Path $RuntimeRoot ("${attempt}_$stamp")
    $work = Join-Path $runRoot 'off_project_work'
    $roaming = Join-Path $runRoot 'appdata_roaming'
    $local = Join-Path $runRoot 'appdata_local'
    $temp = Join-Path $runRoot 'temp'
    foreach ($dir in @($work, $roaming, $local, $temp)) {
        New-Item -ItemType Directory -Path $dir -Force | Out-Null
    }
    $avi = Join-Path $runRoot 'exe_scene_attempt.avi'
    $stdout = Join-Path $EvidenceDir ("$attempt.stdout.log")
    $stderr = Join-Path $EvidenceDir ("$attempt.stderr.log")
    $profilePath = Join-Path $EvidenceDir ("$attempt.profile_path.txt")
    $resultPath = Join-Path $EvidenceDir ("$attempt.result.txt")
    foreach ($path in @($stdout, $stderr, $profilePath, $resultPath)) {
        if (Test-Path -LiteralPath $path) { throw "Existing evidence is immutable: $path" }
    }
    $arguments = @('--resolution', '1280x720', '--fixed-fps', '60', '--write-movie', $avi, '--quit-after', '420')
    if ($attempt -eq 'SceneFlag') {
        $arguments += @('--scene', $scene)
    } else {
        $arguments += $scene
    }
    $environment = @{ APPDATA = $roaming; LOCALAPPDATA = $local; TEMP = $temp; TMP = $temp }
    $process = Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $work `
        -Environment $environment -RedirectStandardOutput $stdout -RedirectStandardError $stderr `
        -WindowStyle Hidden -Wait -PassThru
    $runRoot | Set-Content -LiteralPath $profilePath
    $completed = Select-String -LiteralPath $stdout -Pattern $marker -SimpleMatch -Quiet
    @(
        "attempt=$attempt"
        "exit_code=$($process.ExitCode)"
        "completed=$completed"
        "stdout=$stdout"
        "stderr=$stderr"
        "avi=$avi"
        "exe_sha256=$((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash)"
        "pack_sha256=$((Get-FileHash -LiteralPath $pack -Algorithm SHA256).Hash)"
    ) | Set-Content -LiteralPath $resultPath
    Get-Content -LiteralPath $resultPath
    if ($process.ExitCode -ne 0 -or -not $completed -or (Get-Item -LiteralPath $stderr).Length -ne 0) {
        continue
    }
    $mp4 = Join-Path $EvidenceDir ("$attempt.exe_escort_roundtrip_v1.mp4")
    $encodeLog = Join-Path $EvidenceDir ("$attempt.ffmpeg.log")
    $decodeLog = Join-Path $EvidenceDir ("$attempt.decode.log")
    $probeJson = Join-Path $EvidenceDir ("$attempt.ffprobe.json")
    foreach ($path in @($mp4, $encodeLog, $decodeLog, $probeJson)) {
        if (Test-Path -LiteralPath $path) { throw "Existing evidence is immutable: $path" }
    }
    & $Ffmpeg -hide_banner -loglevel error -i $avi -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -an -movflags +faststart $mp4 2>&1 | Set-Content -LiteralPath $encodeLog
    if ($LASTEXITCODE -ne 0) { throw "FFmpeg encode failed: $encodeLog" }
    & $Ffmpeg -hide_banner -loglevel error -i $mp4 -f null NUL 2>&1 | Set-Content -LiteralPath $decodeLog
    if ($LASTEXITCODE -ne 0) { throw "FFmpeg decode failed: $decodeLog" }
    & $Ffprobe -v error -select_streams v:0 -show_entries stream=codec_name,width,height,r_frame_rate,nb_frames,duration -of json $mp4 | Set-Content -LiteralPath $probeJson
    if ($LASTEXITCODE -ne 0) { throw "FFprobe failed: $probeJson" }
    "mp4_sha256=$((Get-FileHash -LiteralPath $mp4 -Algorithm SHA256).Hash)" | Add-Content -LiteralPath $resultPath
    Write-Output "EXE_SCENE_CAPTURE_SUCCESS $attempt $mp4"
    $success = $true
    break
}
if (-not $success) {
    throw "The V4 exported EXE did not run the packed capture scene. Inspect the retained logs in $EvidenceDir."
}
