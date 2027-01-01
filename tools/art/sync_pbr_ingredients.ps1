<#
.SYNOPSIS
    Portable manifest-driven PBR KTX2 + curated prop sync with SHA-256 verification.

.DESCRIPTION
    Replaces legacy foreign-path syncing with a portable manifest-driven sync that
    auto-discovers a local portable PBR kit (`manifest.json` containing the 214 active
    world PBR `.ktx2` maps, 17 `shared_pbr/*.ktx2` dependencies, and 4 `props/*.glb`
    props) via:
      1. Explicit `-SourceDir` parameter
      2. `$env:JIANGHU_PBR_SOURCE` environment variable
      3. Local validation kit discovery (`E:\Jianghu\validation\*\v360\rust\assets\pbr\portable`)

    By default syncs into gitignored `rust\assets\pbr\` (`*.ktx2`, `shared_pbr\*.ktx2`,
    `props\*.glb`), which `ktx2_runtime.rs` resolves first as `NativeDisk` without
    creating untracked git files. Pass `-PortableSubdir` or `-DestDir` to target an
    alternate directory (e.g., `rust\assets\pbr\portable` or a scratch test dir).

    Use `-Verify` for a strictly read-only dry-run SHA-256 audit of source & destination.
#>
param(
    [string]$SourceDir = '',
    [string]$DestDir = '',
    [switch]$Verify,
    [switch]$RequireSynced,
    [switch]$PortableSubdir
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)

function Resolve-PortableSourceDir {
    param([string]$Explicit)

    $probeRoots = New-Object System.Collections.Generic.List[string]
    if (-not [string]::IsNullOrWhiteSpace($Explicit)) {
        $probeRoots.Add($Explicit)
    } elseif (-not [string]::IsNullOrWhiteSpace($env:JIANGHU_PBR_SOURCE)) {
        $probeRoots.Add($env:JIANGHU_PBR_SOURCE)
    } else {
        # Charter Law 10: never probe D:
        foreach ($drv in @('E:', 'H:')) {
            $valRoot = [System.IO.Path]::Combine("$drv\", 'Jianghu\validation')
            if ([System.IO.Directory]::Exists($valRoot)) {
                $kits = Get-ChildItem -LiteralPath $valRoot -Directory -ErrorAction SilentlyContinue |
                    Sort-Object -Property Name -Descending
                foreach ($kit in $kits) {
                    $probeRoots.Add($kit.FullName)
                }
            }
        }
    }

    foreach ($cand in $probeRoots) {
        foreach ($sub in @(
            $cand,
            (Join-Path $cand 'rust\assets\pbr\portable'),
            (Join-Path $cand 'v360\rust\assets\pbr\portable'),
            (Join-Path $cand 'pbr\portable'),
            (Join-Path $cand 'portable')
        )) {
            $man = Join-Path $sub 'manifest.json'
            if (Test-Path -LiteralPath $man -PathType Leaf) {
                return (Resolve-Path -LiteralPath $sub).Path
            }
        }
    }
    return $null
}

function Resolve-OffCTempDir {
    $sysDrive = if ($env:SystemDrive) { $env:SystemDrive.ToUpperInvariant() } else { 'C:' }
    foreach ($cand in @($env:JIANGHU_TEMP, $env:TEMP, $env:TMP)) {
        if ([string]::IsNullOrWhiteSpace($cand)) { continue }
        $root = [System.IO.Path]::GetPathRoot($cand)
        if ($root -match '^[A-Za-z]:[\\/]' -and $root.Substring(0, 2) -notin @($sysDrive, 'D:')) {
            if ((Split-Path -Leaf $cand) -eq 'jianghu') { return $cand }
            return (Join-Path $cand 'jianghu')
        }
    }
    return 'E:\tmp\jianghu'
}

# Windows PowerShell started from another host can inherit a module path
# without Get-FileHash. Use the same streaming SHA-256 operation in both hosts.
function Get-PortablePbrDigest {
    param([Parameter(Mandatory)][string]$LiteralPath)
    $stream = [System.IO.File]::OpenRead($LiteralPath)
    try {
        $algorithm = [System.Security.Cryptography.SHA256]::Create()
        try {
            return [BitConverter]::ToString($algorithm.ComputeHash($stream)).Replace('-', '').ToLowerInvariant()
        } finally {
            $algorithm.Dispose()
        }
    } finally {
        $stream.Dispose()
    }
}

$resolvedSource = Resolve-PortableSourceDir -Explicit $SourceDir
if (-not $resolvedSource) {
    Write-Error "Unable to locate portable PBR kit (manifest.json). Pass -SourceDir or set JIANGHU_PBR_SOURCE."
    exit 1
}

$manifestPath = Join-Path $resolvedSource 'manifest.json'
$rawManifest = Get-Content -LiteralPath $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json

# Flatten grouped manifest (73 material/asset groups -> 235 individual file entries)
$entries = New-Object System.Collections.Generic.List[object]
foreach ($item in $rawManifest) {
    if ($item -is [System.Array]) {
        foreach ($subItem in $item) {
            if ($null -ne $subItem -and $subItem.PSObject.Properties['path']) {
                $entries.Add($subItem)
            }
        }
    } elseif ($null -ne $item -and $item.PSObject.Properties['path']) {
        $entries.Add($item)
    }
}

if ($entries.Count -eq 0) {
    Write-Error "Portable PBR manifest is empty or unrecognized: $manifestPath"
    exit 1
}

if (-not [string]::IsNullOrWhiteSpace($DestDir)) {
    $dstRoot = $DestDir
} elseif ($PortableSubdir) {
    $dstRoot = Join-Path $repoRoot 'rust\assets\pbr\portable'
} else {
    $dstRoot = Join-Path $repoRoot 'rust\assets\pbr'
}

$sourceVerified = 0
$sourceFailed = New-Object System.Collections.Generic.List[string]
$pendingCopies = New-Object System.Collections.Generic.List[object]
$destUpToDate = 0
$destPending = 0
$destCopied = 0
$rootKtx2Count = 0
$sharedKtx2Count = 0
$propsGlbCount = 0
[Int64]$totalBytes = 0

foreach ($ent in $entries) {
    $relPosix = ([string]$ent.path).Replace('\', '/')
    if ($relPosix.Contains('..') -or [System.IO.Path]::IsPathRooted($relPosix)) {
        $sourceFailed.Add("unsafe manifest path: $relPosix")
        continue
    }
    $relWin = $relPosix.Replace('/', '\')
    $srcPath = Join-Path $resolvedSource $relWin
    $dstPath = Join-Path $dstRoot $relWin
    $expectedSize = [Int64]$ent.size
    $expectedSha = ([string]$ent.sha256).ToLowerInvariant()

    if ($relPosix.StartsWith('shared_pbr/')) {
        $sharedKtx2Count++
    } elseif ($relPosix.StartsWith('props/')) {
        $propsGlbCount++
    } elseif ($relPosix.EndsWith('.ktx2')) {
        $rootKtx2Count++
    }

    if (-not (Test-Path -LiteralPath $srcPath -PathType Leaf)) {
        $sourceFailed.Add("missing source: $relPosix")
        continue
    }
    $srcItem = Get-Item -LiteralPath $srcPath
    if ($srcItem.Length -ne $expectedSize) {
        $sourceFailed.Add("size mismatch on source ${relPosix}: $($srcItem.Length) != $expectedSize")
        continue
    }
    $srcSha = Get-PortablePbrDigest -LiteralPath $srcPath
    if ($srcSha -ne $expectedSha) {
        $sourceFailed.Add("sha256 mismatch on source ${relPosix}")
        continue
    }
    $sourceVerified++
    $totalBytes += $expectedSize

    $dstMatches = $false
    if (Test-Path -LiteralPath $dstPath -PathType Leaf) {
        $dstItem = Get-Item -LiteralPath $dstPath
        if ($dstItem.Length -eq $expectedSize) {
            $dstSha = Get-PortablePbrDigest -LiteralPath $dstPath
            if ($dstSha -eq $expectedSha) {
                $dstMatches = $true
            }
        }
    }

    if ($dstMatches) {
        $destUpToDate++
        continue
    }

    if ($Verify) {
        $destPending++
        continue
    }

    $pendingCopies.Add([pscustomobject]@{
        Source = $srcPath
        Destination = $dstPath
        Digest = $expectedSha
    })
}

if ($sourceFailed.Count -gt 0) {
    foreach ($err in $sourceFailed) {
        Write-Error "[sync_pbr] $err"
    }
    exit 1
}

$totalMb = [Math]::Round($totalBytes / 1MB, 2)
if ($Verify) {
    $status = if ($RequireSynced -and $destPending -gt 0) { 'FAIL' } else { 'PASS' }
    Write-Host ("[sync_pbr] VERIFY {0} | source={1} | manifest={2}/{3} SHA-256 OK ({4} world .ktx2 + {5} shared_pbr .ktx2 + {6} props .glb, {7:N2} MiB) | dest={8} (synced={9}/{3}, pending={10})" -f `
        $status, $resolvedSource, $sourceVerified, $entries.Count, $rootKtx2Count, $sharedKtx2Count, $propsGlbCount, $totalMb, $dstRoot, $destUpToDate, $destPending)
    if ($RequireSynced -and $destPending -gt 0) {
        Write-Error "[sync_pbr] -RequireSynced failed: $destPending file(s) not yet synced to $dstRoot"
        exit 1
    }
    exit 0
}

