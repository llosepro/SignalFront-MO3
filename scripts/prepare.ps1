param([string]$UpstreamPath)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$revision = 'c8d41391a83e91e8960efb060bab48d730949993'
$files = Get-Content -Raw (Join-Path $PSScriptRoot 'assets.json') | ConvertFrom-Json
foreach ($prop in $files.PSObject.Properties) {
    $path = $prop.Name
    $dest = Join-Path $root $path
    if (Test-Path -LiteralPath $dest) {
        if ((Get-FileHash -LiteralPath $dest).Hash -eq $prop.Value) { continue }
        throw "Existing file differs, please back it up first: $path"
    }
    [void][IO.Directory]::CreateDirectory((Split-Path $dest -Parent))
    $tmp = [IO.Path]::GetTempFileName()
    try {
        if ($UpstreamPath) {
            Copy-Item -LiteralPath (Join-Path $UpstreamPath $path) -Destination $tmp
        } else {
            Write-Host "Preparing $path"
            Invoke-WebRequest -UseBasicParsing -Uri "https://raw.githubusercontent.com/YuriPlanet/vera20k/$revision/$path" -OutFile $tmp
        }
        if ((Get-FileHash -LiteralPath $tmp).Hash -ne $prop.Value) { throw "SHA-256 mismatch: $path" }
        [IO.File]::Copy($tmp,$dest,$false)
    } finally { [IO.File]::Delete($tmp) }
}

# Draw the fork's own mark locally, independent of the upstream artwork.
Add-Type -AssemblyName System.Drawing
$img = [Drawing.Bitmap]::new(128,128)
$graphics = [Drawing.Graphics]::FromImage($img)
$pen = [Drawing.Pen]::new([Drawing.Color]::FromArgb(53,233,201),12)
$buffer = [IO.MemoryStream]::new()
try {
    $graphics.SmoothingMode = 'AntiAlias'
    $graphics.Clear([Drawing.Color]::FromArgb(9,25,40))
    $graphics.DrawLines($pen,[Drawing.Point[]]@(
        [Drawing.Point]::new(21,98),[Drawing.Point]::new(21,30),
        [Drawing.Point]::new(64,74),[Drawing.Point]::new(107,30),[Drawing.Point]::new(107,98)
    ))
    $img.Save($buffer,[Drawing.Imaging.ImageFormat]::Png)
    $png = $buffer.ToArray()
} finally { $graphics.Dispose(); $img.Dispose(); $pen.Dispose(); $buffer.Dispose() }
foreach ($name in 'vera_icon.png','title_bar_logo.png','title_bar_logo@2x.png') {
    $out = Join-Path $root "src/app/$name"
    if (!(Test-Path -LiteralPath $out)) { [IO.File]::WriteAllBytes($out,$png) }
}
$ico = Join-Path $root '.github/release/windows/MOICON.ico'
[void][IO.Directory]::CreateDirectory((Split-Path $ico -Parent))
if (!(Test-Path -LiteralPath $ico)) {
    $header = [byte[]](0,0,1,0,1,0,128,128,0,0,1,0,32,0)
    [IO.File]::WriteAllBytes($ico, [byte[]]($header + [BitConverter]::GetBytes([int]$png.Length) + [BitConverter]::GetBytes([int]22) + $png))
}
Write-Host 'SignalFront assets ready.'

