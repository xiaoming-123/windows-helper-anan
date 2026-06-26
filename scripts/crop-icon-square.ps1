# 将 PNG 居中裁剪为正方形，供 tauri icon 使用
param(
  [string]$Src = "src-tauri/icons/icon.png",
  [string]$Dst = "src-tauri/icons/icon-square.png"
)

Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile((Resolve-Path $Src))
$size = [Math]::Min($img.Width, $img.Height)
$x = [int](($img.Width - $size) / 2)
$y = [int](($img.Height - $size) / 2)
$bmp = New-Object System.Drawing.Bitmap $size, $size
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$srcRect = New-Object System.Drawing.Rectangle $x, $y, $size, $size
$dstRect = New-Object System.Drawing.Rectangle 0, 0, $size, $size
$g.DrawImage($img, $dstRect, $srcRect, [System.Drawing.GraphicsUnit]::Pixel)
$bmp.Save((Join-Path (Get-Location) $Dst), [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose()
$bmp.Dispose()
$img.Dispose()
Write-Host "Cropped to ${size}x${size} -> $Dst"
