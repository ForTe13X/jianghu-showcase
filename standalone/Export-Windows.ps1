param(
    [string]$Godot = (Join-Path $env:LOCALAPPDATA 'Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe')
)

$ErrorActionPreference = 'Stop'
$template = Join-Path $env:APPDATA 'Godot\export_templates\4.6.2.stable\windows_release_x86_64.exe'
if (-not (Test-Path -LiteralPath $Godot -PathType Leaf)) {
    throw 'Godot 4.6.2 console editor was not found. Pass -Godot with its installed path.'
}
if (-not (Test-Path -LiteralPath $template -PathType Leaf)) {
    throw 'Matching Godot 4.6.2 Windows x86_64 export template is missing. Install the official templates in Godot first.'
}
$version = (& $Godot --version).Trim()
if ($LASTEXITCODE -ne 0 -or -not $version.StartsWith('4.6.2.stable.')) {
    throw "Expected Godot 4.6.2 stable; found $version"
}

$output = Join-Path $PSScriptRoot 'build\windows'
New-Item -ItemType Directory -Force -Path $output | Out-Null
$binary = Join-Path $output 'Jianghu.exe'
$pack = Join-Path $output 'Jianghu.pck'
$log = Join-Path $output 'export.log'
$previousErrorAction = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
try {
    & $Godot --headless --path $PSScriptRoot --export-release 'Windows Desktop' $binary *> $log
    $exportExit = $LASTEXITCODE
} finally {
    $ErrorActionPreference = $previousErrorAction
}
if ($exportExit -ne 0 -or -not (Test-Path -LiteralPath $binary -PathType Leaf) -or -not (Test-Path -LiteralPath $pack -PathType Leaf)) {
    Get-Content -LiteralPath $log -Tail 80
    throw "Windows export failed; inspect $log"
}

foreach ($file in @($binary, $pack)) {
    $item = Get-Item -LiteralPath $file
    $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
    Write-Output "$($item.FullName) ($($item.Length) bytes; SHA256 $hash)"
}
Write-Output "Export log: $log"
