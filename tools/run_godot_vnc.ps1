[CmdletBinding()]
param(
    [ValidateSet("verify", "vnc")]
    [string]$Mode = "verify",
    [ValidateRange(3, 3600)]
    [int]$SessionSeconds = 8,
    [string]$OutDir = "",
    [switch]$AllowDirty
)

$ErrorActionPreference = "Stop"
$repo = (Resolve-Path -LiteralPath (Split-Path -Parent $PSScriptRoot)).Path
$dirty = @(git -C $repo status --porcelain=v1)
if ($dirty.Count -gt 0 -and -not $AllowDirty) {
    throw "Exact-tip evidence requires a clean worktree; pass -AllowDirty only for development debugging."
}
$commit = (git -C $repo rev-parse HEAD).Trim()
$runId = (Get-Date).ToUniversalTime().ToString("yyyyMMddTHHmmssZ")
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $repo "reports/raw/docker_vnc/$runId"
}
$out = [System.IO.Path]::GetFullPath($OutDir)
[System.IO.Directory]::CreateDirectory($out) | Out-Null

$image = "jianghu-godot-vnc:4.6.2"
& docker build --file (Join-Path $repo "tools/docker/godot-vnc/Dockerfile") --tag $image $repo
if ($LASTEXITCODE -ne 0) { throw "Docker image build failed." }

$container = "jianghu-godot-$($Mode)-$($runId.ToLowerInvariant())"
$args = @(
    "run", "--rm", "--name", $container,
    "--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
    "--pids-limit", "256", "--memory", "2g", "--cpus", "2",
    "--mount", "type=bind,src=$repo,dst=/source,readonly",
    "--mount", "type=bind,src=$out,dst=/artifacts",
    "--tmpfs", "/tmp:rw,nosuid,nodev,size=256m",
    "--tmpfs", "/session:rw,nosuid,nodev,size=2g",
    "--env", "JIANGHU_SOURCE_COMMIT=$commit",
    "--env", "JIANGHU_SESSION_SECONDS=$SessionSeconds"
)
if ($Mode -eq "verify") {
    $args += @("--network", "none")
} else {
    $password = [Guid]::NewGuid().ToString("N").Substring(0, 16)
    $args += @(
        "--publish", "127.0.0.1:6080:6080",
        "--env", "JIANGHU_VNC_PASSWORD=$password"
    )
    Write-Host "noVNC: http://127.0.0.1:6080/vnc.html?autoconnect=1&resize=scale"
    Write-Host "One-time VNC password: $password"
}
$args += @($image, $Mode)
& docker @args
if ($LASTEXITCODE -ne 0) { throw "Container verification failed with exit code $LASTEXITCODE." }

$imageId = (& docker image inspect $image --format "{{.Id}}").Trim()
$hostManifest = [ordered]@{
    schema_version = 1
    source_commit = $commit
    dirty_paths_at_start = $dirty
    mode = $Mode
    image = $image
    image_id = $imageId
    docker_version = (& docker version --format "{{.Server.Version}}").Trim()
    output = $out
}
$hostManifest | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $out "host_manifest.json") -Encoding utf8
Write-Host "Artifacts: $out"
