param(
    [ValidateSet('full', 'north', 'gate', 'west', 'east')]
    [string[]] $Views = @('full', 'north', 'gate', 'west', 'east')
)

$ErrorActionPreference = 'Stop'
$trialRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$projectRoot = (Resolve-Path (Join-Path $trialRoot '..\..\..\..')).Path
$captureRoot = Join-Path $trialRoot 'native_capture'
$godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe'
$ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe'
New-Item -ItemType Directory -Force -Path $captureRoot | Out-Null

$importOut = Join-Path $captureRoot 'import.stdout.log'
$importErr = Join-Path $captureRoot 'import.stderr.log'
$import = Start-Process -FilePath $godot -ArgumentList @('--headless', '--path', $projectRoot, '--import') -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $importOut -RedirectStandardError $importErr
if ($import.ExitCode -ne 0) { throw "Godot import failed with exit $($import.ExitCode)" }

foreach ($view in $Views) {
    $scene = "res://docs/design/art_trials/escort_roof_mask_v2/capture_escort_whole_v2_$view.tscn"
    $avi = Join-Path $captureRoot "escort_whole_v2_$view.avi"
    $png = Join-Path $trialRoot "escort_whole_v2_$view.png"
    $out = Join-Path $captureRoot "$view.stdout.log"
    $err = Join-Path $captureRoot "$view.stderr.log"
    $args = @('--path', $projectRoot, '--resolution', '1280x720', '--fixed-fps', '60', '--write-movie', $avi, $scene)
    $capture = Start-Process -FilePath $godot -ArgumentList $args -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
    if ($capture.ExitCode -ne 0) { throw "Godot $view capture failed with exit $($capture.ExitCode)" }
    $extract = Start-Process -FilePath $ffmpeg -ArgumentList @('-hide_banner', '-loglevel', 'error', '-y', '-ss', '0.0667', '-i', $avi, '-frames:v', '1', $png) -WindowStyle Hidden -Wait -PassThru
    if ($extract.ExitCode -ne 0) { throw "ffmpeg $view extraction failed with exit $($extract.ExitCode)" }
    Write-Output "$view : $png"
}
