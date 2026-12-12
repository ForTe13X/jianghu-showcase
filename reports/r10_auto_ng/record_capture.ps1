param(
    [Parameter(Mandatory = $true)]
    [string]$OutputPath,
    [Parameter(Mandatory = $true)]
    [string]$StopFile,
    [Parameter(Mandatory = $true)]
    [string]$LogPath
)

$ErrorActionPreference = "Stop"
$ffmpeg = (Get-Command ffmpeg).Source
$args = @(
    "-y",
    "-f", "gdigrab",
    "-draw_mouse", "1",
    "-framerate", "30",
    "-video_size", "1536x864",
    "-offset_x", "0",
    "-offset_y", "0",
    "-i", "desktop",
    "-c:v", "libx264",
    "-preset", "veryfast",
    "-crf", "20",
    "-pix_fmt", "yuv420p",
    $OutputPath
)

$start = New-Object System.Diagnostics.ProcessStartInfo
$start.FileName = $ffmpeg
$start.UseShellExecute = $false
$start.RedirectStandardInput = $true
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true
$start.Arguments = ($args | ForEach-Object {
    if ($_ -match '[\s"]') {
        '"' + ($_ -replace '"', '\"') + '"'
    } else {
        $_
    }
}) -join ' '

$process = New-Object System.Diagnostics.Process
$process.StartInfo = $start
[void]$process.Start()

$stdoutTask = $process.StandardOutput.ReadToEndAsync()
$stderrTask = $process.StandardError.ReadToEndAsync()

while (-not $process.HasExited -and -not (Test-Path -LiteralPath $StopFile)) {
    Start-Sleep -Milliseconds 250
}
if (-not $process.HasExited) {
    $process.StandardInput.WriteLine("q")
    $process.StandardInput.Flush()
    if (-not $process.WaitForExit(15000)) {
        $process.Kill($true)
        $process.WaitForExit()
    }
}

$stdout = $stdoutTask.GetAwaiter().GetResult()
$stderr = $stderrTask.GetAwaiter().GetResult()
$log = @(
    "exit_code=$($process.ExitCode)",
    "output=$OutputPath",
    "stop_file=$StopFile",
    "--- stdout ---",
    $stdout,
    "--- stderr ---",
    $stderr
) -join [Environment]::NewLine
[System.IO.File]::WriteAllText($LogPath, $log, [System.Text.UTF8Encoding]::new($false))
exit $process.ExitCode
