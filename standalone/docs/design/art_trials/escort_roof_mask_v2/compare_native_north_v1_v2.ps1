$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$v1Path = Join-Path $PSScriptRoot '..\escort_whole_region_v1\escort_whole_v1_north.png'
$v2Path = Join-Path $PSScriptRoot 'escort_whole_v2_north.png'
$v1 = [System.Drawing.Bitmap]::new((Resolve-Path $v1Path).Path)
$v2 = [System.Drawing.Bitmap]::new((Resolve-Path $v2Path).Path)
try {
    if ($v1.Width -ne 1280 -or $v1.Height -ne 720 -or $v2.Width -ne 1280 -or $v2.Height -ne 720) {
        throw 'Expected aligned 1280x720 native north captures'
    }
    $changed = 0
    foreach ($y in 0..719) {
        foreach ($x in 0..1279) {
            if ($v1.GetPixel($x,$y).ToArgb() -ne $v2.GetPixel($x,$y).ToArgb()) { $changed++ }
        }
    }
    if ($changed -eq 0) { throw 'V2 north capture did not change any pixel from V1' }
    $boxes = @(
        @{ Name='high roof interior'; X0=285; X1=402; Y0=14; Y1=52 },
        @{ Name='left wing roof'; X0=95; X1=205; Y0=85; Y1=125 },
        @{ Name='right wing roof'; X0=482; X1=593; Y0=85; Y1=125 }
    )
    $protected = @()
    foreach ($box in $boxes) {
        # project.godot uses a 640x360 canvas stretched to 1280x720. The
        # north camera is centered at (1024,415) with zoom 0.85.
        $sx0 = [math]::Ceiling(640 + ((680 + $box.X0 - 1024) * 1.7)) + 2
        $sx1 = [math]::Floor(640 + ((680 + $box.X1 - 1024) * 1.7)) - 2
        $sy0 = [math]::Ceiling(360 + ((384 + $box.Y0 - 415) * 1.7)) + 2
        $sy1 = [math]::Floor(360 + ((384 + $box.Y1 - 415) * 1.7)) - 2
        $diff = 0
        foreach ($y in $sy0..$sy1) {
            foreach ($x in $sx0..$sx1) {
                if ($v1.GetPixel($x,$y).ToArgb() -ne $v2.GetPixel($x,$y).ToArgb()) { $diff++ }
            }
        }
        $protected += [ordered]@{ name=$box.Name; screen_rect=@($sx0,$sy0,$sx1,$sy1); changed_pixels=$diff }
        if ($diff -ne 0) { throw "Protected $($box.Name) changed in native capture: $diff pixels" }
    }
    $result = [ordered]@{ v1_sha256=(Get-FileHash -LiteralPath $v1Path -Algorithm SHA256).Hash; v2_sha256=(Get-FileHash -LiteralPath $v2Path -Algorithm SHA256).Hash; total_changed_pixels=$changed; protected_roof_boxes=$protected }
    $result | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $PSScriptRoot 'north_native_pixel_receipt.json') -Encoding utf8
    $result | ConvertTo-Json -Depth 4
} finally {
    $v1.Dispose()
    $v2.Dispose()
}
