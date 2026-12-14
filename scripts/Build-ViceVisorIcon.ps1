# To regenerate the shared sprite sheet and both current launcher icons, run
# node scripts/Build-ViceVisorToon.cjs. This alternative renders the SVG with Chrome.
# The output directory is for review. The launcher still refers to the historical
# filename ViceVisor-Sunset.ico so older desktop shortcuts keep working.
# This script leaves the desktop, repository assets and active Chrome profile alone.
#requires -Version 7.0
[CmdletBinding()]
param(
    [string] $SvgPath = (Join-Path $PSScriptRoot '..\docs\vice-visor-helmet.svg'),
    [string] $OutputDirectory = (Join-Path $PSScriptRoot '..\target\vice-visor\icon'),
    [string] $ChromePath = (Join-Path $env:ProgramFiles 'Google\Chrome\Application\chrome.exe')
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$svg = (Get-Item -LiteralPath $SvgPath).FullName
$chrome = (Get-Item -LiteralPath $ChromePath).FullName
$out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)

function ConvertTo-IconFrame([System.Drawing.Bitmap] $Source, [int] $Size) {
    $bmp = [Drawing.Bitmap]::new($Size, $Size, [Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $graphics = [Drawing.Graphics]::FromImage($bmp)
    $attributes = [Drawing.Imaging.ImageAttributes]::new()
    $stream = [IO.MemoryStream]::new()
    try {
        $graphics.CompositingMode = [Drawing.Drawing2D.CompositingMode]::SourceCopy
        $graphics.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $graphics.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $attributes.SetWrapMode([Drawing.Drawing2D.WrapMode]::TileFlipXY)
        $area = [Drawing.Rectangle]::new(0, 0, $Size, $Size)
        $graphics.DrawImage($Source, $area, 0, 0, $Source.Width, $Source.Height, [Drawing.GraphicsUnit]::Pixel, $attributes)
        $graphics.Flush()
        # Verify each image has both artwork and a transparent background.
        $lock = $bmp.LockBits($area, [Drawing.Imaging.ImageLockMode]::ReadOnly, $bmp.PixelFormat)
        try {
            $pixels = [byte[]]::new($Size * $Size * 4)
            [Runtime.InteropServices.Marshal]::Copy($lock.Scan0, $pixels, 0, $pixels.Length)
        } finally { $bmp.UnlockBits($lock) }
        $clear = $paint = $false
        for ($i = 3; $i -lt $pixels.Length; $i += 4) {
            if (!$pixels[$i]) { $clear = $true }
            if ($pixels[$i] -gt 127) { $paint = $true }
            if ($clear -and $paint) { break }
        }
        if (!$clear -or !$paint) { throw "Invalid transparency or missing artwork at $Size px" }
        if ($Size -ge 256) {
            $bmp.Save($stream, [Drawing.Imaging.ImageFormat]::Png)
        } else {
            # Match the desktop launcher's older Windows resource format.
            # BITMAPINFOHEADER, bottom-up BGRA, then a 1-bit AND mask.
            $writer = [IO.BinaryWriter]::new($stream, [Text.Encoding]::ASCII, $true)
            try {
                $writer.Write([int]40)
                $writer.Write($Size)
                $writer.Write([int]($Size * 2))
                $writer.Write([uint16]1)
                $writer.Write([uint16]32)
                $writer.Write([int]0)
                $writer.Write($pixels.Length)
                $writer.Write([byte[]]::new(16))
                $stride = [int]([Math]::Ceiling($Size / 32.0) * 4)
                $mask = [byte[]]::new($stride * $Size)
                for ($row = 0; $row -lt $Size; $row++) {
                    $start = ($Size - 1 - $row) * $Size * 4
                    $writer.Write($pixels, $start, ($Size * 4))
                    for ($x = 0; $x -lt $Size; $x++) {
                        if (!$pixels[$start + 4 * $x + 3]) {
                            $mask[$row * $stride + ($x -shr 3)] = $mask[$row * $stride + ($x -shr 3)] -bor (128 -shr ($x % 8))
                        }
                    }
                }
                $writer.Write($mask)
            } finally { $writer.Dispose() }
        }
        return ,$stream.ToArray()
    } finally {
        $stream.Dispose()
        $attributes.Dispose()
        $graphics.Dispose()
        $bmp.Dispose()
    }
}

$leaf = 'ViceVisorIcon-' + [guid]::NewGuid().ToString('N')
$temp = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$work = Join-Path $temp $leaf
[void][IO.Directory]::CreateDirectory($work)
try {
    # A data URL inside an image keeps the SVG self-contained. Render once at
    # 4x its natural size, avoiding the browser's minimum viewport at 16px.
    $data = [Convert]::ToBase64String([IO.File]::ReadAllBytes($svg))
    $page = Join-Path $work 'icon.html'
    $shot = Join-Path $work 'raster.png'
    $html = '<!doctype html><style>body{margin:0}img{display:block;width:1024px;height:1024px}</style><img src="data:image/svg+xml;base64,' + $data + '">'
    [IO.File]::WriteAllText($page, $html)
    $options = @(
        '--headless', '--disable-gpu', '--disable-background-networking',
        '--disable-sync', '--no-first-run', '--no-default-browser-check',
        '--disable-extensions', '--disable-component-update', '--hide-scrollbars',
        '--default-background-color=00000000', '--force-device-scale-factor=1',
        '--window-size=1024,1024', ('--user-data-dir="' + $work + '\profile"'),
        ('--screenshot="' + $shot + '"'), ([uri]$page).AbsoluteUri
    )
    $proc = Start-Process -FilePath $chrome -ArgumentList $options -WindowStyle Hidden -PassThru -Wait
    if ($proc.ExitCode -ne 0 -or !(Test-Path -LiteralPath $shot)) {
        throw "Headless Chrome failed (exit code $($proc.ExitCode))"
    }
    $sizes = @(16, 20, 24, 32, 40, 48, 64, 96, 128, 256)
    $frames = @{}
    $source = [Drawing.Bitmap]::new($shot)
    try {
        if ($source.Width -ne 1024 -or $source.Height -ne 1024) { throw 'Unexpected screenshot dimensions' }
        foreach ($size in ($sizes + 512)) { $frames[$size] = ConvertTo-IconFrame $source $size }
    } finally { $source.Dispose() }

    # Windows ICO directory with transparent 32-bit images.
    $stream = [IO.MemoryStream]::new()
    $writer = [IO.BinaryWriter]::new($stream)
    try {
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]$sizes.Count)
        $offset = 6 + 16 * $sizes.Count
        foreach ($size in $sizes) {
            $dimension = [byte]($size % 256) # zero denotes 256 px
            $writer.Write($dimension)
            $writer.Write($dimension)
            $writer.Write([uint16]0)
            $writer.Write([uint16]1)
            $writer.Write([uint16]32)
            $writer.Write([uint32]$frames[$size].Length)
            $writer.Write([uint32]$offset)
            $offset += $frames[$size].Length
        }
        foreach ($size in $sizes) { $writer.Write([byte[]]$frames[$size]) }
        $writer.Flush()
        $ico = $stream.ToArray()
        if ($ico.Length -ne $offset) { throw 'Invalid ICO frame offsets' }
    } finally {
        $writer.Dispose()
        $stream.Dispose()
    }
    [void][IO.Directory]::CreateDirectory($out)
    $pngPath = Join-Path $out 'vice-visor-icon.png'
    $icoPath = Join-Path $out 'ViceVisor-Helmet.ico'
    [IO.File]::WriteAllBytes($pngPath, $frames[512])
    [IO.File]::WriteAllBytes($icoPath, $ico)
    Get-Item -LiteralPath $pngPath, $icoPath
} finally {
    $actual = (Resolve-Path -LiteralPath $work).ProviderPath
    if ($actual -eq [IO.Path]::Combine($temp, $leaf) -and $leaf -match '^ViceVisorIcon-[a-f0-9]{32}$') {
        Remove-Item -LiteralPath $actual -Recurse -Force
    }
}