# A bad file late in the manifest must not publish the valid prefix of a kit.
foreach ($copy in $pendingCopies) {
    $parent = Split-Path -Parent $copy.Destination
    if (-not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    Copy-Item -LiteralPath $copy.Source -Destination $copy.Destination -Force
    if ((Get-PortablePbrDigest -LiteralPath $copy.Destination) -ne $copy.Digest) {
        throw "post-copy sha256 mismatch on dest $($copy.Destination)"
    }
    $destCopied++
}

$receiptDir = Resolve-OffCTempDir
New-Item -ItemType Directory -Path $receiptDir -Force | Out-Null
$receiptPath = Join-Path $receiptDir 'pbr_sync_receipt.json'
$receipt = [ordered]@{
    schema_version = 1
    source_dir     = $resolvedSource
    dest_dir       = $dstRoot
    total_entries  = $entries.Count
    world_ktx2     = $rootKtx2Count
    shared_pbr     = $sharedKtx2Count
    props_glb      = $propsGlbCount
    copied         = $destCopied
    up_to_date     = $destUpToDate
    total_bytes    = $totalBytes
    sha256_ok      = $sourceVerified
}
$receipt | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $receiptPath -Encoding UTF8

Write-Host ("[sync_pbr] SYNC PASS | source={0} -> dest={1} | {2}/{3} SHA-256 OK (copied={4}, unchanged={5}; {6} world .ktx2 + {7} shared_pbr .ktx2 + {8} props .glb, {9:N2} MiB) | receipt={10}" -f `
    $resolvedSource, $dstRoot, $sourceVerified, $entries.Count, $destCopied, $destUpToDate, $rootKtx2Count, $sharedKtx2Count, $propsGlbCount, $totalMb, $receiptPath)
exit 0
