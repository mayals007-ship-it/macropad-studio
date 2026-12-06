Add-Type -AssemblyName System.Drawing

$out = Join-Path $PSScriptRoot "..\src-tauri\icons"
New-Item -ItemType Directory -Force -Path $out | Out-Null

function New-PadIcon([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap -ArgumentList $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::FromArgb(11, 15, 20))

    $m = [Math]::Max(1, [int]($size * 0.06))
    $panel = New-Object System.Drawing.Rectangle -ArgumentList $m, $m, ($size - 2 * $m), ($size - 2 * $m)
    $r = [Math]::Max(2, [int]($size * 0.22))
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $r * 2
    $path.AddArc($panel.X, $panel.Y, $d, $d, 180, 90)
    $path.AddArc($panel.Right - $d, $panel.Y, $d, $d, 270, 90)
    $path.AddArc($panel.Right - $d, $panel.Bottom - $d, $d, $d, 0, 90)
    $path.AddArc($panel.X, $panel.Bottom - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    $panelBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush -ArgumentList $panel, ([System.Drawing.Color]::FromArgb(30, 41, 59)), ([System.Drawing.Color]::FromArgb(13, 20, 32)), 90
    $g.FillPath($panelBrush, $path)

    $kw = [int]($size * 0.52)
    $kh = [int]($size * 0.44)
    $kx = [int](($size - $kw) / 2)
    $ky = [int]($size * 0.34)
    $keyRect = New-Object System.Drawing.Rectangle -ArgumentList $kx, $ky, $kw, $kh
    $kr = [Math]::Max(2, [int]($size * 0.10))
    $keyPath = New-Object System.Drawing.Drawing2D.GraphicsPath
    $kd = $kr * 2
    $keyPath.AddArc($keyRect.X, $keyRect.Y, $kd, $kd, 180, 90)
    $keyPath.AddArc($keyRect.Right - $kd, $keyRect.Y, $kd, $kd, 270, 90)
    $keyPath.AddArc($keyRect.Right - $kd, $keyRect.Bottom - $kd, $kd, $kd, 0, 90)
    $keyPath.AddArc($keyRect.X, $keyRect.Bottom - $kd, $kd, $kd, 90, 90)
    $keyPath.CloseFigure()
    $keyBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush -ArgumentList $keyRect, ([System.Drawing.Color]::FromArgb(255, 255, 255)), ([System.Drawing.Color]::FromArgb(203, 213, 225)), 90
    $g.FillPath($keyBrush, $keyPath)

    $barHeight = [Math]::Max(1, [int]($size * 0.055))
    $barRect = New-Object System.Drawing.Rectangle -ArgumentList $kx, ($ky + [int]($kh * 0.12)), $kw, $barHeight
    $barBrush = New-Object System.Drawing.SolidBrush -ArgumentList ([System.Drawing.Color]::FromArgb(34, 211, 238))
    $g.FillRectangle($barBrush, $barRect)

    $ring = [Math]::Max(2, [int]($size * 0.10))
    $ringPen = New-Object System.Drawing.Pen -ArgumentList ([System.Drawing.Color]::FromArgb(34, 211, 238)), ([Math]::Max(1, [int]($size * 0.025)))
    $g.DrawEllipse($ringPen, ($size - $ring * 2 - $m), ($size - $ring * 2 - $m), ($ring * 2), ($ring * 2))

    $g.Dispose()
    return $bmp
}

$sizes = @(16, 32, 48, 128, 256)
$pngData = @{}
foreach ($s in $sizes) {
    $bmp = New-PadIcon $s
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngData[$s] = $ms.ToArray()
    $ms.Dispose()
    $bmp.Dispose()
}

[System.IO.File]::WriteAllBytes((Join-Path $out "32x32.png"), $pngData[32])
[System.IO.File]::WriteAllBytes((Join-Path $out "128x128.png"), $pngData[128])
[System.IO.File]::WriteAllBytes((Join-Path $out "128x128@2x.png"), $pngData[256])

$icoSizes = @(16, 32, 48, 128, 256)
$ms = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter($ms)
$bw.Write([UInt16]0)
$bw.Write([UInt16]1)
$bw.Write([UInt16]$icoSizes.Count)
$offset = 6 + 16 * $icoSizes.Count
foreach ($s in $icoSizes) {
    $bytes = $pngData[$s]
    $dim = if ($s -ge 256) { 0 } else { $s }
    $bw.Write([byte]$dim)
    $bw.Write([byte]$dim)
    $bw.Write([byte]0)
    $bw.Write([byte]0)
    $bw.Write([UInt16]1)
    $bw.Write([UInt16]32)
    $bw.Write([UInt32]$bytes.Length)
    $bw.Write([UInt32]$offset)
    $offset += $bytes.Length
}
foreach ($s in $icoSizes) {
    $bw.Write($pngData[$s])
}
$bw.Flush()
[System.IO.File]::WriteAllBytes((Join-Path $out "icon.ico"), $ms.ToArray())
$bw.Dispose()
$ms.Dispose()

Write-Host "Icons written to $out"
Get-ChildItem $out | Select-Object Name, Length
