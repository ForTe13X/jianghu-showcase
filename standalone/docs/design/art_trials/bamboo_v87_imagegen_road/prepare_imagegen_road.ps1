Add-Type -AssemblyName System.Drawing

$trialDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$sourcePath = Join-Path $trialDir 'imagegen_road_proposal.png'
$source = [System.Drawing.Bitmap]::new($sourcePath)
try {
    foreach ($size in @(64, 128)) {
        $target = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
        try {
            $graphics = [System.Drawing.Graphics]::FromImage($target)
            try {
                $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
                $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::None
                $graphics.DrawImage($source, [System.Drawing.Rectangle]::new(0, 0, $size, $size))
            } finally {
                $graphics.Dispose()
            }
            $target.Save((Join-Path $trialDir "imagegen_road_${size}.png"), [System.Drawing.Imaging.ImageFormat]::Png)
        } finally {
            $target.Dispose()
        }
    }
} finally {
    $source.Dispose()
}
