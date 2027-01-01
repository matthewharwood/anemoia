# Compose a review sheet. The input screenshot remains a separate immutable source.
[CmdletBinding()]
param([Parameter(Mandatory)][string] $Plan, [Parameter(Mandatory)][string] $Output)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$planFile = (Resolve-Path -LiteralPath $Plan).Path
$spec = Get-Content -LiteralPath $planFile -Raw -Encoding UTF8 | ConvertFrom-Json
$source = Join-Path (Split-Path -Parent $planFile) $spec.source
$hash = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
if ($hash -ne $spec.sha256) { throw 'The frame does not match the reviewed hash.' }
if ($spec.marks.Count -lt 1 -or $spec.marks.Count -gt 3) { throw 'Use one to three marks per sheet.' }
if ([IO.Path]::GetExtension($Output) -ne '.png') { throw 'Save the sheet to a fresh .png path.' }
$dest = [IO.Path]::GetFullPath($Output)
$photo = [Drawing.Image]::FromFile((Resolve-Path -LiteralPath $source).Path)
$palette = '#FFBE65', '#61E6C6', '#B5C9FF'
$canvas = [Drawing.Bitmap]::new(1280, 940)
$g = [Drawing.Graphics]::FromImage($canvas)
$g.TextRenderingHint = [Drawing.Text.TextRenderingHint]::AntiAliasGridFit
$g.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
function Get-Ink([string]$Hex) { [Drawing.ColorTranslator]::FromHtml($Hex) }
function Draw-Block($x,$y,$w,$h,$color) {
    $ink = [Drawing.SolidBrush]::new((Get-Ink $color))
    try { $g.FillRectangle($ink,[int]$x,[int]$y,[int]$w,[int]$h) } finally { $ink.Dispose() }
}
function Draw-Note($x,$y,$w,$h,[string]$message,$size,$color,[bool]$bold=$false) {
    if ([string]::IsNullOrWhiteSpace($message)) { throw 'A note is empty' }
    $style = if ($bold) { [Drawing.FontStyle]::Bold } else { [Drawing.FontStyle]::Regular }
    $font = [Drawing.Font]::new('Segoe UI',$size,$style,[Drawing.GraphicsUnit]::Pixel)
    $ink = [Drawing.SolidBrush]::new((Get-Ink $color))
    try {
        $area = [Drawing.RectangleF]::new($x,$y,$w,$h)
        $extent = $g.MeasureString($message,$font,[int]$w)
        if ($extent.Height -gt $h -or $extent.Width -gt ($w+1)) {throw "Shorten text to fit the layout ($w x $h): $message"}
        $g.DrawString($message,$font,$ink,$area)
    } finally { $font.Dispose(); $ink.Dispose() }
}
function Get-Bounds($Box) {
    if ($Box.Count -ne 4 -or @($Box | Where-Object { $_ -isnot [int] -and $_ -isnot [long] }).Count) {throw 'Expected integer [left,top,width,height]'}
    # Bound the components before creating a Rectangle. Right and Bottom can overflow Int32.
    if ($Box[0] -lt 0 -or $Box[1] -lt 0 -or $Box[2] -lt 1 -or $Box[3] -lt 1 -or
        $Box[0] -gt $photo.Width - $Box[2] -or $Box[1] -gt $photo.Height - $Box[3]) {
        throw 'A callout extends outside the frame.'
    }
    [Drawing.Rectangle]::new($Box[0],$Box[1],$Box[2],$Box[3])
}
try {
    $g.Clear((Get-Ink '#0D1621'))
    Draw-Note 32 16 1216 28 $spec.label 18 '#6AE5C8' $true
    Draw-Note 30 46 1216 50 $spec.headline 32 '#F5F6F9' $true
    $s = [Math]::Min(812.0 / $photo.Width,513.0 / $photo.Height)
    $w = [int]($s * $photo.Width)
    $h = [int]($s * $photo.Height)
    $left = [int](32+(812-$w)/2)
    $top = [int](112+(513-$h)/2)
    Draw-Block 32 112 812 513 '#070E15'
    $g.DrawImage($photo,[Drawing.Rectangle]::new($left,$top,$w,$h))
    $i = 0
    foreach ($item in $spec.marks) {
        $r = Get-Bounds $item.box
        $x = [int]($left + $s * $r.X)
        $y = [int]($top + $s * $r.Y)
        $rw = [int]($s * $r.Width)
        $rh = [int]($s * $r.Height)
        $color = $palette[$i]
        foreach ($width in 6,3) {
            $ink = if ($width -eq 6) {'#08101C'} else {$color}
            $pen = [Drawing.Pen]::new((Get-Ink $ink),$width)
            try { $g.DrawRectangle($pen,$x,$y,$rw,$rh) } finally { $pen.Dispose() }
        }
        $tagX = if ($x + $rw + 35 -le $left + $w) { $x + $rw + 4 } else { $x - 33 }
        $tagX = [Math]::Max(2,$tagX)
        $tagY = [Math]::Min(596,[Math]::Max(108,[int]($y+($rh-29)/2)))
        $n = [string]($i+1)
        Draw-Block $tagX $tagY 29 29 $color
        Draw-Note ($tagX+6) ($tagY+1) 23 28 $n 19 '#08101C' $true
        $base = 112 + $i * 174
        Draw-Block 870 $base 378 165 '#182534'
        Draw-Block 870 $base 4 165 $color
        Draw-Note 886 ($base+12) 348 32 "$n   $($item.title)" 21 $color $true
        Draw-Note 886 ($base+50) 348 109 $item.note 18 '#F5F6F9'
        $i++
    }
    $detail = Get-Bounds $spec.detail
    $zoom = [int][Math]::Min(4,[Math]::Floor([Math]::Min(802.0 / $detail.Width,190.0 / $detail.Height)))
    if ($zoom -lt 1) { throw 'Choose a detail up to 802 by 190 source pixels.' }
    Draw-Block 32 648 812 207 '#070E15'
    $dw = $detail.Width * $zoom
    $dh = $detail.Height * $zoom
    $d = [Drawing.Rectangle]::new([int](438-$dw/2),[int](751-$dh/2),$dw,$dh)
    $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
    $g.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::Half
    $g.DrawImage($photo,$d,$detail,[Drawing.GraphicsUnit]::Pixel)
    Draw-Note 870 652 378 32 "DETAIL  /  $($zoom)× SOURCE PIXELS" 17 '#FFBE65' $true
    Draw-Note 870 691 378 156 $spec.check 19 '#F5F6F9'
    Draw-Block 32 875 1216 1 '#3B5065'
    Draw-Note 32 892 1216 34 "$($spec.context)    /    $($photo.Width)×$($photo.Height)    /    Frame $($hash.Substring(0,12))" 17 '#BFD1E1'
    $stream = [IO.File]::Open($dest,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try { $canvas.Save($stream,[Drawing.Imaging.ImageFormat]::Png) } finally { $stream.Dispose() }
} finally { $g.Dispose(); $canvas.Dispose(); $photo.Dispose() }
if ((Get-FileHash -LiteralPath $source).Hash -ne $hash) {throw 'Source changed while drawing. Discard the result.'}
[pscustomobject]@{path=$dest; sha256=(Get-FileHash -LiteralPath $dest).Hash; bytes=(Get-Item -LiteralPath $dest).Length; original=$hash} | ConvertTo-Json
