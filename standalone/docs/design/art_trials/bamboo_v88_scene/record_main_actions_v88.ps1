param(
    [ValidateSet('all', 'talk', 'engage', 'trail_clue', 'wild_forage', 'field_forage', 'wild_engage', 'hidden_cache')]
    [string]$Action = 'all',
    [string]$Godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe',
    [string]$Ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe'
)

$ErrorActionPreference = 'Stop'
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\..\..')).Path
$actions = @('talk', 'engage', 'trail_clue', 'wild_forage', 'field_forage', 'wild_engage', 'hidden_cache')
if ($Action -ne 'all') { $actions = @($Action) }

foreach ($id in $actions) {
    $scene = "res://docs/design/art_trials/bamboo_v88_scene/capture_main_${id}_v88.tscn"
    $avi = Join-Path $PSScriptRoot "main_${id}_v88.avi"
    $mp4 = Join-Path $PSScriptRoot "main_${id}_v88.mp4"
    $stdout = Join-Path $PSScriptRoot "main_${id}_v88.stdout.log"
    $stderr = Join-Path $PSScriptRoot "main_${id}_v88.stderr.log"
    & $Godot --path $project --resolution 1280x720 --fixed-fps 60 --write-movie $avi $scene 1> $stdout 2> $stderr
    if ($LASTEXITCODE -ne 0) { throw "Godot failed action $id ($LASTEXITCODE): $scene" }
    if ((Get-Item -LiteralPath $stderr).Length -ne 0) { throw "Godot emitted stderr for $id`: $stderr" }
    $pass = "V88 PACKED ACTION PASS $id "
    if (-not (Select-String -LiteralPath $stdout -SimpleMatch $pass -Quiet)) { throw "Pass marker absent for $id`: $stdout" }
    & $Ffmpeg -hide_banner -loglevel error -y -i $avi -c:v libx264 -crf 18 -preset medium -pix_fmt yuv420p -an -movflags +faststart $mp4
    if ($LASTEXITCODE -ne 0) { throw "MP4 encoding failed for $id`: $avi" }
    & $Ffmpeg -hide_banner -loglevel error -i $mp4 -f null NUL
    if ($LASTEXITCODE -ne 0) { throw "MP4 decode failed for $id`: $mp4" }
    Write-Output "PASS $id`: $mp4"
}
