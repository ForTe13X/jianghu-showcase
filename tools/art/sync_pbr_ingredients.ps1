param(
    [string]$SourceKits = 'E:\Dev\Bevy\survival-lab-audit\bevy-survival-lab\assets\kits'
)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$dstRoot = Join-Path $repoRoot 'rust\assets\pbr'
$dstProps = Join-Path $dstRoot 'props'
New-Item -ItemType Directory -Path $dstRoot -Force | Out-Null
New-Item -ItemType Directory -Path $dstProps -Force | Out-Null

$groups = @(
    # Terrain, grass, loam, forest litter & meadow carpets
    @{ Sub = 'surfaces'; Stem = 'grass_ground'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'regional-cut-turf'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'regional-pasture'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'forest_floor'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'woodland211-floor'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'natural-forest-litter'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'natural-dry-loam'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'brown_mud_dry'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'sandy_gravel'; Suffixes = @('Diffuse','nor_gl','arm') },
    # Stonework, weathered cobble setts, timber flooring, limewash & tiled roofs
    @{ Sub = 'surfaces'; Stem = 'park-setts'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'yard-drain-stone'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'tower-dressed-stone'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'corner-clay-setts'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'yard-graded-stone'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'residential-limestone'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'upper-limewash'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'weathered_plank_siding'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'library138-reading-oak'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'wood_floor'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'upper-strip-oak'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'auditorium-plaster'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'roof_tiles'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'roof_slates_02'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'red_brick_03'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'door-timber'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'surfaces'; Stem = 'water'; Suffixes = @('nor_gl') },
    # Shared classical PBR textiles, timbers, ceramics & metals
    @{ Sub = 'shared_pbr'; Stem = 'aged-wood'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'shared_pbr'; Stem = 'oak-timber'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'shared_pbr'; Stem = 'linen-fabric'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'shared_pbr'; Stem = 'leather'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'shared_pbr'; Stem = 'porcelain'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'shared_pbr'; Stem = 'bare-steel'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'shared_pbr'; Stem = 'brass'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'shared_pbr'; Stem = 'copper'; Suffixes = @('Diffuse','nor_gl','arm') },
    # Botanical alpha-masked branch spray cards & full tree bark triples
    @{ Sub = 'vegetation'; Stem = 'oak-spray'; Suffixes = @('','nor_gl','arm') },
    @{ Sub = 'vegetation'; Stem = 'birch-spray'; Suffixes = @('','nor_gl','arm') },
    @{ Sub = 'vegetation'; Stem = 'oak'; Suffixes = @('bark','normal','arm') },
    @{ Sub = 'vegetation'; Stem = 'birch'; Suffixes = @('bark','normal','arm') },
    @{ Sub = 'vegetation'; Stem = 'woodland-bough'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'vegetation'; Stem = 'prairie-understory'; Suffixes = @('Diffuse','nor_gl','arm') },
    # Scanned PBR weathering decals (curb grime, fallen leaves, moss, dampness, cart mud, wet puddles)
    @{ Sub = 'decals'; Stem = 'curb-gutter-dirt-01'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'curb-gutter-dirt-02'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'leaf-scatter-01'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'leaf-scatter-02'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'plinth-moss-01'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'plinth-moss-02'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'plinth-damp-01'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'mud-track-01'; Suffixes = @('Diffuse','nor_gl','arm') },
    @{ Sub = 'decals'; Stem = 'puddle-01'; Suffixes = @('Diffuse','nor_gl','arm') }
)

$copied = 0
[Int64]$bytes = 0
foreach ($g in $groups) {
    foreach ($suf in $g.Suffixes) {
        $fname = if ($suf -eq '') { "$($g.Stem).ktx2" } else { "$($g.Stem)-$suf.ktx2" }
        $src = Join-Path (Join-Path $SourceKits $g.Sub) $fname
        if (Test-Path -LiteralPath $src) {
            $dst = Join-Path $dstRoot $fname
            Copy-Item -LiteralPath $src -Destination $dst -Force
            $bytes += (Get-Item -LiteralPath $dst).Length
            $copied++
        } else {
            Write-Warning "Missing optional texture: $src"
        }
    }
}

# Curated classical CC0/original textured interior & dockside GLBs (see kits/README.md)
# Also mirror the exact `../shared_pbr/*.ktx2` textures referenced by those glTF relative URIs.
$classicalProps = @('market-crates.glb', 'gallery-stoneware.glb', 'marsh-rug.glb', 'river-print.glb')
$propCount = 0
foreach ($pf in $classicalProps) {
    $src = Join-Path (Join-Path $SourceKits 'models') $pf
    if (Test-Path -LiteralPath $src) {
        $dst = Join-Path $dstProps $pf
        Copy-Item -LiteralPath $src -Destination $dst -Force
        $bytes += (Get-Item -LiteralPath $dst).Length
        $propCount++
    }
}
$dstShared = Join-Path $dstRoot 'shared_pbr'
New-Item -ItemType Directory -Path $dstShared -Force | Out-Null
$sharedDeps = @(
    'aged-wood-Diffuse.ktx2','aged-wood-nor_gl.ktx2','aged-wood-arm.ktx2',
    'linen-fabric-Diffuse.ktx2','linen-fabric-nor_gl.ktx2','linen-fabric-arm.ktx2',
    'bare-steel-Diffuse.ktx2','bare-steel-nor_gl.ktx2','bare-steel-arm.ktx2',
    'concrete-Diffuse.ktx2','concrete-nor_gl.ktx2','concrete-arm.ktx2',
    'emb_e115ea36d628.ktx2','emb_578cb4c768d2.ktx2','emb_ac850e7ca92b.ktx2',
    'emb_719422b83cc2-nor_gl.ktx2','emb_ad48502dfb24.ktx2'
)
foreach ($sf in $sharedDeps) {
    $src = Join-Path (Join-Path $SourceKits 'shared_pbr') $sf
    if (Test-Path -LiteralPath $src) {
        $dst = Join-Path $dstShared $sf
        Copy-Item -LiteralPath $src -Destination $dst -Force
        $bytes += (Get-Item -LiteralPath $dst).Length
        $copied++
    } else {
        Write-Warning "Missing shared_pbr dependency: $src"
    }
}
Write-Host ("Synced {0} KTX2 PBR files + {1} curated classical GLBs ({2:N1} MB total) -> {3}" -f $copied, $propCount, ($bytes / 1MB), $dstRoot)
