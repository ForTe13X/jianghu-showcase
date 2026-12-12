param(
    [string]$Godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe',
    [string]$Ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe'
)

$ErrorActionPreference = 'Stop'
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..\..')).Path
$names = @(
    'baseline_mid',
    'candidate_start',
    'candidate_mid',
    'candidate_end',
    'candidate_reverse',
    'redacted'
)

foreach ($name in $names) {
    $scene = "res://docs/design/art_trials/journey_temple_blackwind_v1/preview_${name}_v1.tscn"
    $avi = Join-Path $PSScriptRoot "preview_${name}_v1.avi"
    $out = Join-Path $PSScriptRoot "preview_${name}_v1.stdout.log"
    $err = Join-Path $PSScriptRoot "preview_${name}_v1.stderr.log"
    & $Godot --path $project --resolution 1280x720 --fixed-fps 60 --write-movie $avi $scene 1> $out 2> $err
    if ($LASTEXITCODE -ne 0) { throw "Godot capture failed ($LASTEXITCODE): $scene" }
    if ((Get-Item -LiteralPath $err).Length -ne 0) { throw "Godot emitted stderr: $err" }
    & $Ffmpeg -hide_banner -loglevel error -y -ss 0.0667 -i $avi -frames:v 1 (Join-Path $PSScriptRoot "${name}_v1.png")
    if ($LASTEXITCODE -ne 0) { throw "Frame extraction failed: $avi" }
    Write-Output "Captured $name"
}
