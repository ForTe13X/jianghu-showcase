$ErrorActionPreference = 'Stop'
$trialRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$projectRoot = (Resolve-Path (Join-Path $trialRoot '..\..\..\..')).Path
$godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe'
$ffmpeg = 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe'
$scene = 'res://docs/design/art_trials/escort_roof_mask_v3/capture_escort_south_route_v3_gate_blend.tscn'
$avi = Join-Path $trialRoot 'escort_v3_gate_blend_south_route.avi'
$mp4 = Join-Path $trialRoot 'escort_v3_gate_blend_south_route.mp4'
$out = Join-Path $trialRoot 'escort_v3_gate_blend_south_route.stdout.log'
$err = Join-Path $trialRoot 'escort_v3_gate_blend_south_route.stderr.log'
$args = @('--path', $projectRoot, '--resolution', '1280x720', '--fixed-fps', '60', '--write-movie', $avi, $scene)
$capture = Start-Process -FilePath $godot -ArgumentList $args -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
if ($capture.ExitCode -ne 0) { throw "Godot gameplay capture failed with exit $($capture.ExitCode)" }
$convert = Start-Process -FilePath $ffmpeg -ArgumentList @('-hide_banner', '-loglevel', 'error', '-y', '-i', $avi, '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-crf', '18', '-preset', 'veryfast', '-movflags', '+faststart', $mp4) -WindowStyle Hidden -Wait -PassThru
if ($convert.ExitCode -ne 0) { throw "ffmpeg gameplay conversion failed with exit $($convert.ExitCode)" }
Write-Output $mp4
