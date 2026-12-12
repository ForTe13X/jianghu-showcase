param(
    [ValidateSet('Format','Verify','Build','Bench','Play','Showcase','ShowcaseCrowd','ShowcaseLife','ShowcaseQinggong','ShowcaseCitadel','CleanStale','DiskAudit')][string]$Action = 'Build',
    [UInt64]$Seed = 42,
    [int]$Population = 100000,
    [int]$VisibleCrowd = 1600,
    [int]$RecordFps = 30,
    [string]$RecordVideo = '',
    [string]$FramesDir = '',
    [string]$ContactSheet = '',
    [string]$Adapter = '',
    [switch]$Release,
    [switch]$Offline,
    [switch]$Online,
    [int]$MaxAgeDays = 7,
    [switch]$IncludeIncremental,
    [switch]$IncludeStray,
    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$rustRoot = Join-Path $repoRoot 'rust'

if (-not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = Join-Path $rustRoot 'target'
}

function Format-Bytes([Int64]$Bytes) {
    if ($Bytes -ge 1GB) { return '{0:N2} GB' -f ($Bytes / 1GB) }
    if ($Bytes -ge 1MB) { return '{0:N1} MB' -f ($Bytes / 1MB) }
    if ($Bytes -ge 1KB) { return '{0:N1} KB' -f ($Bytes / 1KB) }
    return "$Bytes B"
}

function Get-DirSize([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return [Int64]0 }
    $sum = (Get-ChildItem -LiteralPath $Path -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
    if ($null -eq $sum) { return [Int64]0 }
    return [Int64]$sum
}

if ($Action -in @('CleanStale', 'DiskAudit')) {
    $cutoff = (Get-Date).AddDays(-$MaxAgeDays)
    Write-Host "=== Jianghu Storage Audit (cutoff: $($cutoff.ToString('yyyy-MM-dd HH:mm')), MaxAgeDays=$MaxAgeDays, DryRun=$DryRun) ==="

    $candidates = @(
        @{ Label = 'reports\raw intermediate captures'; Path = (Join-Path $repoRoot 'reports\raw'); PruneFiles = $true },
        @{ Label = 'scratchpad temp probe dir'; Path = (Join-Path $repoRoot 'scratchpad'); PruneFiles = $true },
        @{ Label = 'rust\target\tmp'; Path = (Join-Path $env:CARGO_TARGET_DIR 'tmp'); PruneFiles = $true }
    )
    if ($IncludeIncremental) {
        $candidates += @{ Label = 'rust\target\debug\incremental'; Path = (Join-Path $env:CARGO_TARGET_DIR 'debug\incremental'); PruneFiles = $true }
        $candidates += @{ Label = 'rust\target\release\incremental'; Path = (Join-Path $env:CARGO_TARGET_DIR 'release\incremental'); PruneFiles = $true }
    }

    [Int64]$reclaimed = 0
    foreach ($entry in $candidates) {
        $p = $entry.Path
        $total = Get-DirSize $p
        Write-Host ("  [cache] {0,-36} {1,10}  ({2})" -f $entry.Label, (Format-Bytes $total), $p)
        if ($Action -eq 'CleanStale' -and $entry.PruneFiles -and (Test-Path -LiteralPath $p)) {
            $staleFiles = Get-ChildItem -LiteralPath $p -Recurse -File -Force -ErrorAction SilentlyContinue |
                Where-Object { $MaxAgeDays -le 0 -or $_.LastWriteTime -lt $cutoff }
            foreach ($f in $staleFiles) {
                $reclaimed += $f.Length
                if (-not $DryRun) {
                    Remove-Item -LiteralPath $f.FullName -Force -ErrorAction SilentlyContinue
                }
            }
            if (-not $DryRun) {
                Get-ChildItem -LiteralPath $p -Recurse -Directory -Force -ErrorAction SilentlyContinue |
                    Sort-Object { $_.FullName.Length } -Descending |
                    Where-Object { -not (Get-ChildItem -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue) } |
                    Remove-Item -Force -ErrorAction SilentlyContinue
            }
        }
    }

    $reviewPaths = @(
        @{ Label = 'rust\target (active Rust artifacts)'; Path = $env:CARGO_TARGET_DIR },
        @{ Label = 'docs\phase0 zip archives'; Path = (Join-Path $repoRoot 'docs\phase0') }
    )
    foreach ($rp in $reviewPaths) {
        if (Test-Path -LiteralPath $rp.Path) {
            Write-Host ("  [review] {0,-35} {1,10}  ({2})" -f $rp.Label, (Format-Bytes (Get-DirSize $rp.Path)), $rp.Path)
        }
    }
    $strayTmps = Get-ChildItem -LiteralPath $repoRoot -Filter 'tmp_probe_*' -Recurse -Depth 2 -File -ErrorAction SilentlyContinue
    foreach ($st in $strayTmps) {
        Write-Host ("  [stray]  {0} ({1})" -f $st.FullName, (Format-Bytes $st.Length))
        if ($Action -eq 'CleanStale' -and $IncludeStray -and ($MaxAgeDays -le 0 -or $st.LastWriteTime -lt $cutoff)) {
            $reclaimed += $st.Length
            if (-not $DryRun) {
                Remove-Item -LiteralPath $st.FullName -Force -ErrorAction SilentlyContinue
            }
        }
    }

    if ($Action -eq 'CleanStale') {
        $verb = if ($DryRun) { 'Would reclaim' } else { 'Reclaimed' }
        Write-Host "$verb $(Format-Bytes $reclaimed)."
    }
    exit 0
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -and $env:USERPROFILE) {
    $userCargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    if (Test-Path -LiteralPath (Join-Path $userCargoBin 'cargo.exe')) {
        $env:PATH = "$userCargoBin;$env:PATH"
    }
}
$cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargoCmd) {
    throw 'cargo was not found on PATH or under %USERPROFILE%\.cargo\bin. Install Rust via https://rustup.rs/.'
}
$cargoExe = $cargoCmd.Source
$ffmpegCmd = Get-Command ffmpeg -ErrorAction SilentlyContinue
$ffmpegExe = if ($ffmpegCmd) { $ffmpegCmd.Source } else { '' }

if ($Adapter) { $env:WGPU_ADAPTER_NAME = $Adapter }

function Invoke-Cargo([string[]]$CargoArgs) {
    $all = [System.Collections.Generic.List[string]]::new()
    foreach ($a in $CargoArgs) {
        if ($null -ne $a -and $a -ne '') { [void]$all.Add($a) }
    }
    & $cargoExe $all
    if ($LASTEXITCODE -ne 0) { throw "cargo $($all[0]) failed with exit code $LASTEXITCODE" }
}

$optRel = if ($Release) { '--release' } else { '' }
$optOff = if ($Offline -and -not $Online) { '--offline' } else { '' }

Push-Location $rustRoot
try {
    Write-Host "[bevy_dev] CARGO=$cargoExe | TARGET=$env:CARGO_TARGET_DIR"
    switch ($Action) {
        'Format' {
            Invoke-Cargo @('fmt', '--all')
        }
        'Build' {
            Invoke-Cargo @('build', '--workspace', $optRel, $optOff)
        }
        'Verify' {
            Invoke-Cargo @('fmt', '--all', '--check')
            Invoke-Cargo @('test', '--workspace', $optRel, $optOff)
            Invoke-Cargo @('clippy', '--workspace', '--all-targets', $optOff, '--', '-D', 'warnings')
        }
        'Bench' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180')
        }
        'Play' {
            Invoke-Cargo @('run', $optRel, $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population")
        }
        'Showcase' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m1_showcase.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\showcase_contact_sheet.jpg' }
            foreach ($d in @((Split-Path -Parent $mp4), $fdir, (Split-Path -Parent $sheet))) {
                if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
            }
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            if ($ffmpegExe -and (Test-Path -LiteralPath (Join-Path $fdir 'key_00.png'))) {
                $pattern = Join-Path $fdir 'key_%02d.png'
                & $ffmpegExe -hide_banner -loglevel error -y -i $pattern -vf "scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418" -q:v 2 $sheet
                if ($LASTEXITCODE -ne 0) { throw "ffmpeg contact sheet failed with exit code $LASTEXITCODE" }
                Write-Host "[bevy_dev] Contact sheet written: $sheet"
            }
        }
        'ShowcaseCrowd' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m1_crowd_lod.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\crowd_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\crowd_lod_contact_sheet.jpg' }
            foreach ($d in @((Split-Path -Parent $mp4), $fdir, (Split-Path -Parent $sheet))) {
                if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
            }
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--visible-crowd', "$VisibleCrowd", '--crowd-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            if ($ffmpegExe -and (Test-Path -LiteralPath (Join-Path $fdir 'crowd_00.png'))) {
                $pattern = Join-Path $fdir 'crowd_%02d.png'
                & $ffmpegExe -hide_banner -loglevel error -y -i $pattern -vf "scale=640:360,tile=2x2:padding=4:margin=4:color=0x101418" -q:v 2 $sheet
                if ($LASTEXITCODE -ne 0) { throw "ffmpeg crowd contact sheet failed with exit code $LASTEXITCODE" }
                Write-Host "[bevy_dev] Crowd contact sheet written: $sheet"
            }
        }
        'ShowcaseLife' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_week_life.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\life_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\week_life_contact_sheet.jpg' }
            foreach ($d in @((Split-Path -Parent $mp4), $fdir, (Split-Path -Parent $sheet))) {
                if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
            }
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--life-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            if ($ffmpegExe -and (Test-Path -LiteralPath (Join-Path $fdir 'life_00.png'))) {
                $pattern = Join-Path $fdir 'life_%02d.png'
                & $ffmpegExe -hide_banner -loglevel error -y -i $pattern -vf "scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418" -q:v 2 $sheet
                if ($LASTEXITCODE -ne 0) { throw "ffmpeg life contact sheet failed with exit code $LASTEXITCODE" }
                Write-Host "[bevy_dev] Week-life contact sheet written: $sheet"
            }
        }
        'ShowcaseQinggong' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_qinggong_world.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\qinggong_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\qinggong_contact_sheet.jpg' }
            foreach ($d in @((Split-Path -Parent $mp4), $fdir, (Split-Path -Parent $sheet))) {
                if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
            }
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--qinggong-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            if ($ffmpegExe -and (Test-Path -LiteralPath (Join-Path $fdir 'qg_00.png'))) {
                $pattern = Join-Path $fdir 'qg_%02d.png'
                & $ffmpegExe -hide_banner -loglevel error -y -i $pattern -vf "scale=480:270,tile=4x3:padding=4:margin=4:color=0x101418" -q:v 2 $sheet
                if ($LASTEXITCODE -ne 0) { throw "ffmpeg qinggong contact sheet failed with exit code $LASTEXITCODE" }
                Write-Host "[bevy_dev] Qinggong & Menpai contact sheet written: $sheet"
            }
        }
        'ShowcaseCitadel' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_menpai_citadel.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\citadel_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\citadel_contact_sheet.jpg' }
            foreach ($d in @((Split-Path -Parent $mp4), $fdir, (Split-Path -Parent $sheet))) {
                if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
            }
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--citadel-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            if ($ffmpegExe -and (Test-Path -LiteralPath (Join-Path $fdir 'mc_00.png'))) {
                $pattern = Join-Path $fdir 'mc_%02d.png'
                & $ffmpegExe -hide_banner -loglevel error -y -i $pattern -vf "scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418" -q:v 2 $sheet
                if ($LASTEXITCODE -ne 0) { throw "ffmpeg citadel contact sheet failed with exit code $LASTEXITCODE" }
                Write-Host "[bevy_dev] Menpai & Citadel contact sheet written: $sheet"
            }
        }
    }
} finally {
    Pop-Location
}
