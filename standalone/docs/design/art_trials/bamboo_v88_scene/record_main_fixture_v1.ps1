param(
    [string]$Godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe',
    [string]$Ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe'
)

$ErrorActionPreference = 'Stop'
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..\..')).Path
$scene = 'res://docs/design/art_trials/bamboo_v88_scene/capture_main_fixture_v1.tscn'
$avi = Join-Path $PSScriptRoot 'main_fixture_v1.avi'
$mp4 = Join-Path $PSScriptRoot 'main_fixture_v1.mp4'
$stdout = Join-Path $PSScriptRoot 'main_fixture_v1.stdout.log'
$stderr = Join-Path $PSScriptRoot 'main_fixture_v1.stderr.log'

& $Godot --path $project --resolution 1280x720 --fixed-fps 60 --write-movie $avi $scene 1> $stdout 2> $stderr
if ($LASTEXITCODE -ne 0) { throw "Godot Main-host capture failed ($LASTEXITCODE): $scene" }
if ((Get-Item -LiteralPath $stderr).Length -ne 0) { throw "Godot emitted stderr: $stderr" }
& $Ffmpeg -hide_banner -loglevel error -y -i $avi -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -an -movflags +faststart $mp4
if ($LASTEXITCODE -ne 0) { throw "MP4 encoding failed: $avi" }
Write-Output "Main-host MP4: $mp4"
