param(
    [ValidateSet('GuardCheck','MediaCheck','CaptureCheck','HoudiniCheck','HoudiniScenes','QaProbeFast','PocLab','PocBench','SotaPhysicsAudit','ShowcaseSotaCombatVfx','ContinuityM97','WestLakeReview','WestLakeResident','QinghePlay','QingheReview','QingheStudy','QingheReturn','Format','Verify','Build','Bench','BenchM38','BenchM46','ExamM49','PlaytestM50','DomainAuditM53','AnthroCriticM67','CityArchCriticM68','CombatCriticM80','GapAuditM97','ZeroClipAuditM99','AssetPbrAuditM100','ProgressUnifyM101','BlindPlaytestM101','MacroInteriorsM102','CharGenRigM103','SpecPlaneM104','UnifiedDashboardM104','LivingCampaignM105','OuterBossesCryptsM106','AssetPbrM107','PlaytestHuman','GuomanAssetsM110','GuomanShots','CriticM53','Play','PlayArchViz','Showcase','ShowcaseCrowd','ShowcaseLife','ShowcaseQinggong','ShowcaseCitadel','ShowcaseRealism','ShowcaseUltra','ShowcaseLiving','ShowcaseFidelity','ShowcaseDungeon','ShowcaseM35','ShowcaseM36','ShowcaseM37','ShowcaseM38','ShowcaseM39','ShowcaseM40','ShowcaseM41','ShowcaseM42','ShowcaseM43','ShowcaseM44','ShowcaseM45','ShowcaseM47','ShowcaseM48','ShowcaseM49','ShowcaseM51','ShowcaseM52','ShowcaseM55','ShowcaseM58','ShowcaseM61','ShowcaseM64','ShowcaseM66','ShowcaseM68','ShowcaseM69','ShowcaseM70','ShowcaseM71','ShowcaseM72','ShowcaseM73','ShowcaseM74','ShowcaseM75','ShowcaseM76','ShowcaseM77','ShowcaseM78','ShowcaseM79','ShowcaseM80','ShowcaseM81','ShowcaseM82','ShowcaseM83','ShowcaseM84','ShowcaseM85','ShowcaseM86','ShowcaseM87','ShowcaseM88','ShowcaseM89','ShowcaseM90','ShowcaseM91','ShowcaseM92','ShowcaseM93','ShowcaseM94','ShowcaseM95','ShowcaseM96','ShowcaseM97','WorldMapShot','CleanStale','DiskAudit')][string]$Action = 'Build',
    [ValidateSet('r0','r1','r2','r3','r4')][string]$PocScenario = 'r0',
    [ValidateSet('living-day','sota-combat-vfx','locomotion-stress','battle-style-stress','m38-characters','m89-companion-squad')][string]$ProbeShowcase = 'living-day',
    [UInt64]$Seed = 42,
    [int]$Population = 100000,
    [int]$VisibleCrowd = 1600,
    [int]$RecordFps = 30,
    [int]$Width = 1920,
    [int]$Height = 1080,
    [string]$RecordVideo = '',
    [string]$FramesDir = '',
    [string]$ContactSheet = '',
    [string]$ReviewDir = '',
    [switch]$ShowHud,
    [switch]$ReviewControls,
    [ValidateNotNullOrEmpty()][string]$Adapter = 'NVIDIA GeForce RTX 4090',
    [ValidateSet('default','rtx4090','8060s-dx12')][string]$GpuAdapter = 'default',
    [switch]$Release,
    [switch]$Preview,
    [switch]$WithMedia,
    [switch]$Online,
    [ValidateRange(1, 86400)][int]$TimeoutSeconds = 1800,
    [ValidateRange(256, 32768)][int]$JobMemoryMiB = 12288,
    [ValidateRange(1, 4)][int]$LogicalCpus = 1,
    [int]$MaxAgeDays = 7,
    [switch]$IncludeIncremental,
    [switch]$IncludeStray,
    [switch]$DryRun,
    [ValidateSet('guoman_huijuan','song_photoreal')][string]$ReviewArtStyle,
    [ValidateSet('Copernicus','Pyro','RBD')][string]$HoudiniPack,
    [string[]]$Prop = @(),
    [string[]]$BattleSet = @(),
    [string[]]$BattleStudy = @(),
    [string[]]$Portrait = @(),
    [string]$TravelerTrack = '',
    [string]$RideTrack = '',
    [string]$FoleyTrack = '',
    [string]$MantleTrack = '',
    [string]$ReferenceTrack = '',
    [string]$ReferenceWeapons = '',
    [string]$BladeTrack = ''
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$rustRoot = Join-Path $repoRoot 'rust'
$systemDrive = if ($env:SystemDrive) { ($env:SystemDrive.TrimEnd('\') + '\').Substring(0, 2).ToUpperInvariant() } else { 'C:' }

function Assert-NoReparsePoints([string]$FullPath) {
    $component = $FullPath.Substring(0, 3)
    foreach ($part in $FullPath.Substring(3).Split('\')) {
        if (-not $part) { continue }
        $component = [IO.Path]::Combine($component, $part)
        if (-not (Test-Path -LiteralPath $component)) { break }
        if ((Get-Item -Force -LiteralPath $component).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Refusing redirected path $component"
        }
    }
}

# Check the drive lexically before consulting the filesystem. Enforce off-C: data guard
# across workstations while following no junctions. Relative outputs are under rust/.
function Resolve-JianghuPath([string]$Name) {
    if ($Name -match '^[A-Za-z]:[\\/]') {
        $absolute = $Name
    } elseif ($Name -notmatch '[:]' -and $Name -notmatch '^[\\/]') {
        $absolute = [IO.Path]::Combine($rustRoot, $Name)
    } else {
        throw "Only local off-$systemDrive paths are supported: $Name"
    }
    $absolute = [IO.Path]::GetFullPath($absolute)
    if ($absolute -notmatch '^[A-Za-z]:\\[^:]*$') { throw "Unsafe path $absolute" }
    $drive = $absolute.Substring(0, 2).ToUpperInvariant()
    if ($drive -eq $systemDrive) {
        throw "Refusing system-drive ($systemDrive) writable/workspace path: $absolute"
    }
    Assert-NoReparsePoints $absolute
    return $absolute
}

function Resolve-JianghuExecutable([string]$Candidate) {
    if (-not $Candidate) { return $null }
    if ($Candidate -notmatch '^[A-Za-z]:[\\/]') { return $null }
    $absolute = [IO.Path]::GetFullPath($Candidate)
    if ($absolute -notmatch '^[A-Za-z]:\\[^:]*$') { return $null }
    Assert-NoReparsePoints $absolute
    if (-not (Test-Path -LiteralPath $absolute -PathType Leaf)) { return $null }
    return $absolute
}

function Resolve-JianghuBlender {
    $candidates = [System.Collections.Generic.List[string]]::new()
    if ($env:BLENDER_EXE) { [void]$candidates.Add($env:BLENDER_EXE) }
    if ($env:JIANGHU_BLENDER) { [void]$candidates.Add($env:JIANGHU_BLENDER) }
    $cmd = Get-Command blender -ErrorAction SilentlyContinue
    if ($cmd -and $cmd.Source) { [void]$candidates.Add($cmd.Source) }
    [void]$candidates.Add('E:\Program Files\Blender\blender.exe')
    foreach ($base in @('E:\Program Files\Blender Foundation', 'C:\Program Files\Blender Foundation')) {
        if (Test-Path -LiteralPath $base -PathType Container) {
            foreach ($exe in (Get-ChildItem -LiteralPath $base -Filter 'blender.exe' -Recurse -Depth 2 -ErrorAction SilentlyContinue | Sort-Object FullName -Descending)) {
                [void]$candidates.Add($exe.FullName)
            }
        }
    }
    foreach ($c in $candidates) {
        $resolved = Resolve-JianghuExecutable $c
        if ($resolved) { return $resolved }
    }
    return $null
}

function Resolve-JianghuPython([string]$BlenderExe) {
    $candidates = [System.Collections.Generic.List[string]]::new()
    if ($env:JIANGHU_PYTHON) { [void]$candidates.Add($env:JIANGHU_PYTHON) }
    if ($BlenderExe) {
        $blenderDir = Split-Path -Parent $BlenderExe
        foreach ($py in (Get-ChildItem -LiteralPath $blenderDir -Filter 'python.exe' -Recurse -Depth 4 -ErrorAction SilentlyContinue | Sort-Object FullName -Descending)) {
            [void]$candidates.Add($py.FullName)
        }
    }
    foreach ($name in @('python', 'python3')) {
        $cmd = Get-Command $name -ErrorAction SilentlyContinue
        if ($cmd -and $cmd.Source -and $cmd.Source -notlike '*WindowsApps*') {
            [void]$candidates.Add($cmd.Source)
        }
    }
    foreach ($c in $candidates) {
        $resolved = Resolve-JianghuExecutable $c
        if ($resolved) { return $resolved }
    }
    throw 'Missing standalone Python executable. Set JIANGHU_PYTHON, BLENDER_EXE, or put python on PATH.'
}

function Resolve-JianghuTemp {
    if ($env:JIANGHU_TEMP) {
        return Resolve-JianghuPath $env:JIANGHU_TEMP
    }
    foreach ($candidate in @($env:TEMP, $env:TMP)) {
        if (-not $candidate) { continue }
        try {
            $base = Resolve-JianghuPath $candidate
            if ([IO.Path]::GetFileName($base).ToLowerInvariant() -eq 'jianghu') {
                return $base
            }
            return Resolve-JianghuPath (Join-Path $base 'jianghu')
        } catch {
            continue
        }
    }
    $repoDrive = $repoRoot.Substring(0, 2)
    return Resolve-JianghuPath "$repoDrive\tmp\jianghu"
}

$wgpuBackendOverride = ''
if ($GpuAdapter -eq '8060s-dx12') {
    # LWR-14 hard guardrail: AMD Radeon 8060S MUST run strictly on DX12 (never Vulkan 26.11.2 LLPC).
    $Adapter = '8060S'
    $wgpuBackendOverride = 'dx12'
} elseif ($GpuAdapter -eq 'rtx4090') {
    $Adapter = 'NVIDIA GeForce RTX 4090'
}
$blenderExe = Resolve-JianghuBlender
if ($blenderExe) { $env:BLENDER_EXE = $blenderExe }
$runner = Resolve-JianghuPython $blenderExe
$jianghuTemp = Resolve-JianghuTemp
$supervisor = Join-Path $PSScriptRoot 'bevy_guard.py'
$guardOptions = @('-I', '-B', '-S', '-X', 'utf8', $supervisor, "$TimeoutSeconds", "$JobMemoryMiB", $Adapter)
if ($LogicalCpus -gt 1) { $guardOptions += "--logical-cpus=$LogicalCpus" }
if ($wgpuBackendOverride) { $guardOptions += "--wgpu-backend=$wgpuBackendOverride" }

function Initialize-CaptureDirectories([string]$Video, [string]$Frames, [string]$Sheet) {
    foreach ($path in @($Video, $Frames, $Sheet)) {
        $null = Resolve-JianghuPath $path
    }
    foreach ($dir in @([IO.Path]::GetDirectoryName($Video), $Frames, [IO.Path]::GetDirectoryName($Sheet))) {
        $null = [IO.Directory]::CreateDirectory($dir)
    }
}

function Get-JianghuReviewInputs([string]$Frames, [switch]$Probe, [switch]$BurstsOnly) {
    # Match jianghu_capture::resolve_suite_root for custom frame locations.
    $dir = [IO.DirectoryInfo]::new((Resolve-JianghuPath $Frames))
    $suite = if ($dir.Name -like 'frames*') { $dir.Parent } else { $dir }
    if (-not $BurstsOnly) {
        $report = Resolve-JianghuPath (Join-Path $suite.FullName 'playtest_telemetry.json')
        if (-not (Test-Path -LiteralPath $report -PathType Leaf)) { throw "Missing capture telemetry $report" }
        '--perf-telemetry'
        $report
    }
    $roots = @($dir.FullName)
    if ($Probe -and $suite.FullName -ne $dir.FullName) { $roots = @($suite.FullName) + $roots }
    foreach ($root in $roots) {
        $qaRoot = Resolve-JianghuPath (Join-Path $root 'qa')
        if (Test-Path -LiteralPath $qaRoot -PathType Container) {
            foreach ($burst in (Get-ChildItem -LiteralPath $qaRoot -Directory -Filter 'burst_*' | Sort-Object Name)) {
                '--burst-dir'
                Resolve-JianghuPath $burst.FullName
            }
        }
    }
}

function Write-ContactSheet([string]$Frames, [string]$Pattern, [string]$Filter, [string]$Sheet) {
    $inputPattern = Join-Path $Frames $Pattern
    $first = $inputPattern.Replace('%02d', '00')
    if (-not (Test-Path -LiteralPath $first -PathType Leaf)) { throw "Missing first keyframe $first" }
    & $runner @guardOptions ffmpeg -hide_banner -loglevel error -y -i $inputPattern -vf $Filter '-frames:v' 1 '-q:v' 2 $Sheet
    if ($LASTEXITCODE -ne 0) { throw "Contact sheet failed with exit code $LASTEXITCODE" }
    Write-Host "[bevy_dev] Contact sheet written: $Sheet"
}

$null = Resolve-JianghuPath $repoRoot
$null = Resolve-JianghuExecutable $runner
$null = Resolve-JianghuPath $supervisor
$null = Resolve-JianghuPath (Join-Path $rustRoot 'target')
$null = Resolve-JianghuPath (Join-Path $repoRoot 'reports\raw\bevy_showcase')
$null = Resolve-JianghuPath (Join-Path $repoRoot 'reports\bevy_showcase')
if ($RecordVideo) { $RecordVideo = Resolve-JianghuPath $RecordVideo }
if ($FramesDir) { $FramesDir = Resolve-JianghuPath $FramesDir }
if ($ContactSheet) { $ContactSheet = Resolve-JianghuPath $ContactSheet }
$scenes = @{
    WestLakeReview = @{ Stem='west_lake'; Flag='--west-lake-review'; Views=16; Grid='4x4' }
    WestLakeResident = @{ Stem='west_resident'; Flag='--west-lake-resident'; Views=12; Grid='3x4' }
    QinghePlay = @{ Stem='qinghe_play'; Flag='--qinghe-shop-play'; Views=20; Grid='4x5' }
    QingheReview = @{ Stem='qinghe_shop'; Flag='--qinghe-shop-review'; Views=20; Grid='4x5' }
    QingheStudy = @{ Stem='qinghe_study'; Flag='--qinghe-shop-study'; Views=20; Grid='4x5' }
    QingheReturn = @{ Stem='qinghe_return'; Flag='--qinghe-shop-return'; Views=20; Grid='4x5' }
}
$sceneReview = $scenes.ContainsKey($Action)
$isPocAction = $Action -in @('PocLab', 'PocBench')
$isSotaCombatAction = $Action -eq 'ShowcaseSotaCombatVfx'
$isFastProbeAction = $Action -eq 'QaProbeFast'
$castProfile = switch ($Action) {
    'ShowcaseM38' { 'm38-characters' }
    'ShowcaseM89' { 'm89-companion-squad' }
}
# Edit-time inspections share the optimized dependencies from client tests.
# They write a trace and images to a fresh directory, never a release movie.
if ($Preview -and (-not ($sceneReview -or $isFastProbeAction) -or -not $ReviewDir -or $Release)) {
    throw 'Use -Preview with a scene review or QaProbeFast and a new -ReviewDir. Omit -Release.'
}
$reviewProfile = if ($Preview) { '--profile=test' } else { '--release' }

if ($ReviewArtStyle -and -not $sceneReview -and -not $isPocAction -and -not $isSotaCombatAction -and -not $isFastProbeAction -and -not $castProfile) {
    throw 'Use ReviewArtStyle with a scene review, a cast review, PocLab, PocBench, ShowcaseSotaCombatVfx or QaProbeFast.'
}
if ($isFastProbeAction -or $castProfile) {
    # The probe and the corresponding full recording share the
    # director, default art direction, frame pattern and clock.
    $profiles = @{
        'living-day'          = @{ Flag='--living-day-tour'; Pattern='living_*.png'; Fps=30; Art='guoman_huijuan'; Fixed=$false }
        'sota-combat-vfx'     = @{ Flag='--showcase-sota-combat-vfx'; Pattern='sota_vfx_*.png'; Fps=60; Art='song_photoreal'; Fixed=$false }
        'locomotion-stress'   = @{ Flag='--locomotion-stress-tour'; Pattern='loco_*.png'; Fps=60; Art='song_photoreal'; Fixed=$true }
        'battle-style-stress' = @{ Flag='--battle-style-stress-tour'; Pattern='battle_*.png'; Fps=60; Art='song_photoreal'; Fixed=$true }
        'm89-companion-squad' = @{ Flag='--m89-companion-squad'; Pattern='m89_*.png'; Fps=30; Art='song_photoreal'; Fixed=$true }
        'm38-characters'      = @{ Flag='--m38-showcase'; Pattern='m38_*.png'; Fps=30; Art='song_photoreal'; Fixed=$true }
    }
    $profileName = if ($castProfile) { $castProfile } else { $ProbeShowcase }
    $probeProfile = $profiles[$profileName]
    if (-not $PSBoundParameters.ContainsKey('RecordFps')) { $RecordFps = $probeProfile.Fps }
    if ($probeProfile.Fixed -and $RecordFps -ne $probeProfile.Fps) {
        throw "$profileName expects $($probeProfile.Fps) fps."
    }
} elseif (($Action -eq 'PocLab' -or $isSotaCombatAction) -and -not $PSBoundParameters.ContainsKey('RecordFps')) {
    $RecordFps = 60
}
if ($sceneReview) {
    $reviewRate = if ($Action -in @('QingheStudy','QingheReturn')) { 60 } else { 30 }
    if (-not $PSBoundParameters.ContainsKey('RecordFps')) { $RecordFps = $reviewRate }
    if (-not $ReviewDir -or $RecordFps -ne $reviewRate) {
        throw "$Action requires a new -ReviewDir and $reviewRate fps to preserve the 60 Hz simulation clock."
    }
}
if ($WithMedia -and $Action -ne 'Verify') {
    throw 'Use -WithMedia with -Action Verify to run the recording tests during verification.'
}
$travelReview = $PSBoundParameters.ContainsKey('TravelerTrack')
$rideReview = $PSBoundParameters.ContainsKey('RideTrack')
if ($travelReview -or $rideReview) {
    $m38Track = if ($rideReview) { $RideTrack } else { $TravelerTrack }
    if (($travelReview -and $rideReview) -or -not $m38Track -or $Action -ne 'HoudiniScenes' -or
        $MantleTrack -or $BladeTrack -or $ReferenceTrack -or
        $PSBoundParameters.ContainsKey('BattleSet') -or $PSBoundParameters.ContainsKey('HoudiniPack') -or
        $PSBoundParameters.ContainsKey('Prop') -or $PSBoundParameters.ContainsKey('Portrait')) {
        throw 'Use one of -TravelerTrack or -RideTrack with HoudiniScenes and a new -ReviewDir for one M38 recording.'
    }
    $m38Track = Resolve-JianghuPath $m38Track
    if (-not (Test-Path -LiteralPath $m38Track -PathType Leaf)) { throw "Missing M38 track $m38Track" }
}
if ($PSBoundParameters.ContainsKey('Portrait')) {
    if (-not $Portrait -or $Action -ne 'HoudiniScenes' -or $BladeTrack -or $MantleTrack -or $ReferenceTrack -or
        $PSBoundParameters.ContainsKey('BattleSet') -or $PSBoundParameters.ContainsKey('HoudiniPack') -or
        $PSBoundParameters.ContainsKey('Prop') -or ($Portrait | Where-Object { $_ -cnotmatch '^[a-z][a-z0-9_]*$' })) {
        throw 'Use -Portrait with HoudiniScenes and a new -ReviewDir. Select fitted roles or all.'
    }
}
$battleArgs = @()
if ($PSBoundParameters.ContainsKey('BattleStudy')) {
    if (-not $BattleStudy -or $Action -ne 'HoudiniCheck' -or $ReviewDir -or $BladeTrack -or
        $MantleTrack -or $ReferenceTrack -or $PSBoundParameters.ContainsKey('BattleSet') -or
        $PSBoundParameters.ContainsKey('HoudiniPack') -or $PSBoundParameters.ContainsKey('Prop')) {
        throw 'Use -BattleStudy with HoudiniCheck and one or more existing study directories.'
    }
    $battleArgs += '--compare-studies'
    foreach ($folder in $BattleStudy) {
        if ([string]::IsNullOrWhiteSpace($folder)) { throw 'Supply an existing battle study directory.' }
        $battleArgs += Resolve-JianghuPath $folder
    }
} elseif ($PSBoundParameters.ContainsKey('BattleSet')) {
    if (-not $BattleSet -or $Action -notin @('HoudiniScenes','HoudiniCheck') -or
        $PSBoundParameters.ContainsKey('HoudiniPack') -or $PSBoundParameters.ContainsKey('Prop') -or
        $BladeTrack -or $MantleTrack -or $ReferenceTrack) {
        throw 'Use -BattleSet on its own with HoudiniScenes or HoudiniCheck.'
    }
    foreach ($effect in $BattleSet) {
        if ($effect -cnotmatch '^[a-z0-9_]+$' -or $battleArgs -contains $effect) {
            throw 'Choose unique battle effect names.'
        }
        $battleArgs += @('--battle-set', $effect)
    }
    if ($Action -eq 'HoudiniCheck') { $battleArgs += '--check' }
}
$propArgs = @()
if ($PSBoundParameters.ContainsKey('HoudiniPack')) {
    if ($Action -ne 'HoudiniCheck' -or $PSBoundParameters.ContainsKey('Prop')) {
        throw 'Use -HoudiniPack with HoudiniCheck. Choose either a pack or a list of props.'
    }
    if ($ReviewDir -and $HoudiniPack -eq 'Copernicus') {
        throw 'Choose Pyro or RBD to export scenes.'
    }
}
if ($PSBoundParameters.ContainsKey('Prop')) {
    if (-not $Prop -or $Action -notin @('HoudiniScenes','HoudiniCheck') -or $MantleTrack -or $BladeTrack -or $ReferenceTrack) {
        throw 'Use -Prop with HoudiniCheck or an RBD scene review.'
    }
    foreach ($name in $Prop) {
        if ($name -cnotmatch '^[a-z0-9_]+$' -or $propArgs -contains $name) { throw 'Choose unique fracture prop names.' }
        $propArgs += @('--prop', $name)
    }
}
if ($ReferenceWeapons -and -not $BladeTrack) {
    throw 'Supply -BladeTrack to select -ReferenceWeapons.'
}
if (($MantleTrack -or $BladeTrack -or $ReferenceTrack) -and $Action -ne 'HoudiniScenes') {
    throw 'Use -Action HoudiniScenes to inspect a recorded pose.'
}
if ($PSBoundParameters.ContainsKey('FoleyTrack')) {
    if ($Action -ne 'CaptureCheck' -or -not $FoleyTrack -or -not $ReviewDir -or $RecordVideo -or $FramesDir -or $ContactSheet) {
        throw 'Use -FoleyTrack with CaptureCheck and a new -ReviewDir for one recorded cue sheet.'
    }
    $FoleyTrack = Resolve-JianghuPath $FoleyTrack
    if (-not (Test-Path -LiteralPath $FoleyTrack -PathType Leaf)) { throw "Missing cue sheet $FoleyTrack" }
    $ReviewDir = Resolve-JianghuPath $ReviewDir
    if (Test-Path -LiteralPath $ReviewDir) { throw 'ReviewDir must be a new folder to preserve previous evidence.' }
} elseif ($Action -eq 'HoudiniScenes' -or ($Action -eq 'HoudiniCheck' -and $ReviewDir)) {
    if ($BladeTrack -and $MantleTrack) {
        throw 'Choose either -BladeTrack or -MantleTrack.'
    }
    if ($BladeTrack -and -not $ReferenceTrack) {
        throw 'A -BladeTrack needs a matching -ReferenceTrack.'
    }
    if ($ReferenceTrack -and -not ($BladeTrack -or $MantleTrack)) {
        throw 'Supply a candidate -BladeTrack or -MantleTrack for -ReferenceTrack.'
    }
    if ($BladeTrack) { $BladeTrack = Resolve-JianghuPath $BladeTrack }
    if ($MantleTrack) { $MantleTrack = Resolve-JianghuPath $MantleTrack }
    if ($ReferenceTrack) { $ReferenceTrack = Resolve-JianghuPath $ReferenceTrack }
    if ($ReferenceWeapons) { $ReferenceWeapons = Resolve-JianghuPath $ReferenceWeapons }
    if (-not $ReviewDir -or $RecordVideo -or $FramesDir -or $ContactSheet) {
        throw 'Choose a new -ReviewDir without video output options for Houdini scenes.'
    }
    $ReviewDir = Resolve-JianghuPath $ReviewDir
    if (Test-Path -LiteralPath $ReviewDir) { throw 'ReviewDir must be a new folder to preserve previous evidence.' }
} elseif ($ReviewDir) {
    if (($Action -ne 'ShowcaseM97' -and -not $sceneReview -and -not $isPocAction -and -not $isSotaCombatAction -and -not $isFastProbeAction -and -not $castProfile) -or $RecordVideo -or $FramesDir -or $ContactSheet) {
        throw 'ReviewDir replaces all output paths for a scene review, ShowcaseM38, ShowcaseM89, ShowcaseM97, ShowcaseSotaCombatVfx, QaProbeFast, PocLab, or PocBench.'
    }
    $ReviewDir = Resolve-JianghuPath $ReviewDir
    if (Test-Path -LiteralPath $ReviewDir) { throw 'ReviewDir must be a new folder to preserve previous evidence.' }
    $stem = if ($sceneReview) { $scenes[$Action].Stem } elseif ($isPocAction) { 'poc' } elseif ($isSotaCombatAction) { 'sota_vfx' } elseif ($castProfile) { $castProfile.Split('-')[0] } elseif ($isFastProbeAction) { 'fast_probe' } else { 'm97' }
    if (-not $isFastProbeAction) { $RecordVideo = Join-Path $ReviewDir "$stem.mp4" }
    $FramesDir = Join-Path $ReviewDir 'frames'
    $ContactSheet = Join-Path $ReviewDir "${stem}_contact_sheet.jpg"
}
if (-not (Test-Path -LiteralPath $runner -PathType Leaf)) { throw "Missing standalone Python $runner" }

function Invoke-JianghuStorageAudit {
    $storage = Resolve-JianghuPath (Join-Path $PSScriptRoot 'bevy_storage.py')
    # The supervised PATH is intentionally minimal. Pass the resolved Git
    # executable for a read-only list of paths in HEAD and the index.
    $gitExe = Get-Command git.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    $gitArgs = @()
    if ($gitExe) { $gitArgs += $gitExe.Source }
    & $runner @guardOptions python $storage $Action "$MaxAgeDays" "$DryRun" "$IncludeIncremental" "$IncludeStray" @gitArgs
    if ($LASTEXITCODE -ne 0) { throw "Storage action failed with exit code $LASTEXITCODE" }
}

function Invoke-JianghuGuardTests {
    Push-Location $repoRoot
    try {
        $modules = @('tools.tests.test_bevy_guard', 'tools.tests.test_qa_capture')
        if ($WithMedia) { $modules += 'tools.tests.test_bevy_shot_review' }
        & $runner @guardOptions python -m unittest @modules
        if ($LASTEXITCODE -ne 0) { throw "Guard regression tests failed with exit code $LASTEXITCODE" }
    } finally {
        Pop-Location
    }
}

function Test-M97Continuity([string]$Video, [string]$Frames) {
    $movie = Resolve-JianghuPath $Video
    $track = Resolve-JianghuPath (Join-Path $Frames 'track_log.jsonl')
    $check = Resolve-JianghuPath (Join-Path $PSScriptRoot 'bevy_continuity.py')
    foreach ($file in @($movie, $track, $check)) {
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing M97 input $file" }
    }
    # Include one extra frame to detect overlong movies. Keep FFmpeg's metadata
    # filename relative inside an exclusive scratch directory, off the source path.
    $scratch = Resolve-JianghuPath (Join-Path $jianghuTemp ('m97-review-' + [guid]::NewGuid().ToString('N')))
    $null = New-Item -ItemType Directory -Path $scratch
    $luma = Join-Path $scratch 'ydif.txt'
    try {
        Push-Location -LiteralPath $scratch
        try {
            $filter = 'scale=320:180:flags=area,format=yuv420p,signalstats,metadata=mode=print:key=lavfi.signalstats.YDIF:file=ydif.txt'
            & $runner @guardOptions ffmpeg -hide_banner -v error -xerror -cpucount 1 -i $movie -map '0:v:0' -an -vf $filter '-frames:v' 901 -f null '-'
            if ($LASTEXITCODE -ne 0) { throw "M97 decode failed with exit code $LASTEXITCODE" }
        } finally {
            Pop-Location
        }
        & $runner @guardOptions python $check $track $luma
        if ($LASTEXITCODE -ne 0) { throw "M97 continuity failed with exit code $LASTEXITCODE" }
    } finally {
        [IO.File]::Delete($luma)
        [IO.Directory]::Delete($scratch, $false)
    }
}

function Invoke-JianghuCastReview {
    $squad = $Action -eq 'ShowcaseM89'
    $edition = if ($squad) { 'M89' } else { 'M38' }
    $key = $edition.ToLowerInvariant()
    $name = if ($squad) { 'companion_squad' } else { 'continent_characters' }
    $title = if ($squad) { 'Three companions from Qinghe to West Lake' } else { 'People on the road' }
    $art = if ($ReviewArtStyle) { $ReviewArtStyle.ToLowerInvariant() } else { $probeProfile.Art }
    $reports = if ($ReviewDir) { $ReviewDir } else { Join-Path $repoRoot 'reports\bevy_showcase' }
    $raw = if ($ReviewDir) { $ReviewDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase' }
    $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $reports "jianghu_${key}_$name.mp4" }
    $frames = if ($FramesDir) { $FramesDir } else { Join-Path $raw "${key}_frames" }
    $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $reports "${key}_contact_sheet.jpg" }
    $annotated = Join-Path $reports "${key}_annotated_sheet.jpg"
    $qaMd = Join-Path $reports "${edition}_$($name.ToUpperInvariant())_QA.md"
    $qaJson = Join-Path $raw "${key}_unified_qa.json"
    $track = Join-Path $frames 'track_log.jsonl'
    Initialize-CaptureDirectories $mp4 $frames $sheet
    $captureArgs = @(
        'run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot,
        '--seed', "$Seed", '--population', "$Population", $probeProfile.Flag,
        '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps",
        '--frames-dir', $frames, '--track-log', $track
    )
    if ($ReviewDir -or $ReviewArtStyle) { $captureArgs += @('--art-style', $art) }
    if ($ShowHud) { $captureArgs += '--show-hud' }
    Invoke-Cargo $captureArgs

    # The frame review already scores the full sequence. Produce both
    # sheets and the detailed report from that exact evaluation.
    $reviewArgs = @(
        (Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $frames, '--pattern', $probeProfile.Pattern,
        '--track-log', $track, '--label', "$edition $title", '--art-style', $art,
        '--out-md', $qaMd, '--out-sheet', $annotated, '--out-contact', $sheet
    )
    if ($squad -or $ReviewDir) {
        $reviewArgs += @(
            '--video', $mp4, '--out-json', $qaJson,
            '--critic-md', (Join-Path $reports "${edition}_SOTA_VISUAL_CRITIC.md"),
            '--critic-json', (Join-Path $raw "${key}_sota_critic.json")
        )
    }
    if ($ReviewDir) {
        $reviewArgs += @('--target-fps', "$RecordFps")
        $reviewArgs += @(Get-JianghuReviewInputs $frames)
    } else {
        $previous = if ($squad) { 'm88_frames' } else { 'm37_frames' }
        $baseline = Join-Path $raw $previous
        if (Test-Path -LiteralPath $baseline) { $reviewArgs += @('--baseline-dir', $baseline) }
    }
    # Both reviews consume the same executable, including when Cargo's
    # target directory is outside the checkout. Never pick up a stale debug build.
    Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
    $target = if ($env:CARGO_TARGET_DIR) { Resolve-JianghuPath $env:CARGO_TARGET_DIR } else { Join-Path $rustRoot 'target' }
    $bench = Resolve-JianghuPath (Join-Path $target 'release\jianghu_bench.exe')
    if (-not (Test-Path -LiteralPath $bench -PathType Leaf)) { throw "Missing audit executable $bench" }
    $reviewArgs += @('--domain-bench-bin', $bench)
    if ($squad) { $reviewArgs += '--strict-gates' }
    $previousReport = if ($squad -and (Test-Path -LiteralPath $qaJson)) { (Get-Item -LiteralPath $qaJson).LastWriteTimeUtc }
    & $runner @guardOptions python @reviewArgs
    $reviewCode = $LASTEXITCODE
    # A strict WARN/FAIL still produces a useful report. Let the twelve
    # disciplines diagnose that take too, while preserving both failures.
    $fresh = $squad -and (Test-Path -LiteralPath $qaJson -PathType Leaf) -and
        (Get-Item -LiteralPath $qaJson).LastWriteTimeUtc -ne $previousReport
    if (($reviewCode -ne 0 -and -not ($reviewCode -eq 1 -and $fresh)) -or ($squad -and -not $fresh)) {
        throw "frame_review_qa.py did not complete a fresh review (exit $reviewCode)"
    }
    Write-Host "[bevy_dev] $edition frame review written to $qaMd"
    if ($squad) {
        $disciplineArgs = @(
            (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py'), '--qa-json', $qaJson,
            '--video', $mp4, '--bench-exe', $bench, '--repo-root', $repoRoot, '--label', "$edition $title",
            '--out-md', (Join-Path $reports 'M89_TWELVE_DISCIPLINE_CRITIC.md'),
            '--out-json', (Join-Path $raw 'm89_twelve_discipline_critic.json'), '--strict'
        )
        & $runner @guardOptions python @disciplineArgs
        if ($reviewCode -ne 0 -or $LASTEXITCODE -ne 0) {
            throw "Squad review failed (frame review $reviewCode, twelve disciplines $LASTEXITCODE). See $qaMd"
        }
    }
}

function Invoke-Cargo([string[]]$CargoArgs) {
    $all = [System.Collections.Generic.List[string]]::new()
    foreach ($a in $CargoArgs) {
        if ($null -ne $a -and $a -ne '') { [void]$all.Add($a) }
    }
    if ($all[0] -in @('build', 'test', 'run', 'clippy')) { $all.Insert(1, '--locked') }
    & $runner @guardOptions cargo $all
    if ($LASTEXITCODE -ne 0) { throw "cargo $($all[0]) failed with exit code $LASTEXITCODE" }
}

$optRel = if ($Release) { '--release' } else { '' }
$optOff = if ($Online) { '' } else { '--offline' }
if ($Preview) {
    Write-Host '[bevy_dev] Preview uses the test profile and renders only selected frames. Do not use for release timing.'
}

# Cover the entire action, including gaps between build, capture, mux, QA and cleanup.
$lease = [Threading.Mutex]::new($false, 'Local\Jianghu.BevyDev')
$held = $false
$pushed = $false
try {
    try { $held = $lease.WaitOne(0) } catch [Threading.AbandonedMutexException] { $held = $true }
    if (-not $held) { throw 'Another bevy_dev action is running. No work started.' }
    if ($Action -in @('CleanStale', 'DiskAudit')) {
        Invoke-JianghuStorageAudit
        return
    }
    Push-Location $rustRoot
    $pushed = $true
    Write-Host "[bevy_dev] $Action | up to $LogicalCpus logical CPU(s) | job limit $JobMemoryMiB MiB | $TimeoutSeconds s per command"
    # Do not spend a full render only to discover a missing critic dependency.
    $sheetOnly = @('Showcase', 'ShowcaseCrowd', 'ShowcaseLife', 'ShowcaseQinggong', 'ShowcaseCitadel')
    if ($Action -eq 'MediaCheck' -or $Action -eq 'PocLab' -or ($Action -like 'Showcase*' -and $Action -notin $sheetOnly)) {
        & $runner @guardOptions preflight
        if ($LASTEXITCODE -ne 0) { throw "Media preflight failed before rendering" }
        if ($Action -eq 'MediaCheck') { return }
    }
    switch ($Action) {
        'GuardCheck' {
            Invoke-JianghuGuardTests
        }
        'HoudiniScenes' {
            Push-Location $repoRoot
            try {
                if ($Portrait) {
                    & $runner @guardOptions python (Join-Path $PSScriptRoot 'art\review_faces_houdini.py') --out-dir $ReviewDir --roles @Portrait
                } elseif ($BattleSet) {
                    & $runner @guardOptions python (Join-Path $PSScriptRoot 'art\bake_battle_vfx_houdini22.py') --review-dir $ReviewDir @battleArgs
                } elseif ($travelReview -or $rideReview) {
                    $scriptName = if ($rideReview) { 'art\review_ride_houdini.py' } else { 'art\review_traveler_houdini.py' }
                    & $runner @guardOptions python (Join-Path $PSScriptRoot $scriptName) $m38Track --out-dir $ReviewDir
                } elseif ($BladeTrack) {
                    $sceneArgs = @($BladeTrack, '--reference', $ReferenceTrack, '--out-dir', $ReviewDir)
                    if ($ReferenceWeapons) { $sceneArgs += @('--reference-weapons', $ReferenceWeapons) }
                    & $runner @guardOptions python (Join-Path $PSScriptRoot 'art\review_blades_houdini.py') @sceneArgs
                } elseif ($MantleTrack) {
                    $sceneArgs = @($MantleTrack, '--out-dir', $ReviewDir)
                    if ($ReferenceTrack) { $sceneArgs += @('--reference', $ReferenceTrack) }
                    & $runner @guardOptions python (Join-Path $PSScriptRoot 'art\review_mantle_houdini.py') @sceneArgs
                } else {
                    & $runner @guardOptions python (Join-Path $PSScriptRoot 'art\review_rbd_houdini.py') --out-dir $ReviewDir @propArgs
                }
                if ($LASTEXITCODE -ne 0) { throw "Houdini scene export failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'HoudiniCheck' {
            Push-Location $repoRoot
            try {
                if ($battleArgs.Count) {
                    $reviewArgs = $battleArgs
                    $baker = 'art\bake_battle_vfx_houdini22.py'
                } else {
                    $reviewArgs = $propArgs
                    if ($HoudiniPack) { $reviewArgs += @('--pack', $HoudiniPack.ToLowerInvariant()) }
                    $baker = 'art\verify_houdini_bakes.py'
                }
                if ($ReviewDir) { $reviewArgs += @('--review-dir', $ReviewDir) }
                & $runner @guardOptions python (Join-Path $PSScriptRoot $baker) @reviewArgs
                if ($LASTEXITCODE -ne 0) { throw "Houdini verification failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'CaptureCheck' {
            if ($FoleyTrack) {
                Invoke-Cargo @('run', '-p', 'jianghu_client', $optOff, '--profile=test', '--', '--remix-foley', $FoleyTrack, $ReviewDir)
                break
            }
            Push-Location $repoRoot
            try {
                & $runner @guardOptions python -m unittest tools.tests.test_bevy_shot_review
                if ($LASTEXITCODE -ne 0) { throw "Decoded shot review tests failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
            Invoke-Cargo @('test', '-p', 'jianghu_capture', $optOff, '--', '--include-ignored', '--test-threads=1')
            Invoke-Cargo @('test', '-p', 'jianghu_client', $optOff, 'capture::', '--', '--include-ignored', '--test-threads=1')
        }
        'QaProbeFast' {
            $outRoot = if ($ReviewDir) { $ReviewDir } else { Resolve-JianghuPath (Join-Path $repoRoot "reports\raw\qa_probe_fast_$ProbeShowcase") }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $outRoot 'frames' }
            $null = Resolve-JianghuPath $outRoot
            $fdir = Resolve-JianghuPath $fdir
            $null = [IO.Directory]::CreateDirectory($fdir)
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $criticMd = Join-Path $outRoot 'critic.md'
            $criticJson = Join-Path $outRoot 'critic.json'
            $probeArt = if ($ReviewArtStyle) { $ReviewArtStyle.ToLowerInvariant() } else { $probeProfile.Art }
            $clientArgs = @(
                'run', $reviewProfile, $optOff, '-p', 'jianghu_client', '--',
                '--repo-root', $repoRoot,
                '--seed', "$Seed",
                '--population', "$Population",
                '--qa-probe-fast',
                $probeProfile.Flag,
                '--art-style', $probeArt,
                '--width', "$Width",
                '--height', "$Height",
                '--record-fps', "$RecordFps",
                '--frames-dir', $fdir,
                '--track-log', $trackLog
            )
            if ($ShowHud) { $clientArgs += '--show-hud' }
            Invoke-Cargo $clientArgs
            $criticArgs = @(
                (Join-Path $repoRoot 'tools\sota_visual_critic.py'),
                '--frames-dir', $fdir,
                '--pattern', $probeProfile.Pattern,
                '--track-log', $trackLog,
                '--art-style', $probeArt,
                '--target-fps', "$RecordFps",
                '--strict-advanced',
                '--probe-host-load',
                '--label', "QaProbeFast $ProbeShowcase ($probeArt)",
                '--out-md', $criticMd,
                '--out-json', $criticJson
            )
            $criticArgs += @(Get-JianghuReviewInputs -Frames $fdir -Probe)
            & $runner @guardOptions python @criticArgs
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] QaProbeFast critic written: $criticMd"
        }
        'PocBench' {
            $outRoot = if ($ReviewDir) { $ReviewDir } else { Resolve-JianghuPath (Join-Path $repoRoot "reports\raw\poc_$PocScenario") }
            $null = [IO.Directory]::CreateDirectory($outRoot)
            $benchJson = Join-Path $outRoot 'bench_poc.json'
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_poc', '--', '--repo-root', $repoRoot, '--bench-scenario', $PocScenario, '--bench-out', $benchJson)
            Write-Host "[bevy_dev] POC bench written: $benchJson"
        }
        'PocLab' {
            if (-not $ReviewDir -and (-not $RecordVideo -or -not $FramesDir -or -not $ContactSheet)) {
                throw 'PocLab requires -ReviewDir (new off-C: directory) or explicit -RecordVideo/-FramesDir/-ContactSheet.'
            }
            $outRoot = if ($ReviewDir) { $ReviewDir } else { [IO.Path]::GetDirectoryName($RecordVideo) }
            Initialize-CaptureDirectories $RecordVideo $FramesDir $ContactSheet
            $benchJson = Join-Path $outRoot 'bench_poc.json'
            $trackLog = Join-Path $FramesDir 'track_log.jsonl'
            $criticMd = Join-Path $outRoot 'critic.md'
            $criticJson = Join-Path $outRoot 'critic.json'
            $gatesJson = Join-Path $outRoot 'poc_gates.json'
            $pocArt = if ($ReviewArtStyle) { $ReviewArtStyle.ToLowerInvariant() } else { 'song_photoreal' }

            # 1. Headless deterministic solver & KPI benchmark (`bench_poc.json`).
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_poc', '--', '--repo-root', $repoRoot, '--bench-scenario', $PocScenario, '--bench-out', $benchJson)
            Write-Host "[bevy_dev] POC headless bench written: $benchJson"

            # 2. Native RTX 4090 offscreen capture (`poc.mp4` + `frames/poc_*.png` + `frames/track_log.jsonl` + `frames/qa/burst_*/*.png`).
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_poc', '--', '--repo-root', $repoRoot, '--scenario', $PocScenario, '--art-style', $pocArt, '--width', "$Width", '--height', "$Height", '--record', $RecordVideo, '--record-fps', "$RecordFps", '--frames-dir', $FramesDir, '--track-log', $trackLog)

            # 3. 4x4 high-quality contact sheet (`-q:v 2`).
            Write-ContactSheet $FramesDir 'poc_%02d.png' 'scale=480:270:force_original_aspect_ratio=decrease:force_divisible_by=2,pad=480:270:(ow-iw)/2:(oh-ih)/2:color=0x101418,tile=4x4:padding=4:margin=4:color=0x101418' $ContactSheet

            # 4. Guarded off-C: SOTA Visual Critic V3 (`--strict-advanced` + explicit `--burst-dir` for qa/burst_*).
            $criticArgs = @(
                (Join-Path $repoRoot 'tools\sota_visual_critic.py'),
                '--frames-dir', $FramesDir,
                '--pattern', 'poc_*.png',
                '--track-log', $trackLog,
                '--video', $RecordVideo,
                '--art-style', $pocArt,
                '--target-fps', "$RecordFps",
                '--strict-advanced',
                '--label', "POC $PocScenario ($pocArt)",
                '--out-md', $criticMd,
                '--out-json', $criticJson
            )
            $criticArgs += @(Get-JianghuReviewInputs -Frames $FramesDir -BurstsOnly)
            & $runner @guardOptions python @criticArgs
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] POC critic written: $criticMd"

            # 5. Guarded off-C: POC hard exit-gate checker (`check_poc_gates.py`).
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\check_poc_gates.py') --round $PocScenario --bench-json $benchJson --track-log $trackLog --critic-json $criticJson --out-json $gatesJson
            if ($LASTEXITCODE -ne 0) { throw "check_poc_gates.py failed for round $PocScenario (see $gatesJson)" }
            Write-Host "[bevy_dev] POC gates PASSED: $gatesJson"
        }
        'SotaPhysicsAudit' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--sota-physics-audit')
        }
        'ShowcaseSotaCombatVfx' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_sota_combat_vfx.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\sota_combat_vfx_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\sota_vfx_contact_sheet.jpg' }
            $outRoot = if ($ReviewDir) { $ReviewDir } else { [IO.Path]::GetDirectoryName($mp4) }
            $criticMd = Join-Path $outRoot 'critic.md'
            $criticJson = Join-Path $outRoot 'critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $sotaArt = if ($ReviewArtStyle) { $ReviewArtStyle.ToLowerInvariant() } else { 'song_photoreal' }
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            $clientArgs = @(
                'run', '--release', $optOff, '-p', 'jianghu_client', '--',
                '--repo-root', $repoRoot,
                '--seed', "$Seed",
                '--population', "$Population",
                '--showcase-sota-combat-vfx',
                '--art-style', $sotaArt,
                '--width', "$Width",
                '--height', "$Height",
                '--record', $mp4,
                '--record-fps', "$RecordFps",
                '--frames-dir', $fdir,
                '--track-log', $trackLog
            )
            if ($ShowHud) { $clientArgs += '--show-hud' }
            Invoke-Cargo $clientArgs
            Write-ContactSheet $fdir 'sota_vfx_%02d.png' 'scale=480:270:force_original_aspect_ratio=decrease:force_divisible_by=2,pad=480:270:(ow-iw)/2:(oh-ih)/2:color=0x101418,tile=6x4:padding=4:margin=4:color=0x101418' $sheet
            $criticArgs = @(
                (Join-Path $repoRoot 'tools\sota_visual_critic.py'),
                '--frames-dir', $fdir,
                '--pattern', 'sota_vfx_*.png',
                '--track-log', $trackLog,
                '--video', $mp4,
                '--art-style', $sotaArt,
                '--target-fps', "$RecordFps",
                '--strict-advanced',
                '--probe-host-load',
                '--label', "Long 3-Act ShowcaseSotaCombatVfx ($sotaArt)",
                '--out-md', $criticMd,
                '--out-json', $criticJson
            )
            $criticArgs += @(Get-JianghuReviewInputs -Frames $fdir)
            & $runner @guardOptions python @criticArgs
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] ShowcaseSotaCombatVfx critic written: $criticMd"
        }
        'ContinuityM97' {
            if (-not $RecordVideo -or -not $FramesDir) { throw 'Supply both -RecordVideo and -FramesDir for the same M97 run.' }
            Test-M97Continuity $RecordVideo $FramesDir
        }
        'Format' {
            Invoke-Cargo @('fmt', '--all')
        }
        'Build' {
            Invoke-Cargo @('build', '--workspace', $optRel, $optOff)
        }
        'Verify' {
            Invoke-JianghuGuardTests
            Invoke-Cargo @('fmt', '--all', '--check')
            $tests = @('test', '--workspace', $optRel, $optOff, '--', '--test-threads=1')
            if ($WithMedia) { $tests += '--include-ignored' }
            Invoke-Cargo $tests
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
        'GapAuditM97' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m97-gap-audit')
        }
        'ZeroClipAuditM99' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m99-zeroclip-audit')
        }
        'AssetPbrAuditM100' {
            Push-Location $repoRoot
            try {
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\cook_ktx2_pbr.py') --audit
                if ($LASTEXITCODE -ne 0) { throw "cook_ktx2_pbr.py --audit failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\settle_slope_props.py')
                if ($LASTEXITCODE -ne 0) { throw "settle_slope_props.py failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python -m unittest tools.tests.test_m100_asset_pipeline
                if ($LASTEXITCODE -ne 0) { throw "test_m100_asset_pipeline failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'ProgressUnifyM101' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--unified-progress')
            Push-Location $repoRoot
            try {
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\check_progress_sync.py')
                if ($LASTEXITCODE -ne 0) { throw "check_progress_sync.py failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\check_critic_ratchet.py')
                if ($LASTEXITCODE -ne 0) { throw "check_critic_ratchet.py failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python -m unittest tools.tests.test_progress_unification
                if ($LASTEXITCODE -ne 0) { throw "test_progress_unification failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'BlindPlaytestM101' {
            Push-Location $repoRoot
            try {
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\blind_playtest_harness.py') --audit
                if ($LASTEXITCODE -ne 0) { throw "blind_playtest_harness.py --audit failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python -m unittest tools.tests.test_m101_blind_playtest
                if ($LASTEXITCODE -ne 0) { throw "test_m101_blind_playtest failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'MacroInteriorsM102' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m102-macro-interiors-audit')
        }
        'CharGenRigM103' {
            Push-Location $repoRoot
            try {
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\gen_chargen_v2_rig_glb.py') --audit
                if ($LASTEXITCODE -ne 0) { throw "gen_chargen_v2_rig_glb.py --audit failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python -m unittest tools.tests.test_m103_chargen_rig
                if ($LASTEXITCODE -ne 0) { throw "test_m103_chargen_rig failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'SpecPlaneM104' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m104-spec-plane-audit')
        }
        'UnifiedDashboardM104' {
            Push-Location $repoRoot
            $prevTemp = $env:TEMP; $prevTmp = $env:TMP; $prevPyBytecode = $env:PYTHONDONTWRITEBYTECODE; $prevUtf8 = $env:PYTHONUTF8
            try {
                # Run via discovered Python keeping TEMP/TMP off-C: while preserving git on PATH for repo/freshness queries.
                $null = [IO.Directory]::CreateDirectory($jianghuTemp)
                $env:TEMP = $jianghuTemp; $env:TMP = $jianghuTemp; $env:PYTHONDONTWRITEBYTECODE = '1'; $env:PYTHONUTF8 = '1'
                & $runner -B -s -X utf8 (Join-Path $repoRoot 'tools\unified_progress_dashboard.py')
                if ($LASTEXITCODE -ne 0) { throw "unified_progress_dashboard.py failed with exit code $LASTEXITCODE" }
                & $runner -B -s -X utf8 -m unittest tools.tests.test_check_docs tools.tests.test_unified_dashboard
                if ($LASTEXITCODE -ne 0) { throw "test_check_docs / test_unified_dashboard failed with exit code $LASTEXITCODE" }
            } finally {
                $env:TEMP = $prevTemp; $env:TMP = $prevTmp; $env:PYTHONDONTWRITEBYTECODE = $prevPyBytecode; $env:PYTHONUTF8 = $prevUtf8
                Pop-Location
            }
        }
        'LivingCampaignM105' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m105-living-campaign-audit')
        }
        'OuterBossesCryptsM106' {
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_bench', '--', '--repo-root', $repoRoot, '--population', "$Population", '--ticks', '180', '--m106-outer-bosses-crypts-audit')
        }
        'AssetPbrM107' {
            Push-Location $repoRoot
            try {
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\cook_ktx2_pbr.py') --audit
                if ($LASTEXITCODE -ne 0) { throw "cook_ktx2_pbr.py --audit failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\upgrade_wave1_4_hero_glbs.py') --audit
                if ($LASTEXITCODE -ne 0) { throw "upgrade_wave1_4_hero_glbs.py --audit failed with exit code $LASTEXITCODE" }
                & $runner @guardOptions python -m unittest tools.tests.test_m100_asset_pipeline
                if ($LASTEXITCODE -ne 0) { throw "test_m100_asset_pipeline failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'PlaytestHuman' {
            Push-Location $repoRoot
            try {
                if ($DryRun) {
                    & $runner @guardOptions python (Join-Path $repoRoot 'tools\blind_playtest_harness.py') --audit
                    if ($LASTEXITCODE -ne 0) { throw "blind_playtest_harness.py --audit failed with exit code $LASTEXITCODE" }
                    & $runner @guardOptions python -m unittest tools.tests.test_m101_blind_playtest
                    if ($LASTEXITCODE -ne 0) { throw "test_m101_blind_playtest failed with exit code $LASTEXITCODE" }
                } else {
                    $stamp = (Get-Date).ToString('yyyyMMdd_HHmmss')
                    $telPath = Resolve-JianghuPath (Join-Path $jianghuTemp "playtest_telemetry_${stamp}.json")
                    $sessionOut = Resolve-JianghuPath (Join-Path $repoRoot "reports\playtests\human_session_${stamp}.json")
                    $null = [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($telPath))
                    Write-Host "[bevy_dev] Recording live playtest telemetry -> $telPath"
                    Invoke-Cargo @('run', $optRel, $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--view-mode', 'iso', '--record-playtest', $telPath)
                    if (Test-Path -LiteralPath $telPath -PathType Leaf) {
                        Write-Host "[bevy_dev] Launching Chinese volunteer SUS intake -> $sessionOut"
                        & $runner -B -s -X utf8 (Join-Path $repoRoot 'tools\record_human_playtest.py') --interactive --telemetry $telPath --out $sessionOut
                        if ($LASTEXITCODE -ne 0) { throw "record_human_playtest.py failed with exit code $LASTEXITCODE" }
                    } else {
                        Write-Host "[bevy_dev] Telemetry file not created (session exited before flush): $telPath"
                    }
                }
            } finally {
                Pop-Location
            }
        }
        'GuomanAssetsM110' {
            Push-Location $repoRoot
            try {
                & $runner @guardOptions python -m unittest tools.tests.test_guoman_assets
                if ($LASTEXITCODE -ne 0) { throw "test_guoman_assets failed with exit code $LASTEXITCODE" }
            } finally {
                Pop-Location
            }
        }
        'GuomanShots' {
            $outDir = if ($FramesDir) { $FramesDir } else { Resolve-JianghuPath $jianghuTemp }
            $null = [IO.Directory]::CreateDirectory($outDir)
            $shotGuoman = Resolve-JianghuPath (Join-Path $outDir 'm110_world_guoman.png')
            $shotPhotoreal = Resolve-JianghuPath (Join-Path $outDir 'm110_world_photoreal.png')
            $shotQinghe = Resolve-JianghuPath (Join-Path $outDir 'm110_story_qinghe.png')
            $shotJianmen = Resolve-JianghuPath (Join-Path $outDir 'm110_story_jianmen.png')
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_client')
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--width', "$Width", '--height', "$Height", '--art-style', 'guoman_huijuan', '--guoman-world-shot', $shotGuoman)
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--width', "$Width", '--height', "$Height", '--art-style', 'song_photoreal', '--guoman-world-shot', $shotPhotoreal)
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--width', "$Width", '--height', "$Height", '--art-style', 'guoman_huijuan', '--story-encounter', 'enc_qinghe_hearth_oath', '--guoman-story-shot', $shotQinghe)
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--width', "$Width", '--height', "$Height", '--art-style', 'guoman_huijuan', '--story-encounter', 'enc_jianmen_crypt_boulder', '--guoman-story-shot', $shotJianmen)
            Write-Host "[bevy_dev] M110 Guoman 1080p shots written under: $outDir"
        }
        'CriticM53' {
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m52_frames' }
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $outMd = Join-Path $repoRoot 'reports\bevy_showcase\M53_SOTA_VISUAL_CRITIC_BASELINE.md'
            $outJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m53_critic_baseline.json'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm52_*.png' --track-log $trackLog --out-md $outMd --out-json $outJson --label 'M52 Baseline'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
        }
        'Play' {
            Invoke-Cargo @('run', $optRel, $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--view-mode', 'iso')
        }
        'PlayArchViz' {
            Invoke-Cargo @('run', $optRel, $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--view-mode', 'archviz')
        }
        'Showcase' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m1_showcase.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\showcase_contact_sheet.jpg' }
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            Write-ContactSheet $fdir 'key_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
        }
        'ShowcaseCrowd' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m1_crowd_lod.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\crowd_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\crowd_lod_contact_sheet.jpg' }
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--visible-crowd', "$VisibleCrowd", '--crowd-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            Write-ContactSheet $fdir 'crowd_%02d.png' 'scale=640:360,tile=2x2:padding=4:margin=4:color=0x101418' $sheet
        }
        'ShowcaseLife' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_week_life.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\life_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\week_life_contact_sheet.jpg' }
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--life-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            Write-ContactSheet $fdir 'life_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
        }
        'ShowcaseQinggong' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_qinggong_world.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\qinggong_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\qinggong_contact_sheet.jpg' }
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--qinggong-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            Write-ContactSheet $fdir 'qg_%02d.png' 'scale=480:270,tile=4x3:padding=4:margin=4:color=0x101418' $sheet
        }
        'ShowcaseCitadel' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_menpai_citadel.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\citadel_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\citadel_contact_sheet.jpg' }
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--citadel-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir)
            Write-ContactSheet $fdir 'mc_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
        }
        'ShowcaseRealism' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_realism_geology.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\realism_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\realism_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\realism_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\LIFETIME_REVIEW_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\citadel_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--realism-showcase', '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'geo_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'geo_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] Lifetime track & photorealism QA report written: $qaMd"
        }
        'ShowcaseUltra' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_peak_fortress_ultra.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\ultra_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\peak_fortress_ultra_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\peak_fortress_ultra_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\PEAK_FORTRESS_ULTRA_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\realism_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--peak-fortress-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'ultra_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'ultra_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] Peak Fortress Ultra QA report written: $qaMd"
        }
        'ShowcaseLiving' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_suzhou_living_world.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\living_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\suzhou_living_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\suzhou_living_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\SUZHOU_LIVING_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\ultra_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--suzhou-living-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'living_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'living_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] Suzhou Living World QA report written: $qaMd"
        }
        'ShowcaseFidelity' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m33_high_fidelity.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\fidelity_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\fidelity_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\fidelity_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\HIGH_FIDELITY_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\living_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--fidelity-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'fid_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'fid_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M33 High Fidelity QA report written: $qaMd"
        }
        'ShowcaseDungeon' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m34_dungeon_crawl.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\dungeon_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\dungeon_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\dungeon_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\DUNGEON_CRAWL_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\fidelity_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--dungeon-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'dung_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'dung_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M34 Seamless Dungeon Crawl QA report written: $qaMd"
        }
        'ShowcaseM35' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m35_continuous_odyssey.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m35_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m35_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m35_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M35_CONTINUOUS_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\dungeon_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--continuous-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm35_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm35_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M35 Continuous Odyssey QA report written: $qaMd"
        }
        'ShowcaseM36' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m36_open_road_odyssey.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m36_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m36_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m36_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M36_OPEN_ROAD_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m35_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--openroad-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'road_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'road_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M36 Open-Road Song Odyssey QA report written: $qaMd"
        }
        'ShowcaseM37' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m37_world_engine.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m37_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m37_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m37_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M37_WORLD_ENGINE_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m36_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--world-engine-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'eng_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'eng_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M37 World Engine Overhaul QA report written: $qaMd"
        }
        'ShowcaseM38' { Invoke-JianghuCastReview }
        'ShowcaseM39' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m39_living_gastronomy.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m39_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m39_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m39_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M39_LIVING_GASTRONOMY_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m38_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m39-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm39_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm39_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M39 Living Gastronomy QA report written: $qaMd"
        }
        'ShowcaseM40' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m40_unified_surveys.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m40_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m40_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m40_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M40_UNIFIED_SURVEYS_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m39_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m40-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm40_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm40_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M40 Unified Surveys QA report written: $qaMd"
        }
        'ShowcaseM41' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m41_culinary_biopic.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m41_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m41_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m41_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M41_CULINARY_BIOPIC_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m40_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m41-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm41_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm41_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M41 Culinary Biopic QA report written: $qaMd"
        }
        'ShowcaseM42' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m42_multicohort_qa.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m42_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m42_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m42_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M42_MULTICOHORT_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m41_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m42-multicohort-qa', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm42_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm42_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M42 Multi-Cohort Visual QA report written: $qaMd"
        }
        'ShowcaseM43' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m43_mmorpg_hud.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m43_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m43_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m43_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M43_MMORPG_HUD_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m42_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m43-hud-showcase', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm43_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm43_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M43 MMORPG HUD QA report written: $qaMd"
        }
        'ShowcaseM44' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m44_asset_refinement.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m44_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m44_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m44_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M44_ASSET_REFINEMENT_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m42_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m44-asset-refinement', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm44_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm44_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M44 Asset Refinement QA report written: $qaMd"
        }
        'ShowcaseM45' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m45_autonomous_living.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m45_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m45_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m45_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M45_AUTONOMOUS_LIVING_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m44_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m45-autonomous-living', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm45_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm45_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M45 Autonomous Living QA report written: $qaMd"
        }
        'ShowcaseM47' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m47_guofeng_couture.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m47_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m47_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m47_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M47_GUOFENG_COUTURE_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m45_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m47-guofeng-couture', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm47_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm47_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M47 Guofeng Couture QA report written: $qaMd"
        }
        'ShowcaseM48' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m48_ontology_pipeline.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m48_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m48_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m48_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M48_ONTOLOGY_PIPELINE_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m47_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m48-ontology-pipeline', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm48_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm48_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M48 Ontology Pipeline QA report written: $qaMd"
        }
        'ShowcaseM49' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m49_living_odyssey.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m49_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m49_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m49_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M49_LIVING_ODYSSEY_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m44_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m49-living-odyssey', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm49_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm49_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M49 Living Odyssey QA report written: $qaMd"
        }
        'ShowcaseM51' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m51_visual_patrol.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m51_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m51_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m51_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M51_VISUAL_PATROL_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m49_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m51-visual-patrol', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm51_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm51_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M51 Autonomous Visual Patrol QA report written: $qaMd"
        }
        'ShowcaseM52' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m52_full_integration.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m52_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m52_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m52_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M52_FULL_INTEGRATION_QA.md'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m49_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m52-full-integration', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm52_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm52_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M52 Full Integration QA report written: $qaMd"
        }
        'ShowcaseM55' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m55_sacred_mountains.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m55_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m55_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m55_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M55_SACRED_MOUNTAINS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M55_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m55_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m52_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m55-sacred-mountains', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm55_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm55_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M55 Sacred Mountains QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm55_*.png' --track-log $trackLog --out-md $criticMd --out-json $criticJson --label 'M55 Sacred Mountains'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M55 SOTA-Frontier Visual Critic report written: $criticMd"
        }
        'ShowcaseM58' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m58_maritime_weather.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m58_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m58_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m58_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M58_MARITIME_WEATHER_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M58_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m58_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m55_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m58-maritime-weather', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm58_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm58_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M58 Maritime Weather & Boss QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm58_*.png' --track-log $trackLog --out-md $criticMd --out-json $criticJson --label 'M58 Maritime Weather & Bosses'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M58 SOTA-Frontier Visual Critic report written: $criticMd"
        }
        'ShowcaseM61' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m61_shaolin_festivals.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m61_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m61_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m61_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M61_SHAOLIN_FESTIVALS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M61_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m61_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m58_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m61-shaolin-festivals', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm61_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm61_*.png', '--track-log', $trackLog, '--out-md', $qaMd, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M61 Shaolin, Voyages & Festivals QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm61_*.png' --track-log $trackLog --out-md $criticMd --out-json $criticJson --label 'M61 Songshan Shaolin, Voyages & Song Festivals'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M61 SOTA-Frontier Visual Critic report written: $criticMd"
        }
        'ShowcaseM64' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m64_cinematic_v2.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m64_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m64_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m64_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M64_CINEMATIC_V2_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M64_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m64_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m61_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m64-cinematic-v2', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm64_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m64_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm64_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M64 Cinematic V2.0', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M64 Cinematic V2.0 QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm64_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M64 Cinematic V2.0 (2.39:1 CinemaScope + 1K Scharr PBR + Volumetric Fog)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M64 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM66' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m66_props_furnishing.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m66_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m66_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m66_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M66_PROPS_FURNISHING_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M66_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m66_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m64_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m66-props-furnishing', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm66_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m66_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm66_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M66 Sculpted Props, Orientation, Distribution & Furnishing Overhaul', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet)
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M66 Props & Furnishing QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm66_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M66 Sculpted Props, Orientation, Distribution & Furnishing Overhaul'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M66 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM68' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m68_city_arch_expansion.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m68_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m68_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m68_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M68_CITY_ARCH_EXPANSION_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M68_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m68_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m66_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m68-expansion-prep', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm68_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m68_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm68_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M68 City Planner & Architectural Critic + XPBD Song Cloth + Expansion Core', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M68 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm68_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M68 City Planner & Architectural Critic + XPBD Song Cloth + Expansion Core'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M68 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM69' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m69_wave1_continent.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m69_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m69_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m69_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M69_WAVE1_CONTINENT_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M69_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m69_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m68_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m69-wave1-regions', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm69_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m69_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm69_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M69 Big Regional Expansion Wave 1 (Linan West Lake + Chengdu Brocade + Dunhuang Mogao)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M69 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm69_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M69 Big Regional Expansion Wave 1 (Linan West Lake + Chengdu Brocade + Dunhuang Mogao)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M69 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM70' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m70_wave2_continent.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m70_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m70_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m70_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M70_WAVE2_CONTINENT_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M70_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m70_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m69_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m70-wave2-regions', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm70_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m70_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm70_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M70 Big Regional Expansion Wave 2 (Luoyang Longmen + Yangzhou 24-Bridge + Yanyun Pass)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M70 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm70_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M70 Big Regional Expansion Wave 2 (Luoyang Longmen + Yangzhou 24-Bridge + Yanyun Pass)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M70 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM71' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m71_wave3_capstone_streaming.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m71_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m71_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m71_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M71_WAVE3_CAPSTONE_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M71_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m71_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m70_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m71-wave3-capstone', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm71_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m71_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm71_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M71 Wave 3 Capstone (Guangzhou Fanfang + Mount Tai 21/21 + Dynamic <=3 GPU Streaming)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M71 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm71_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M71 Wave 3 Capstone (Guangzhou Fanfang + Mount Tai 21/21 + Dynamic <=3 GPU Streaming)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M71 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM72' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m72_empire_transit_chiaroscuro.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m72_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m72_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m72_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M72_EMPIRE_TRANSIT_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M72_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m72_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m71_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m72-empire-transit', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm72_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m72_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm72_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M72 Imperial 21-Region Transit Network (12 Convoys) + Rayleigh Chiaroscuro V3', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M72 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm72_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M72 Imperial 21-Region Transit Network (12 Convoys) + Rayleigh Chiaroscuro V3'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M72 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM73' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m73_botaniq_vegetation_convoy.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m73_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m73_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m73_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M73_BOTANIQ_CONVOY_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M73_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m73_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m72_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m73-botaniq-convoy', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm73_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m73_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm73_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M73 Botaniq 5-Stratum Vegetation Enrichment + Convoy Escort & Arbitrage', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M73 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm73_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M73 Botaniq 5-Stratum Vegetation Enrichment + Convoy Escort & Arbitrage'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M73 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM74' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m74_wind_terrain_ambush.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m74_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m74_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m74_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M74_WIND_TERRAIN_AMBUSH_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M74_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m74_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m73_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m74-wind-terrain-escort', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm74_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m74_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm74_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M74 Wind-Driven Botaniq Sway + Zero-Banding Shanshui Terrain + 4 Seasons & Convoy Ambush Combat', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M74 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm74_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M74 Wind-Driven Botaniq Sway + Zero-Banding Shanshui Terrain + 4 Seasons & Convoy Ambush Combat'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M74 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM75' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m75_horizon_biomech.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m75_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m75_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m75_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M75_HORIZON_BIOMECH_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M75_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m75_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m74_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m75-horizon-biomech', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm75_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m75_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm75_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M75 v39 6.14km Seamless Horizon + v38/ChargenV2 3-Rocker Fluid HM08 Biomechanics', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M75 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm75_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M75 v39 6.14km Seamless Horizon + v38/ChargenV2 3-Rocker Fluid HM08 Biomechanics'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M75 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM76' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m76_celestial_wildlife.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m76_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m76_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m76_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M76_CELESTIAL_WILDLIFE_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M76_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m76_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m75_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m76-celestial-wildlife', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm76_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m76_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm76_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M76 Sculpted Celestial Dragon VFX + 4-Season Atmosphere + Song Cranes & Pond Koi', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M76 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm76_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M76 Sculpted Celestial Dragon VFX + 4-Season Atmosphere + Song Cranes & Pond Koi'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M76 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM77' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m77_wuxia_ultimates_lotus.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m77_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m77_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m77_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M77_WUXIA_ULTIMATES_LOTUS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M77_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m77_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m76_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m77-wuxia-ultimates-lotus', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm77_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m77_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm77_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M77 Sculpted Tianxia Dragons + Beidou Astral Guardian + 24-Petal Song Lotus', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M77 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm77_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M77 Sculpted Tianxia Dragons + Beidou Astral Guardian + 24-Petal Song Lotus'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M77 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM78' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m78_reactive_wildlife_soundscape.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m78_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m78_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m78_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M78_REACTIVE_WILDLIFE_SOUNDSCAPE_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M78_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m78_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m77_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m78-reactive-wildlife-soundscape', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm78_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m78_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm78_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M78 Interactive Reactive Song Wildlife + Multi-Biome 4-Season Spatial Soundscape', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M78 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm78_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M78 Interactive Reactive Song Wildlife + Multi-Biome 4-Season Spatial Soundscape'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M78 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM79' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m79_wuxia_wave2.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m79_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m79_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m79_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M79_WUXIA_WAVE2_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M79_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m79_sota_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m78_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m79-wuxia-wave2', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm79_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m79_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm79_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M79 Sculpted Shaolin Buddha Bell + Emei Frost Lotus + Longquan Jade Flying Swords', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M79 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm79_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M79 Sculpted Shaolin Buddha Bell + Emei Frost Lotus + Longquan Jade Flying Swords'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M79 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
        }
        'ShowcaseM80' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m80_boss_legends.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m80_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m80_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m80_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M80_BOSS_LEGENDS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M80_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m80_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M80_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m80_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m79_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m80-boss-legends', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm80_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m80_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm80_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M80 Six-Tier Wuxia Boss Legends (Jin Yong / Gu Long / Fengyun) + Sekiro & Wukong ACT Combat', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M80 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm80_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M80 Six-Tier Wuxia Boss Legends + Sekiro & Wukong ACT Combat'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M80 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M80 Six-Tier Wuxia Boss Legends + Sekiro & Wukong ACT Combat' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M80 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM81' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m81_squads_lairs.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m81_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m81_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m81_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M81_SQUADS_LAIRS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M81_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m81_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M81_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m81_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m80_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m81-squads-lairs', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm81_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m81_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm81_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M81 Tiered Enemy Squads + Open-World Boss Lairs + Destructible Arena Cover', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M81 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm81_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M81 Tiered Enemy Squads + Open-World Boss Lairs + Destructible Arena Cover'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M81 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M81 Tiered Enemy Squads + Open-World Boss Lairs + Destructible Arena Cover' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M81 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM82' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m82_song_festivals.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m82_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m82_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m82_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M82_SONG_FESTIVALS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M82_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m82_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M82_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m82_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m81_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m82-song-festivals', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm82_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m82_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm82_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M82 Living Song Festival Night Spectacles (River Lanterns + Lantern Boats + Chabaixi Tea Contest + AR7 50/50)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M82 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm82_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M82 Living Song Festival Night Spectacles (River Lanterns + Lantern Boats + Chabaixi Tea Contest + AR7 50/50)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M82 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M82 Living Song Festival Night Spectacles (River Lanterns + Lantern Boats + Chabaixi Tea Contest + AR7 50/50)' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M82 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM83' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m83_citadel_raid.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m83_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m83_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m83_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M83_CITADEL_RAID_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M83_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m83_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M83_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m83_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m82_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m83-citadel-raid', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm83_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m83_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm83_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M83 Stormveil Multi-Storey Citadel Raid + Destructible Balconies + Iron Pagoda Boss + AR7 53/53', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M83 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm83_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M83 Stormveil Multi-Storey Citadel Raid + Destructible Balconies + Iron Pagoda Boss + AR7 53/53'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M83 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M83 Stormveil Multi-Storey Citadel Raid + Destructible Balconies + Iron Pagoda Boss + AR7 53/53' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M83 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM84' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m84_interactive_festivals.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m84_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m84_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m84_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M84_INTERACTIVE_FESTIVALS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M84_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m84_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M84_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m84_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m83_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m84-interactive-festivals', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm84_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m84_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm84_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M84 Interactive Lantern-Boat Boarding + Playable Chabaixi + Custom Wishing Lanterns + AR7 56/56', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M84 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm84_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M84 Interactive Lantern-Boat Boarding + Playable Chabaixi + Custom Wishing Lanterns + AR7 56/56'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M84 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M84 Interactive Lantern-Boat Boarding + Playable Chabaixi + Custom Wishing Lanterns + AR7 56/56' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M84 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM85' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m85_biomech_props_foliage.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m85_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m85_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m85_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M85_BIOMECH_PROPS_FOLIAGE_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M85_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m85_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M85_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m85_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m84_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m85-biomech-props-foliage', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm85_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m85_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm85_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M85 v11/v12 Song Biomechanics + 8 Bone-Socketed Hand Props + Backlit Foliage + u32 PCG Parity + AR7 64/64', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M85 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm85_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M85 v11/v12 Song Biomechanics + 8 Bone-Socketed Hand Props + Backlit Foliage + u32 PCG Parity + AR7 64/64'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M85 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M85 v11/v12 Song Biomechanics + 8 Bone-Socketed Hand Props + Backlit Foliage + u32 PCG Parity + AR7 64/64' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M85 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM86' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m86_anatomy_aegis_hud.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m86_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m86_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m86_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M86_ANATOMY_AEGIS_HUD_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M86_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m86_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M86_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m86_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m85_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m86-anatomy-aegis-hud', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm86_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m86_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm86_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M86 F12 4-Tab Song Resident Anatomy HUD + AEGIS Fixed-Point Joint CBF + FNV-1a LOS Provenance', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M86 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm86_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M86 F12 4-Tab Song Resident Anatomy HUD + AEGIS Fixed-Point Joint CBF + FNV-1a LOS Provenance'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M86 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M86 F12 4-Tab Song Resident Anatomy HUD + AEGIS Fixed-Point Joint CBF + FNV-1a LOS Provenance' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M86 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM87' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m87_interior_gi_shafts.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m87_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m87_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m87_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M87_INTERIOR_GI_SHAFTS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M87_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m87_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M87_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m87_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m86_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m87-interior-gi-shafts', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm87_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m87_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm87_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M87 AFTERLIGHT 5-Bounce 6-Lobe Interior GI + Jimenez IGN Volumetric Shafts + 2K Weathered PBR + AR7 66/66', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M87 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm87_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M87 AFTERLIGHT 5-Bounce 6-Lobe Interior GI + Jimenez IGN Volumetric Shafts + 2K Weathered PBR + AR7 66/66'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M87 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M87 AFTERLIGHT 5-Bounce 6-Lobe Interior GI + Jimenez IGN Volumetric Shafts + 2K Weathered PBR + AR7 66/66' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M87 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM88' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m88_tomb_gi_puzzle.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m88_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m88_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m88_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M88_TOMB_GI_PUZZLE_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M88_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m88_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M88_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m88_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m87_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m88-tomb-gi-puzzle', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm88_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m88_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm88_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M88 Underground Tomb-City AFTERLIGHT 6-Lobe GI + Jimenez IGN Skylight Shafts + 3-Mirror Optical Puzzle + AR7 68/68', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M88 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm88_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M88 Underground Tomb-City AFTERLIGHT 6-Lobe GI + Jimenez IGN Skylight Shafts + 3-Mirror Optical Puzzle + AR7 68/68'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M88 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M88 Underground Tomb-City AFTERLIGHT 6-Lobe GI + Jimenez IGN Skylight Shafts + 3-Mirror Optical Puzzle + AR7 68/68' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M88 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM89' { Invoke-JianghuCastReview }
        'ShowcaseM90' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m90_culinary_mastery.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m90_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m90_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m90_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M90_CULINARY_MASTERY_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M90_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m90_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M90_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m90_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m89_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m90-culinary-mastery', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm90_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m90_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm90_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M90 Song Culinary Mastery 4-Stage Wok-Cooking & Tea-Whisking Loop + Ru-Ware Celadon Tureen + Master Wok Hearth + F12 Tab 2 + AR7 72/72', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M90 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm90_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M90 Song Culinary Mastery 4-Stage Wok-Cooking & Tea-Whisking Loop + Ru-Ware Celadon Tureen + Master Wok Hearth + F12 Tab 2 + AR7 72/72'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M90 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M90 Song Culinary Mastery 4-Stage Wok-Cooking & Tea-Whisking Loop + Ru-Ware Celadon Tureen + Master Wok Hearth + F12 Tab 2 + AR7 72/72' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M90 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM91' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m91_wave4_frontiers.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m91_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m91_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m91_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M91_WAVE4_FRONTIERS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M91_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m91_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M91_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m91_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m90_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m91-wave4-frontiers', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm91_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m91_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm91_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M91 Wave 4 Frontier Expansion (Hengshan Yuelu / Jianmen Pass / Baidi Three Gorges) + 24/24 Regions + 89.3% Atlas + AR7 75/75', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M91 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm91_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M91 Wave 4 Frontier Expansion (Hengshan Yuelu / Jianmen Pass / Baidi Three Gorges) + 24/24 Regions + 89.3% Atlas + AR7 75/75'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M91 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M91 Wave 4 Frontier Expansion (Hengshan Yuelu / Jianmen Pass / Baidi Three Gorges) + 24/24 Regions + 89.3% Atlas + AR7 75/75' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M91 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM92' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m92_banquet_tournament.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m92_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m92_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m92_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M92_BANQUET_TOURNAMENT_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M92_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m92_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M92_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m92_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m91_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m92-banquet-tournament', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm92_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m92_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm92_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M92 Seasonal Song Banquet Tournament (Judge Dais + Heirloom Spice Chest + Companion Synergy + F12 Tab 2 + AR7 77/77)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M92 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm92_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M92 Seasonal Song Banquet Tournament (Judge Dais + Heirloom Spice Chest + Companion Synergy + F12 Tab 2 + AR7 77/77)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M92 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M92 Seasonal Song Banquet Tournament (Judge Dais + Heirloom Spice Chest + Companion Synergy + F12 Tab 2 + AR7 77/77)' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M92 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM93' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m93_world_map_quests.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m93_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m93_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m93_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M93_WORLD_MAP_QUESTS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M93_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m93_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M93_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m93_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m92_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m93-world-map-quests', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm93_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m93_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm93_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M93 Interactive Worldview Map (Tier Filters + 12 Quest Pins + Dynamic Hero Pin + Direct 24-Region Fast-Travel)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M93 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm93_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M93 Interactive Worldview Map (Tier Filters + 12 Quest Pins + Dynamic Hero Pin + Direct 24-Region Fast-Travel)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M93 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M93 Interactive Worldview Map (Tier Filters + 12 Quest Pins + Dynamic Hero Pin + Direct 24-Region Fast-Travel)' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M93 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM94' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m94_wave5a_cities.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m94_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m94_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m94_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M94_WAVE5A_CITIES_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M94_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m94_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M94_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m94_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m93_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m94-wave5a-cities', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm94_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m94_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm94_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M94 Wave 5A Corridor Cities (Jingdezhen Kilns + Wuchang Yellow Crane + Lushan White Deer) + EN-First/ZH-Aux + 93.9% Atlas + AR7 80/80', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M94 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm94_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M94 Wave 5A Corridor Cities (Jingdezhen Kilns + Wuchang Yellow Crane + Lushan White Deer) + EN-First/ZH-Aux + 93.9% Atlas + AR7 80/80'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M94 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M94 Wave 5A Corridor Cities (Jingdezhen Kilns + Wuchang Yellow Crane + Lushan White Deer) + EN-First/ZH-Aux + 93.9% Atlas + AR7 80/80' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M94 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM95' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m95_bounty_board.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m95_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m95_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m95_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M95_BOUNTY_BOARD_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M95_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m95_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M95_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m95_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m94_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m95-bounty-board', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm95_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m95_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm95_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M95 Dynamic Imperial Bounty & Merchant Guild Commission Board (Notice Board + Scale Desk + F12 Telemetry + AR7 82/82)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M95 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm95_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M95 Dynamic Imperial Bounty & Merchant Guild Commission Board (Notice Board + Scale Desk + F12 Telemetry + AR7 82/82)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M95 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M95 Dynamic Imperial Bounty & Merchant Guild Commission Board (Notice Board + Scale Desk + F12 Telemetry + AR7 82/82)' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M95 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'ShowcaseM96' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m96_wave5b_empire_100.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m96_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m96_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m96_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M96_WAVE5B_EMPIRE100_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M96_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m96_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M96_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m96_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m95_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m96-wave5b-empire', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Write-ContactSheet $fdir 'm96_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m96_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm96_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M96 Wave 5B Final Graduation (Bianhe/Cangzhou/Luzhou/Zigong · 100.0% 23/23 Full 3D · 31/31 Regions · AR7 86/86)', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M96 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm96_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M96 Wave 5B Final Graduation (Bianhe/Cangzhou/Luzhou/Zigong · 100.0% 23/23 Full 3D · 31/31 Regions · AR7 86/86)'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M96 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M96 Wave 5B Final Graduation (Bianhe/Cangzhou/Luzhou/Zigong · 100.0% 23/23 Full 3D · 31/31 Regions · AR7 86/86)' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M96 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        { $scenes.ContainsKey($_) } {
            $track = Join-Path $FramesDir 'track_log.jsonl'
            Initialize-CaptureDirectories $RecordVideo $FramesDir $ContactSheet
            $reviewFlag = $scenes[$Action].Flag
            $keyCount = $scenes[$Action].Views
            $grid = $scenes[$Action].Grid
            $sceneArgs = @('run', $reviewProfile, $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", $reviewFlag, '--width', "$Width", '--height', "$Height", '--record-fps', "$RecordFps", '--frames-dir', $FramesDir, '--track-log', $track)
            if ($Preview) {
                $sceneArgs += '--qa-probe-fast'
            } else {
                $sceneArgs += @('--record', $RecordVideo)
            }
            if ($ShowHud) { $sceneArgs += '--show-hud' }
            if ($ReviewControls) { $sceneArgs += '--review-controls' }
            if ($ReviewArtStyle) { $sceneArgs += @('--art-style', $ReviewArtStyle.ToLowerInvariant()) }
            Invoke-Cargo $sceneArgs
            for ($i = 0; $i -lt $keyCount; $i++) {
                $key = Join-Path $FramesDir ('view_{0:d2}.png' -f $i)
                if (-not (Test-Path -LiteralPath $key -PathType Leaf)) { throw "Missing requested keyframe $key" }
            }
            Write-ContactSheet $FramesDir 'view_%02d.png' "scale=480:270:force_original_aspect_ratio=decrease:force_divisible_by=2,pad=480:270:(ow-iw)/2:(oh-ih)/2:color=0x101418,tile=${grid}:padding=4:margin=4:color=0x101418" $ContactSheet
        }
        'ShowcaseM97' {
            $mp4 = if ($RecordVideo) { $RecordVideo } else { Join-Path $repoRoot 'reports\bevy_showcase\jianghu_m97_dual_view_gaps.mp4' }
            $fdir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\raw\bevy_showcase\m97_frames' }
            $sheet = if ($ContactSheet) { $ContactSheet } else { Join-Path $repoRoot 'reports\bevy_showcase\m97_contact_sheet.jpg' }
            $annSheet = Join-Path $repoRoot 'reports\bevy_showcase\m97_annotated_sheet.jpg'
            $qaMd = Join-Path $repoRoot 'reports\bevy_showcase\M97_DUAL_VIEW_GAPS_QA.md'
            $criticMd = Join-Path $repoRoot 'reports\bevy_showcase\M97_SOTA_VISUAL_CRITIC.md'
            $criticJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m97_sota_critic.json'
            $twelveMd = Join-Path $repoRoot 'reports\bevy_showcase\M97_TWELVE_DISCIPLINE_CRITIC.md'
            $twelveJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m97_twelve_discipline_critic.json'
            $trackLog = Join-Path $fdir 'track_log.jsonl'
            $baseDir = Join-Path $repoRoot 'reports\raw\bevy_showcase\m96_frames'
            Initialize-CaptureDirectories $mp4 $fdir $sheet
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--m97-dual-view-gaps', '--width', "$Width", '--height', "$Height", '--record', $mp4, '--record-fps', "$RecordFps", '--frames-dir', $fdir, '--track-log', $trackLog)
            Test-M97Continuity $mp4 $fdir
            Write-ContactSheet $fdir 'm97_%02d.png' 'scale=480:270,tile=4x4:padding=4:margin=4:color=0x101418' $sheet
            if ($ReviewDir) {
                # Same native scene and 900-frame director. Keep review output
                # separate from the full-resolution benchmark and its reports.
                $criticMd = Join-Path $ReviewDir 'm97_critic.md'
                $criticJson = Join-Path $ReviewDir 'm97_critic.json'
                & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm97_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M97 native continuity review'
                if ($LASTEXITCODE -ne 0) { throw "Review critic failed with exit code $LASTEXITCODE" }
                return
            }
            Invoke-Cargo @('build', '--release', $optOff, '-p', 'jianghu_bench')
            $qaJson = Join-Path $repoRoot 'reports\raw\bevy_showcase\m97_unified_qa.json'
            $qaArgs = @((Join-Path $repoRoot 'tools\frame_review_qa.py'), '--frames-dir', $fdir, '--pattern', 'm97_*.png', '--track-log', $trackLog, '--video', $mp4, '--label', 'M97 Dual View-Mode (Project Zomboid ISO Play vs ArchViz Dev [F10]) + Report-70 Gap-Aware Ledger', '--out-md', $qaMd, '--out-json', $qaJson, '--out-sheet', $annSheet, '--strict-gates')
            if (Test-Path -LiteralPath $baseDir) {
                $qaArgs += @('--baseline-dir', $baseDir)
            }
            & $runner @guardOptions python @qaArgs
            if ($LASTEXITCODE -ne 0) { throw "frame_review_qa.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M97 Unified QA report written: $qaMd"
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\sota_visual_critic.py') --frames-dir $fdir --pattern 'm97_*.png' --track-log $trackLog --video $mp4 --out-md $criticMd --out-json $criticJson --label 'M97 Dual View-Mode (Project Zomboid ISO Play vs ArchViz Dev [F10]) + Report-70 Gap-Aware Ledger'
            if ($LASTEXITCODE -ne 0) { throw "sota_visual_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M97 SOTA-Frontier 9-Axis Visual Critic report written: $criticMd"
            $benchExe = Join-Path $repoRoot 'rust\target\release\jianghu_bench.exe'
            & $runner @guardOptions python (Join-Path $repoRoot 'tools\m80_twelve_discipline_critic.py') --qa-json $qaJson --video $mp4 --bench-exe $benchExe --repo-root $repoRoot --label 'M97 Dual View-Mode (Project Zomboid ISO Play vs ArchViz Dev [F10]) + Report-70 Gap-Aware Ledger' --out-md $twelveMd --out-json $twelveJson --strict
            if ($LASTEXITCODE -ne 0) { throw "m80_twelve_discipline_critic.py failed with exit code $LASTEXITCODE" }
            Write-Host "[bevy_dev] M97 12-Discipline Production & Combat Critic report written: $twelveMd"
        }
        'WorldMapShot' {
            $tmpDir = Resolve-JianghuPath (Join-Path $jianghuTemp ('map-shot-' + [guid]::NewGuid().ToString('N')))
            $tmpMp4 = Join-Path $tmpDir 'map.mp4'
            $outDir = if ($FramesDir) { $FramesDir } else { Join-Path $repoRoot 'reports\bevy_showcase' }
            Initialize-CaptureDirectories $tmpMp4 $tmpDir (Join-Path $outDir 'world_map_coverage.png')
            Invoke-Cargo @('run', '--release', $optOff, '-p', 'jianghu_client', '--', '--repo-root', $repoRoot, '--seed', "$Seed", '--population', "$Population", '--world-map-coverage-shot', '--width', "$Width", '--height', "$Height", '--record', $tmpMp4, '--record-fps', '30', '--frames-dir', $tmpDir)
            Copy-Item -LiteralPath (Join-Path $tmpDir 'world_map_coverage.png') -Destination (Join-Path $outDir 'world_map_coverage.png') -Force
            Write-Host "[bevy_dev] Worldview Map Coverage 1080p snapshot written: $(Join-Path $outDir 'world_map_coverage.png')"
        }
    }
} finally {
    if ($pushed) { Pop-Location }
    if ($held) { $lease.ReleaseMutex() }
    $lease.Dispose()
}
