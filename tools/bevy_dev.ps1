param(
    [ValidateSet('Format','Verify','Build','Bench','BenchM38','BenchM46','ExamM49','PlaytestM50','DomainAuditM53','AnthroCriticM67','CityArchCriticM68','CombatCriticM80','GapAuditM97','ZeroClipAuditM99','AssetPbrM107','PlaytestHuman','CriticM53','Play','PlayArchViz','Showcase','ShowcaseCrowd','ShowcaseLife','ShowcaseQinggong','ShowcaseCitadel','ShowcaseRealism','ShowcaseUltra','ShowcaseLiving','ShowcaseFidelity','ShowcaseDungeon','ShowcaseM35','ShowcaseM36','ShowcaseM37','ShowcaseM38','ShowcaseM39','ShowcaseM40','ShowcaseM41','ShowcaseM42','ShowcaseM43','ShowcaseM44','ShowcaseM45','ShowcaseM47','ShowcaseM48','ShowcaseM49','ShowcaseM51','ShowcaseM52','ShowcaseM55','ShowcaseM58','ShowcaseM61','ShowcaseM64','ShowcaseM66','ShowcaseM68','ShowcaseM69','ShowcaseM70','ShowcaseM71','ShowcaseM72','ShowcaseM73','ShowcaseM74','ShowcaseM75','ShowcaseM76','ShowcaseM77','ShowcaseM78','ShowcaseM79','ShowcaseM80','ShowcaseM81','ShowcaseM82','ShowcaseM83','ShowcaseM84','ShowcaseM85','ShowcaseM86','ShowcaseM87','ShowcaseM88','ShowcaseM89','ShowcaseM90','ShowcaseM91','ShowcaseM92','ShowcaseM93','ShowcaseM94','ShowcaseM95','ShowcaseM96','ShowcaseM97','WorldMapShot','CleanStale','DiskAudit')][string]$Action = 'Build',
    [UInt64]$Seed = 42,
    [int]$Population = 100000,
    [int]$VisibleCrowd = 1600,
    [int]$RecordFps = 30,
    [int]$Width = 1920,
    [int]$Height = 1080,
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
$pythonCmd = Get-Command python -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
$pythonExe = if ($pythonCmd) { $pythonCmd.Source } else { '' }

if ($Adapter) { $env:WGPU_ADAPTER_NAME = $Adapter }

function Invoke-Cargo([string[]]$CargoArgs) {
    $all = [System.Collections.Generic.List[string]]::new()
    foreach ($a in $CargoArgs) {
        if ($null -ne $a -and $a -ne '') { [void]$all.Add($a) }
    }
    & $cargoExe $all
    if ($LASTEXITCODE -ne 0) { throw "cargo $($all[0]) failed with exit code $LASTEXITCODE" }
}

function Invoke-QaShowcase {
    param(
        [string]$DefaultMp4,
        [string]$DefaultFrames,
        [string]$DefaultSheet,
        [string]$AnnSheet,
        [string]$QaMd,
        [string]$BaseFrames,
        [string]$Flag,
        [string]$FramePrefix,
        [string]$Label,
        [switch]$PassResolution
    )
    $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot $DefaultMp4 }
    $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot $DefaultFrames }
    $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot $DefaultSheet }
    $annPath = Join-Path $repoRoot $AnnSheet
    $qaPath = Join-Path $repoRoot $QaMd
    $trackLog = Join-Path $fdir 'track_log.jsonl'
    $baseDir = Join-Path $repoRoot $BaseFrames
    foreach ($d in @((Split-Path -Parent $mp4), $fdir, (Split-Path -Parent $sheet))) {
        if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
    }
    $args = @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", $Flag)
    if ($PassResolution) { $args += @('--width', "$Width", '--height', "$Height") }
    $args += @('--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
    Invoke-Cargo $args
    if ($ffmpegExe -and (Test-Path -LiteralPath (Join-Path $fdir "${FramePrefix}_00.png"))) {
        $pattern = Join-Path $fdir "${FramePrefix}_%02d.png"
        & $ffmpegExe -hide_banner -loglevel error -y -i $pattern -vf "scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418" -q:v 2 $sheet
        if ($LASTEXITCODE -ne 0) { throw "ffmpeg contact sheet failed with exit code $LASTEXITCODE" }
        Write-Host "[bevy_dev] $Label contact sheet written: $sheet"
    }
    $qaScript = Join-Path $repoRoot 'tools\frame_review_qa.py'
    if ($pythonExe -and (Test-Path -LiteralPath $qaScript)) {
        $qaArgs = @($qaScript, '--frames-dir', $fdir, '--pattern', "${FramePrefix}_*.png", '--track-log', $trackLog, '--out-md', $qaPath, '--out-sheet', $annPath)
        if ($BaseFrames -and (Test-Path -LiteralPath $baseDir)) { $qaArgs += @('--baseline-dir', $baseDir) }
        & $pythonExe @qaArgs
        if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
        Write-Host "[bevy_dev] $Label QA report written: $qaPath"
    }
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
        'BenchM38' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m38-frontier')
        }
        'BenchM46' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m46-perf')
        }
        'ExamM49' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m49-exam')
        }
        'PlaytestM50' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m50-playtest')
        }
        'DomainAuditM53' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m53-domain-audit')
        }
        'AnthroCriticM67' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m67-anthro-critic')
        }
        'CityArchCriticM68' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m68-city-arch-critic')
        }
        'CombatCriticM80' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m80-combat-critic')
        }
        'CriticM53' {
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m52_frames' }
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $outMd = Join-Path $repoRoot 'reports\bevy_showcase\M53_SOTA_VISUAL_CRITIC_BASELINE.md'
            $outJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m53_critic_baseline.json'
            if (-not $pythonExe) { throw 'python was not found on PATH.' }
            & $pythonExe (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm52_*.png' --track-log $trackLog --out-md $outMd --out-json $outJson --label 'M52 Baseline'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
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
        'ShowcaseRealism' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_realism_geology.mp4' -DefaultFrames 'reports\raw\bevy_showcase\realism_frames' -DefaultSheet 'reports\bevy_showcase\realism_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\realism_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\LIFETIME_REVIEW_QA.md' -BaseFrames 'reports\raw\bevy_showcase\citadel_frames' -Flag '--realism-showcase' -FramePrefix 'geo' -Label 'Realism & Geology'
        }
        'ShowcaseUltra' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_peak_fortress_ultra.mp4' -DefaultFrames 'reports\raw\bevy_showcase\ultra_frames' -DefaultSheet 'reports\bevy_showcase\peak_fortress_ultra_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\peak_fortress_ultra_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\PEAK_FORTRESS_ULTRA_QA.md' -BaseFrames 'reports\raw\bevy_showcase\realism_frames' -Flag '--peak-fortress-showcase' -FramePrefix 'ultra' -Label 'Peak Fortress Ultra 1080p' -PassResolution
        }
        'ShowcaseLiving' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_suzhou_living_world.mp4' -DefaultFrames 'reports\raw\bevy_showcase\living_frames' -DefaultSheet 'reports\bevy_showcase\suzhou_living_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\suzhou_living_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\SUZHOU_LIVING_QA.md' -BaseFrames 'reports\raw\bevy_showcase\ultra_frames' -Flag '--suzhou-living-showcase' -FramePrefix 'living' -Label 'Suzhou Living World 1080p' -PassResolution
        }
        'ShowcaseFidelity' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m33_high_fidelity.mp4' -DefaultFrames 'reports\raw\bevy_showcase\fidelity_frames' -DefaultSheet 'reports\bevy_showcase\fidelity_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\fidelity_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\HIGH_FIDELITY_QA.md' -BaseFrames 'reports\raw\bevy_showcase\living_frames' -Flag '--fidelity-showcase' -FramePrefix 'fid' -Label 'M33 High Fidelity 1080p' -PassResolution
        }
        'ShowcaseDungeon' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m34_dungeon_crawl.mp4' -DefaultFrames 'reports\raw\bevy_showcase\dungeon_frames' -DefaultSheet 'reports\bevy_showcase\dungeon_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\dungeon_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\DUNGEON_CRAWL_QA.md' -BaseFrames 'reports\raw\bevy_showcase\fidelity_frames' -Flag '--dungeon-showcase' -FramePrefix 'dung' -Label 'M34 Dungeon Crawl 1080p' -PassResolution
        }
        'ShowcaseM35' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m35_continuous_odyssey.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m35_frames' -DefaultSheet 'reports\bevy_showcase\m35_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m35_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M35_CONTINUOUS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\dungeon_frames' -Flag '--continuous-showcase' -FramePrefix 'm35' -Label 'M35 Continuous Odyssey 1080p' -PassResolution
        }
        'ShowcaseM36' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m36_open_road_odyssey.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m36_frames' -DefaultSheet 'reports\bevy_showcase\m36_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m36_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M36_OPEN_ROAD_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m35_frames' -Flag '--openroad-showcase' -FramePrefix 'road' -Label 'M36 Open-Road Odyssey 1080p' -PassResolution
        }
        'ShowcaseM37' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m37_world_engine.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m37_frames' -DefaultSheet 'reports\bevy_showcase\m37_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m37_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M37_WORLD_ENGINE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m36_frames' -Flag '--world-engine-showcase' -FramePrefix 'eng' -Label 'M37 World Engine 1080p' -PassResolution
        }
        'ShowcaseM38' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m38_continent_characters.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m38_frames' -DefaultSheet 'reports\bevy_showcase\m38_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m38_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M38_CONTINENT_CHARACTERS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m37_frames' -Flag '--m38-showcase' -FramePrefix 'm38' -Label 'M38 Continent & Characters 1080p' -PassResolution
        }
        'ShowcaseM39' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m39_living_gastronomy.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m39_frames' -DefaultSheet 'reports\bevy_showcase\m39_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m39_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M39_LIVING_GASTRONOMY_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m38_frames' -Flag '--m39-showcase' -FramePrefix 'm39' -Label 'M39 Living Gastronomy 1080p' -PassResolution
        }
        'ShowcaseM40' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m40_unified_surveys.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m40_frames' -DefaultSheet 'reports\bevy_showcase\m40_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m40_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M40_UNIFIED_SURVEYS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m39_frames' -Flag '--m40-showcase' -FramePrefix 'm40' -Label 'M40 Unified Surveys 1080p' -PassResolution
        }
        'ShowcaseM41' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m41_culinary_biopic.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m41_frames' -DefaultSheet 'reports\bevy_showcase\m41_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m41_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M41_CULINARY_BIOPIC_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m40_frames' -Flag '--m41-showcase' -FramePrefix 'm41' -Label 'M41 Culinary Biopic 1080p' -PassResolution
        }
        'ShowcaseM42' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m42_multicohort_qa.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m42_frames' -DefaultSheet 'reports\bevy_showcase\m42_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m42_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M42_MULTICOHORT_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m41_frames' -Flag '--m42-multicohort-qa' -FramePrefix 'm42' -Label 'M42 Multi-Cohort QA 1080p' -PassResolution
        }
        'ShowcaseM43' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m43_mmorpg_hud.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m43_frames' -DefaultSheet 'reports\bevy_showcase\m43_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m43_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M43_MMORPG_HUD_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m42_frames' -Flag '--m43-hud-showcase' -FramePrefix 'm43' -Label 'M43 MMORPG HUD 1080p' -PassResolution
        }
        'ShowcaseM44' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m44_asset_refinement.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m44_frames' -DefaultSheet 'reports\bevy_showcase\m44_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m44_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M44_ASSET_REFINEMENT_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m42_frames' -Flag '--m44-asset-refinement' -FramePrefix 'm44' -Label 'M44 Asset Refinement 1080p' -PassResolution
        }
        'ShowcaseM45' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m45_autonomous_living.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m45_frames' -DefaultSheet 'reports\bevy_showcase\m45_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m45_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M45_AUTONOMOUS_LIVING_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m44_frames' -Flag '--m45-autonomous-living' -FramePrefix 'm45' -Label 'M45 Autonomous Living 1080p' -PassResolution
        }
        'ShowcaseM47' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m47_guofeng_couture.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m47_frames' -DefaultSheet 'reports\bevy_showcase\m47_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m47_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M47_GUOFENG_COUTURE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m45_frames' -Flag '--m47-guofeng-couture' -FramePrefix 'm47' -Label 'M47 Guofeng Couture 1080p' -PassResolution
        }
        'ShowcaseM48' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m48_ontology_pipeline.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m48_frames' -DefaultSheet 'reports\bevy_showcase\m48_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m48_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M48_ONTOLOGY_PIPELINE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m47_frames' -Flag '--m48-ontology-pipeline' -FramePrefix 'm48' -Label 'M48 Ontology Pipeline 1080p' -PassResolution
        }
        'ShowcaseM49' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m49_living_odyssey.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m49_frames' -DefaultSheet 'reports\bevy_showcase\m49_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m49_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M49_LIVING_ODYSSEY_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m44_frames' -Flag '--m49-living-odyssey' -FramePrefix 'm49' -Label 'M49 Living Odyssey 1080p' -PassResolution
        }
        'ShowcaseM51' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m51_visual_patrol.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m51_frames' -DefaultSheet 'reports\bevy_showcase\m51_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m51_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M51_VISUAL_PATROL_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m49_frames' -Flag '--m51-visual-patrol' -FramePrefix 'm51' -Label 'M51 Autonomous Visual Patrol 1080p' -PassResolution
        }
        'ShowcaseM52' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m52_full_integration.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m52_frames' -DefaultSheet 'reports\bevy_showcase\m52_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m52_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M52_FULL_INTEGRATION_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m49_frames' -Flag '--m52-full-integration' -FramePrefix 'm52' -Label 'M52 Full Integration 1080p' -PassResolution
        }
        'ShowcaseM55' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m55_sacred_mountains.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m55_frames' -DefaultSheet 'reports\bevy_showcase\m55_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m55_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M55_SACRED_MOUNTAINS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m52_frames' -Flag '--m55-sacred-mountains' -FramePrefix 'm55' -Label 'M55 Sacred Mountains 1080p' -PassResolution
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m55_frames' }
            $criticScript = Join-Path $repoRoot 'tools\sota_visual_critic.py'
            if ($pythonExe -and (Test-Path -LiteralPath $criticScript)) {
                & $pythonExe $criticScript --frames-dir $fdir --pattern 'm55_*.png' --track-log (Join-Path $fdir 'track_log.jsonl') --out-md (Join-Path $repoRoot 'reports\bevy_showcase\M55_SOTA_VISUAL_CRITIC.md') --out-json (Join-Path $repoRoot 'reports\raw\bevy_showcase\m55_sota_critic.json') --label 'M55 Sacred Mountains'
                if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            }
        }
        'ShowcaseM58' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m58_maritime_weather.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m58_frames' -DefaultSheet 'reports\bevy_showcase\m58_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m58_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M58_MARITIME_WEATHER_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m55_frames' -Flag '--m58-maritime-weather' -FramePrefix 'm58' -Label 'M58 Maritime Weather & Bosses 1080p' -PassResolution
        }
        'ShowcaseM61' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m61_shaolin_festivals.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m61_frames' -DefaultSheet 'reports\bevy_showcase\m61_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m61_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M61_SHAOLIN_FESTIVALS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m58_frames' -Flag '--m61-shaolin-festivals' -FramePrefix 'm61' -Label 'M61 Shaolin, Voyages & Festivals 1080p' -PassResolution
        }
        'ShowcaseM64' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m64_cinematic_v2.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m64_frames' -DefaultSheet 'reports\bevy_showcase\m64_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m64_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M64_CINEMATIC_V2_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m61_frames' -Flag '--m64-cinematic-v2' -FramePrefix 'm64' -Label 'M64 Cinematic V2.0 2.39:1' -PassResolution
        }
        'ShowcaseM66' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m66_props_furnishing.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m66_frames' -DefaultSheet 'reports\bevy_showcase\m66_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m66_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M66_PROPS_FURNISHING_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m64_frames' -Flag '--m66-props-furnishing' -FramePrefix 'm66' -Label 'M66 Props & Furnishing 2.39:1' -PassResolution
        }
        'ShowcaseM68' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m68_city_arch_expansion.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m68_frames' -DefaultSheet 'reports\bevy_showcase\m68_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m68_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M68_CITY_ARCH_EXPANSION_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m66_frames' -Flag '--m68-expansion-prep' -FramePrefix 'm68' -Label 'M68 City-Arch & Expansion 2.39:1' -PassResolution
        }
        'ShowcaseM69' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m69_wave1_continent.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m69_frames' -DefaultSheet 'reports\bevy_showcase\m69_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m69_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M69_WAVE1_CONTINENT_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m68_frames' -Flag '--m69-wave1-regions' -FramePrefix 'm69' -Label 'M69 Wave-1 Continent Expansion 2.39:1' -PassResolution
        }
        'ShowcaseM70' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m70_wave2_continent.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m70_frames' -DefaultSheet 'reports\bevy_showcase\m70_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m70_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M70_WAVE2_CONTINENT_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m69_frames' -Flag '--m70-wave2-regions' -FramePrefix 'm70' -Label 'M70 Wave-2 Continent Expansion 2.39:1' -PassResolution
        }
        'ShowcaseM71' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m71_wave3_capstone_streaming.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m71_frames' -DefaultSheet 'reports\bevy_showcase\m71_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m71_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M71_WAVE3_CAPSTONE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m70_frames' -Flag '--m71-wave3-capstone' -FramePrefix 'm71' -Label 'M71 Wave-3 Capstone 21/21 Streaming 2.39:1' -PassResolution
        }
        'ShowcaseM72' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m72_empire_transit.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m72_frames' -DefaultSheet 'reports\bevy_showcase\m72_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m72_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M72_EMPIRE_TRANSIT_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m71_frames' -Flag '--m72-empire-transit' -FramePrefix 'm72' -Label 'M72 Imperial Transit & Rayleigh V3 2.39:1' -PassResolution
        }
        'ShowcaseM73' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m73_botaniq_convoy.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m73_frames' -DefaultSheet 'reports\bevy_showcase\m73_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m73_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M73_BOTANIQ_CONVOY_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m72_frames' -Flag '--m73-botaniq-convoy' -FramePrefix 'm73' -Label 'M73 Botaniq 5-Stratum Flora & Convoy Escort 2.39:1' -PassResolution
        }
        'ShowcaseM74' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m74_wind_terrain_ambush.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m74_frames' -DefaultSheet 'reports\bevy_showcase\m74_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m74_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M74_WIND_TERRAIN_AMBUSH_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m73_frames' -Flag '--m74-wind-terrain-escort' -FramePrefix 'm74' -Label 'M74 Wind Sway, Shanshui Terrain & Ambush 2.39:1' -PassResolution
        }
        'ShowcaseM75' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m75_horizon_biomech.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m75_frames' -DefaultSheet 'reports\bevy_showcase\m75_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m75_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M75_HORIZON_BIOMECH_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m74_frames' -Flag '--m75-horizon-biomech' -FramePrefix 'm75' -Label 'M75 6.14km Horizon & 3-Rocker Biomechanics 2.39:1' -PassResolution
        }
        'ShowcaseM76' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m76_celestial_wildlife.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m76_frames' -DefaultSheet 'reports\bevy_showcase\m76_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m76_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M76_CELESTIAL_WILDLIFE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m75_frames' -Flag '--m76-celestial-wildlife' -FramePrefix 'm76' -Label 'M76 Sculpted Celestial Wildlife 2.39:1' -PassResolution
        }
        'ShowcaseM77' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m77_wuxia_ultimates_lotus.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m77_frames' -DefaultSheet 'reports\bevy_showcase\m77_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m77_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M77_WUXIA_ULTIMATES_LOTUS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m76_frames' -Flag '--m77-wuxia-ultimates-lotus' -FramePrefix 'm77' -Label 'M77 Sculpted Wuxia Ultimates & Song Lotus 2.39:1' -PassResolution
        }
        'ShowcaseM78' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m78_reactive_wildlife_soundscape.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m78_frames' -DefaultSheet 'reports\bevy_showcase\m78_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m78_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M78_REACTIVE_WILDLIFE_SOUNDSCAPE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m77_frames' -Flag '--m78-reactive-wildlife-soundscape' -FramePrefix 'm78' -Label 'M78 Reactive Wildlife & Soundscape 2.39:1' -PassResolution
        }
        'ShowcaseM79' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m79_wuxia_wave2.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m79_frames' -DefaultSheet 'reports\bevy_showcase\m79_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m79_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M79_WUXIA_WAVE2_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m78_frames' -Flag '--m79-wuxia-wave2' -FramePrefix 'm79' -Label 'M79 Wuxia Ultimates Wave-2 2.39:1' -PassResolution
        }
        'ShowcaseM80' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m80_boss_legends.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m80_frames' -DefaultSheet 'reports\bevy_showcase\m80_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m80_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M80_BOSS_LEGENDS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m79_frames' -Flag '--m80-boss-legends' -FramePrefix 'm80' -Label 'M80 Six-Tier Wuxia Boss Legends & ACT 2.39:1' -PassResolution
        }
        'ShowcaseM81' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m81_squads_lairs.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m81_frames' -DefaultSheet 'reports\bevy_showcase\m81_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m81_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M81_SQUADS_LAIRS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m80_frames' -Flag '--m81-squads-lairs' -FramePrefix 'm81' -Label 'M81 Tiered Squads, Boss Lairs & Destructible Cover 2.39:1' -PassResolution
        }
        'ShowcaseM82' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m82_song_festivals.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m82_frames' -DefaultSheet 'reports\bevy_showcase\m82_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m82_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M82_SONG_FESTIVALS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m81_frames' -Flag '--m82-song-festivals' -FramePrefix 'm82' -Label 'M82 Living Song Festival Night Spectacles 2.39:1' -PassResolution
        }
        'ShowcaseM83' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m83_citadel_raid.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m83_frames' -DefaultSheet 'reports\bevy_showcase\m83_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m83_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M83_CITADEL_RAID_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m82_frames' -Flag '--m83-citadel-raid' -FramePrefix 'm83' -Label 'M83 Stormveil Multi-Storey Citadel Raid 2.39:1' -PassResolution
        }
        'ShowcaseM84' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m84_interactive_festivals.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m84_frames' -DefaultSheet 'reports\bevy_showcase\m84_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m84_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M84_INTERACTIVE_FESTIVALS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m83_frames' -Flag '--m84-interactive-festivals' -FramePrefix 'm84' -Label 'M84 Interactive Lantern-Boat Boarding & Chabaixi 2.39:1' -PassResolution
        }
        'ShowcaseM85' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m85_biomech_props_foliage.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m85_frames' -DefaultSheet 'reports\bevy_showcase\m85_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m85_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M85_BIOMECH_PROPS_FOLIAGE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m84_frames' -Flag '--m85-biomech-props-foliage' -FramePrefix 'm85' -Label 'M85 v11/v12 Song Biomechanics & Props 2.39:1' -PassResolution
        }
        'ShowcaseM86' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m86_anatomy_aegis_hud.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m86_frames' -DefaultSheet 'reports\bevy_showcase\m86_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m86_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M86_ANATOMY_AEGIS_HUD_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m85_frames' -Flag '--m86-anatomy-aegis-hud' -FramePrefix 'm86' -Label 'M86 F12 Anatomy HUD & AEGIS Joint CBF 2.39:1' -PassResolution
        }
        'ShowcaseM87' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m87_interior_gi_shafts.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m87_frames' -DefaultSheet 'reports\bevy_showcase\m87_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m87_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M87_INTERIOR_GI_SHAFTS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m86_frames' -Flag '--m87-interior-gi-shafts' -FramePrefix 'm87' -Label 'M87 AFTERLIGHT 6-Lobe Interior GI & Shafts 2.39:1' -PassResolution
        }
        'ShowcaseM88' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m88_tomb_gi_puzzle.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m88_frames' -DefaultSheet 'reports\bevy_showcase\m88_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m88_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M88_TOMB_GI_PUZZLE_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m87_frames' -Flag '--m88-tomb-gi-puzzle' -FramePrefix 'm88' -Label 'M88 Underground Tomb GI & 3-Mirror Optical Puzzle 2.39:1' -PassResolution
        }
        'ShowcaseM89' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m89_companion_squad.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m89_frames' -DefaultSheet 'reports\bevy_showcase\m89_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m89_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M89_COMPANION_SQUAD_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m88_frames' -Flag '--m89-companion-squad' -FramePrefix 'm89' -Label 'M89 Companion Squad Co-op AI & AEGIS Formation 2.39:1' -PassResolution
        }
        'ShowcaseM90' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m90_culinary_mastery.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m90_frames' -DefaultSheet 'reports\bevy_showcase\m90_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m90_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M90_CULINARY_MASTERY_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m89_frames' -Flag '--m90-culinary-mastery' -FramePrefix 'm90' -Label 'M90 Song Culinary Mastery Wok & Tea Loop 2.39:1' -PassResolution
        }
        'ShowcaseM91' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m91_wave4_frontiers.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m91_frames' -DefaultSheet 'reports\bevy_showcase\m91_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m91_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M91_WAVE4_FRONTIERS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m90_frames' -Flag '--m91-wave4-frontiers' -FramePrefix 'm91' -Label 'M91 Wave 4 Frontier Expansion 24/24 Regions 2.39:1' -PassResolution
        }
        'ShowcaseM92' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m92_banquet_tournament.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m92_frames' -DefaultSheet 'reports\bevy_showcase\m92_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m92_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M92_BANQUET_TOURNAMENT_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m91_frames' -Flag '--m92-banquet-tournament' -FramePrefix 'm92' -Label 'M92 Seasonal Song Banquet Tournament 2.39:1' -PassResolution
        }
        'ShowcaseM93' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m93_world_map_quests.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m93_frames' -DefaultSheet 'reports\bevy_showcase\m93_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m93_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M93_WORLD_MAP_QUESTS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m92_frames' -Flag '--m93-world-map-quests' -FramePrefix 'm93' -Label 'M93 Interactive Worldview Map & 24-Region Fast-Travel 2.39:1' -PassResolution
        }
        'ShowcaseM94' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m94_wave5a_cities.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m94_frames' -DefaultSheet 'reports\bevy_showcase\m94_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m94_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M94_WAVE5A_CITIES_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m93_frames' -Flag '--m94-wave5a-cities' -FramePrefix 'm94' -Label 'M94 Wave 5A Corridor Cities (Jingdezhen/Wuchang/Lushan) 2.39:1' -PassResolution
        }
        'ShowcaseM95' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m95_bounty_board.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m95_frames' -DefaultSheet 'reports\bevy_showcase\m95_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m95_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M95_BOUNTY_BOARD_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m94_frames' -Flag '--m95-bounty-board' -FramePrefix 'm95' -Label 'M95 Dynamic Imperial Bounty & Merchant Guild Board 2.39:1' -PassResolution
        }
        'ShowcaseM96' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m96_wave5b_empire_100.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m96_frames' -DefaultSheet 'reports\bevy_showcase\m96_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m96_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M96_WAVE5B_EMPIRE100_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m95_frames' -Flag '--m96-wave5b-empire' -FramePrefix 'm96' -Label 'M96 Wave 5B 100% Song Empire 23/23 Circuits & 31/31 Regions 2.39:1' -PassResolution
        }
        'ShowcaseM97' {
            Invoke-QaShowcase -DefaultMp4 'reports\bevy_showcase\jianghu_m97_dual_view_gaps.mp4' -DefaultFrames 'reports\raw\bevy_showcase\m97_frames' -DefaultSheet 'reports\bevy_showcase\m97_contact_sheet.jpg' -AnnSheet 'reports\bevy_showcase\m97_annotated_sheet.jpg' -QaMd 'reports\bevy_showcase\M97_DUAL_VIEW_GAPS_QA.md' -BaseFrames 'reports\raw\bevy_showcase\m96_frames' -Flag '--m97-dual-view-gaps' -FramePrefix 'm97' -Label 'M97 Dual View-Mode (ISO Play vs ArchViz Dev [F10]) + R70 Ledger' -PassResolution
        }
        'PlayArchViz' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--view-mode', 'archviz')
        }
        'GapAuditM97' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--m97-gap-audit')
        }
        'ZeroClipAuditM99' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--m99-zeroclip-audit')
        }
        'AssetPbrM107' {
            if (-not $pythonExe) { throw 'python was not found on PATH.' }
            & $pythonExe (Join-Path $repoRoot 'tools\audit_m100_asset_pbr.py') --repo-root $repoRoot
            if ($LASTEXITCODE -ne 0) { throw "audit_m100_asset_pbr.py failed with exit code $LASTEXITCODE" }
        }
        'PlaytestHuman' {
            if (-not $pythonExe) { throw 'python was not found on PATH.' }
            & $pythonExe (Join-Path $repoRoot 'tools\record_human_playtest.py') --help
        }
        'WorldMapShot' {
            $tmpDir = Join-Path $repoRoot 'reports\raw\map_shot_frames'
            $tmpMp4 = Join-Path $tmpDir 'world_map_shot_tmp.mp4'
            $outDir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\bevy_showcase' }
            foreach ($d in @($tmpDir, $outDir)) {
                if ($d -and -not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force | Out-Null }
            }
            Invoke-Cargo @('run', '--release', '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--world-map-coverage-shot', '--width', "$Width", '--height', "$Height", '--record', $tmpMp4, '--record-fps', '30', '--frames-dir', $tmpDir)
            if (Test-Path -LiteralPath (Join-Path $tmpDir 'world_map_coverage.png')) {
                Copy-Item -LiteralPath (Join-Path $tmpDir 'world_map_coverage.png') -Destination (Join-Path $outDir 'world_map_coverage.png') -Force
            }
            Remove-Item -LiteralPath $tmpDir -Recurse -Force -ErrorAction SilentlyContinue
            Write-Host "[bevy_dev] Worldview Map Coverage 1080p snapshot written: $(Join-Path $outDir 'world_map_coverage.png')"
        }
    }
} finally {
    Pop-Location
}
