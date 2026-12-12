$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..\..')).Path
$sourcePath = Join-Path $root 'labs\skeleton_lab\assets\encounter_tiles\escort_yard_wilderness_688x384.png'
$oldMaskPath = Join-Path $root 'docs\design\art_trials\escort_v1_macro\ESCORT_NORTH_ROOF_MATTE.png'
$newMaskPath = Join-Path $PSScriptRoot 'ESCORT_NORTH_ROOF_MATTE_V2.png'
$cutoutPath = Join-Path $PSScriptRoot 'escort_roof_cutout_v2.png'
$sourceHash = (Get-FileHash -LiteralPath $sourcePath -Algorithm SHA256).Hash
if ($sourceHash -ne 'FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782') {
    throw "Approved source hash changed: $sourceHash"
}
$source = [System.Drawing.Bitmap]::new($sourcePath)
$oldMask = [System.Drawing.Bitmap]::new($oldMaskPath)
$newMask = [System.Drawing.Bitmap]::new($newMaskPath)
$cutout = [System.Drawing.Bitmap]::new($cutoutPath)
try {
    foreach ($bitmap in @($source, $oldMask, $newMask, $cutout)) {
        if ($bitmap.Width -ne 688 -or $bitmap.Height -ne 384) { throw 'Image dimension mismatch' }
    }
    $inherited = 0
    $added = 0
    $preserved = 0
    $transparent = 0
    $roofBoxes = @(
        @{ Name = 'high-roof core'; X0 = 275; X1 = 412; Y0 = 8; Y1 = 55 },
        @{ Name = 'left-wing roof'; X0 = 95; X1 = 205; Y0 = 85; Y1 = 125 },
        @{ Name = 'right-wing roof'; X0 = 482; X1 = 593; Y0 = 85; Y1 = 125 }
    )
    foreach ($y in 0..383) {
        foreach ($x in 0..687) {
            $s = $source.GetPixel($x, $y)
            $o = $oldMask.GetPixel($x, $y)
            $m = $newMask.GetPixel($x, $y)
            $c = $cutout.GetPixel($x, $y)
            if ($m.A -ne 255 -or ($m.R -ne 0 -and $m.R -ne 255) -or $m.G -ne $m.R -or $m.B -ne $m.R) {
                throw "Non-binary mask pixel at $x,$y"
            }
            if ($o.R -eq 255 -and $m.R -ne 255) { throw "Old white mask lost at $x,$y" }
            if ($o.R -eq 255) { $inherited++ }
            if ($o.R -eq 0 -and $m.R -eq 255) {
                $added++
                $sky = ($s.R -eq 153 -and $s.G -eq 164 -and $s.B -eq 172) -or
                       ($s.R -eq 136 -and $s.G -eq 146 -and $s.B -eq 151)
                $upper = ($y -le 43) -or ($y -le 71 -and $x -ge 205 -and $x -le 485)
                if (-not ($sky -and $upper)) { throw "Added non-sky or lower pixel at $x,$y" }
            }
            if ($m.R -eq 0) {
                $preserved++
                if ($c.ToArgb() -ne $s.ToArgb()) { throw "Protected source pixel changed at $x,$y" }
            } else {
                $transparent++
                if ($c.A -ne 0) { throw "Sky pixel remains opaque at $x,$y" }
            }
            if ($y -ge 174 -and $m.R -ne 0) { throw "Lower source became replaceable at $x,$y" }
            foreach ($box in $roofBoxes) {
                if ($x -ge $box.X0 -and $x -le $box.X1 -and $y -ge $box.Y0 -and $y -le $box.Y1 -and $m.R -ne 0) {
                    throw "Protected $($box.Name) pixel masked at $x,$y"
                }
            }
        }
    }
    if ($inherited -ne 20780 -or $added -ne 3770 -or $transparent -ne 24550) {
        throw "Unexpected mask counts inherited=$inherited added=$added transparent=$transparent"
    }
    $receipt = [ordered]@{
        source_sha256 = $sourceHash
        old_mask_sha256 = (Get-FileHash -LiteralPath $oldMaskPath -Algorithm SHA256).Hash
        new_mask_sha256 = (Get-FileHash -LiteralPath $newMaskPath -Algorithm SHA256).Hash
        cutout_sha256 = (Get-FileHash -LiteralPath $cutoutPath -Algorithm SHA256).Hash
        dimensions = '688x384'
        inherited_white_pixels = $inherited
        added_upper_sky_pixels = $added
        exact_preserved_rgba_pixels = $preserved
        transparent_pixels = $transparent
        protected_roof_boxes = @($roofBoxes.Name)
    }
    $receipt | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath (Join-Path $PSScriptRoot 'roof_mask_v2_pixel_receipt.json') -Encoding utf8
    $receipt | ConvertTo-Json -Depth 3
} finally {
    $source.Dispose()
    $oldMask.Dispose()
    $newMask.Dispose()
    $cutout.Dispose()
}
