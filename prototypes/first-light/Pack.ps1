# From this folder run .\Pack.ps1 in PowerShell.
# Each build gets its own location. An older build might contain real saves.
[CmdletBinding()]
param([string]$BuildTarget)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = $PSScriptRoot
$target = Join-Path $root 'target'
Push-Location -LiteralPath $root
try {
    # A separate development target can be reused without touching a previous
    # release tree. Each portable drop still gets its own timestamped folder.
    if ([string]::IsNullOrWhiteSpace($BuildTarget)) { $BuildTarget = $target }
    & cargo build --release --locked --target-dir $BuildTarget
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }

    $stamp = Get-Date -Format 'yyyyMMdd-HHmmss-fff'
    $drop = Join-Path $target "portable-$stamp"
    $app = Join-Path $drop 'First Light'
    New-Item -ItemType Directory -Path $app | Out-Null
    $exe = Join-Path $app 'FirstLight.exe'
    Copy-Item -LiteralPath (Join-Path $BuildTarget 'release\first-light.exe') -Destination $exe
    foreach ($name in @('Read first.txt','README.md','DESIGN.md')) {
        Copy-Item -LiteralPath (Join-Path $root $name) -Destination $app
    }
    foreach ($sub in @('assets\fonts','assets\ui','assets\models','assets\shaders','content')) {
        $from = Join-Path $root $sub
        if (!(Test-Path -LiteralPath $from -PathType Container)) { continue }
        $to = Join-Path $app $sub
        New-Item -ItemType Directory -Path $to | Out-Null
        # Include runtime data and its attribution, never scratch files, evidence or profiles.
        foreach ($item in Get-ChildItem -LiteralPath $from -File -Recurse) {
            if ($item.Extension -notin '.ron','.ttf','.png','.txt','.md','.glb','.wesl') { continue }
            $destination = Join-Path $to ($item.FullName.Substring($from.Length + 1))
            $folder = Split-Path -Parent $destination
            if (!(Test-Path -LiteralPath $folder)) {
                New-Item -ItemType Directory -Path $folder | Out-Null
            }
            Copy-Item -LiteralPath $item.FullName -Destination $destination
        }
    }
    # README links here. Ship only the annotated study. Its illustrated fallback
    # uses the runtime portrait already included above.
    $study = Join-Path $app 'lookbook'
    New-Item -ItemType Directory -Path $study | Out-Null
    foreach ($name in @('index.html','README.md','study.css','study.js')) {
        Copy-Item -LiteralPath (Join-Path (Join-Path $root 'lookbook') $name) -Destination $study
    }
    & $exe --export-icon
    if ($LASTEXITCODE -ne 0) { throw 'Icon export failed.' }
    & $exe --validate-world
    if ($LASTEXITCODE -ne 0) { throw 'Packaged content failed validation.' }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = Join-Path $drop 'ANEMOIA-First-Light-Windows-x64.zip'
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $app,$archive,[System.IO.Compression.CompressionLevel]::Optimal,$true)
    $sum = (Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash
    "$sum  ANEMOIA-First-Light-Windows-x64.zip" |
        Set-Content -LiteralPath "$archive.sha256" -Encoding ascii
    Write-Output $exe
    Write-Output $archive
    Write-Output $sum
} finally {
    Pop-Location
}
