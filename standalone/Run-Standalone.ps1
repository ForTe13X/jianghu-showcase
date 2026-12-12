param(
    [switch]$Editor,
    [string]$Godot = (Join-Path $env:LOCALAPPDATA 'Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64.exe')
)

$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath $Godot -PathType Leaf)) {
    throw 'Godot 4.6.2 was not found. Pass -Godot with the installed executable path.'
}
$taskArguments = @('--path', $PSScriptRoot)
if ($Editor) { $taskArguments += '--editor' }
& $Godot @taskArguments
