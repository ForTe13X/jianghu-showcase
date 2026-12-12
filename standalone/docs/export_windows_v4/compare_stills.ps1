param(
    [string]$Report = (Join-Path $PSScriptRoot 'still_comparison.csv')
)

$ErrorActionPreference = 'Stop'
$source = Join-Path $PSScriptRoot '..\design\art_trials\journey_escort_grave_v1'
$packed = Join-Path $PSScriptRoot 'in_game_stills'
$frames = @('forward_start', 'forward_mid', 'forward_end',
    'reverse_start', 'reverse_mid', 'reverse_end', 'return_world')
$rows = foreach ($frame in $frames) {
    $sourcePath = Join-Path $source "normal_${frame}_v1.png"
    $packedPath = Join-Path $packed "pck_escort_${frame}_v1.png"
    if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf) -or
        -not (Test-Path -LiteralPath $packedPath -PathType Leaf)) {
        throw "Missing still for $frame"
    }
    $sourceHash = (Get-FileHash -LiteralPath $sourcePath -Algorithm SHA256).Hash
    $packedHash = (Get-FileHash -LiteralPath $packedPath -Algorithm SHA256).Hash
    [PSCustomObject]@{
        Frame = $frame
        SourceSHA256 = $sourceHash
        PackedSHA256 = $packedHash
        ByteIdentical = ($sourceHash -eq $packedHash)
    }
}
if (@($rows | Where-Object { -not $_.ByteIdentical }).Count -ne 0) {
    throw 'At least one packed still differs from its source-project counterpart.'
}
if (Test-Path -LiteralPath $Report) {
    throw "Existing comparison report is immutable: $Report"
}
$rows | Export-Csv -LiteralPath $Report -NoTypeInformation
Write-Output "STILL_COMPARISON_PASS: $($rows.Count)/$($rows.Count) byte-identical; $Report"
