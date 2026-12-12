$ErrorActionPreference = 'Stop'
$trialRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$projectRoot = (Resolve-Path (Join-Path $trialRoot '..\..\..\..')).Path
$godot = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe'

foreach ($variant in @('baseline', 'candidate')) {
    $scene = "res://docs/design/art_trials/bamboo_v89_farm_fork/capture_farm_fork_$variant.tscn"
    $out = Join-Path $trialRoot "$variant.stdout.log"
    $err = Join-Path $trialRoot "$variant.stderr.log"
    $args = @('--path', $projectRoot, '--resolution', '1280x720', $scene)
    $run = Start-Process -FilePath $godot -ArgumentList $args -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
    if ($run.ExitCode -ne 0) { throw "Farm fork $variant capture failed with exit $($run.ExitCode)" }
    Write-Output "$variant : exit $($run.ExitCode)"
}
