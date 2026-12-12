param(
    [string]$Godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe',
    [string]$Ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe'
)

$ErrorActionPreference = 'Stop'
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..\..')).Path
$scene = 'res://docs/design/art_trials/journey_temple_blackwind_v1/capture_normal_roundtrip_v1.tscn'
$avi = Join-Path $PSScriptRoot 'normal_roundtrip_v1.avi'
$mp4 = Join-Path $PSScriptRoot 'normal_roundtrip_v1.mp4'
$out = Join-Path $PSScriptRoot 'normal_roundtrip_v1.stdout.log'
$err = Join-Path $PSScriptRoot 'normal_roundtrip_v1.stderr.log'

& $Godot --path $project --resolution 1280x720 --fixed-fps 60 --write-movie $avi $scene 1> $out 2> $err
if ($LASTEXITCODE -ne 0) { throw "Godot normal Main capture failed ($LASTEXITCODE): $scene" }
if ((Get-Item -LiteralPath $err).Length -ne 0) { throw "Godot emitted stderr: $err" }
& $Ffmpeg -hide_banner -loglevel error -y -i $avi -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -an -movflags +faststart $mp4
if ($LASTEXITCODE -ne 0) { throw "MP4 encoding failed: $avi" }
Write-Output "Normal Main capture: $mp4"
