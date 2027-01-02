#Requires -Version 5.1
<#
.SYNOPSIS
    Build, smoke-test, and package Windows x86_64 release artifacts for Vixen.
#>
[CmdletBinding()]
param(
    [string]$Tag = "v0.0.0-dev",
    [string]$OutDir = "",
    [switch]$SkipBuild
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $RootDir ".tmp\release"
}
if ($Tag -notmatch '^[0-9A-Za-z][0-9A-Za-z.+_-]{0,127}$') {
    throw "Invalid release tag: $Tag"
}

$TmpDir = Join-Path $RootDir ".tmp"
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$LtoMode = "off"
if (Get-Command "lld-link.exe" -ErrorAction SilentlyContinue) {
    $LtoMode = "thin"
} elseif (Get-Command "lld-link" -ErrorAction SilentlyContinue) {
    $LtoMode = "thin"
}

if (-not $SkipBuild) {
    Write-Host "==> Building Vixen Windows x86_64 binaries natively with Blood (--lto $LtoMode)..."
    Push-Location $RootDir
    try {
        & blood --version
        if ($LASTEXITCODE -ne 0) { throw "blood --version failed ($LASTEXITCODE)" }
        $targets = @(
            @{ Entry = "vixen_net.main"; Out = ".tmp\vixen-net.exe"; Label = "vixen_net.main" },
            @{ Entry = "vixen_tab.main"; Out = ".tmp\vixen-tab.exe"; Label = "vixen_tab.main" },
            @{ Entry = "vixen.main"; Out = ".tmp\vixen.exe"; Label = "vixen.main" }
        )
        foreach ($target in $targets) {
            & blood build --opt 2 --lto $LtoMode $target.Entry -o $target.Out
            if ($LASTEXITCODE -ne 0 -and $LtoMode -ne "off") {
                Write-Warning "ThinLTO build of $($target.Label) failed ($LASTEXITCODE); retrying with --lto off"
                & blood build --opt 2 --lto off $target.Entry -o $target.Out
            }
            if ($LASTEXITCODE -ne 0) {
                throw "blood build $($target.Label) failed ($LASTEXITCODE)"
            }
        }
    } finally {
        Pop-Location
    }
}

foreach ($bin in @("vixen.exe", "vixen-net.exe", "vixen-tab.exe")) {
    $p = Join-Path $TmpDir $bin
    if (-not (Test-Path -LiteralPath $p -PathType Leaf)) {
        throw "Missing built executable: $p"
    }
    $raw = [System.IO.File]::ReadAllBytes($p)
    if ($raw.Length -lt 64 -or $raw[0] -ne 0x4D -or $raw[1] -ne 0x5A) {
        throw "Invalid PE header in $p"
    }
    $peOff = [System.BitConverter]::ToInt32($raw, 0x3C)
    $machine = [System.BitConverter]::ToUInt16($raw, $peOff + 4)
    $magic = [System.BitConverter]::ToUInt16($raw, $peOff + 24)
    if ($machine -ne 0x8664 -or $magic -ne 0x020B) {
        throw "Expected PE32+ x64 image for $p (machine=0x$($machine.ToString('X4')), magic=0x$($magic.ToString('X4')))"
    }
}

$VixenExe = Join-Path $TmpDir "vixen.exe"
Write-Host "==> Running Windows release binary smoke checks..."
& $VixenExe --version
if ($LASTEXITCODE -ne 0) { throw "vixen.exe --version failed" }

$confJson = (& $VixenExe --conformance json) | ConvertFrom-Json
if ($confJson.pass_percent -ne 100 -or $confJson.total_passed -ne $confJson.total_tests) {
    throw "Conformance did not pass 100%: $($confJson.total_passed)/$($confJson.total_tests)"
}

$procJson = (& $VixenExe --processes json) | ConvertFrom-Json
$tabPids = @($procJson.records | Where-Object { $_.role -eq "vixen-tab" } | Select-Object -ExpandProperty pid -Unique)
$netRecs = @($procJson.records | Where-Object { $_.role -eq "vixen-net" })
if ($tabPids.Count -lt 2 -or $netRecs.Count -ne 1) {
    throw "Multi-process isolation check failed (tabs=$($tabPids.Count), net=$($netRecs.Count))"
}

$isoText = (& $VixenExe --isolated text (Join-Path $RootDir "corpus\script.html")) -join "`n"
if ($isoText -notlike "*sum(1..10) = 55*") {
    throw "Isolated script check failed"
}

$shotPath = Join-Path ([System.IO.Path]::GetTempPath()) ("vixen-win-shot-" + [System.Guid]::NewGuid().ToString("N") + ".png")
try {
    & $VixenExe --screenshot $shotPath vixen://welcome | Out-Null
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $shotPath) -or (Get-Item -LiteralPath $shotPath).Length -eq 0) {
        throw "Headless screenshot check failed"
    }
} finally {
    Remove-Item -LiteralPath $shotPath -Force -ErrorAction SilentlyContinue
}

$StageDir = Join-Path $TmpDir "release-stage-win"
if (Test-Path -LiteralPath $StageDir) {
    Remove-Item -LiteralPath $StageDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

Copy-Item -LiteralPath (Join-Path $TmpDir "vixen.exe") -Destination (Join-Path $StageDir "vixen.exe")
Copy-Item -LiteralPath (Join-Path $TmpDir "vixen-net.exe") -Destination (Join-Path $StageDir "vixen-net.exe")
Copy-Item -LiteralPath (Join-Path $TmpDir "vixen-tab.exe") -Destination (Join-Path $StageDir "vixen-tab.exe")
Copy-Item -LiteralPath (Join-Path $RootDir "assets\vixen.svg") -Destination (Join-Path $StageDir "vixen.svg")
Copy-Item -LiteralPath (Join-Path $RootDir "LICENSE") -Destination (Join-Path $StageDir "LICENSE")

$ZipName = "vixen-$Tag-windows-x86_64.zip"
$ZipPath = Join-Path $OutDir $ZipName
if (Test-Path -LiteralPath $ZipPath) {
    Remove-Item -LiteralPath $ZipPath -Force
}

Write-Host "==> Packing Windows release archive: $ZipPath"
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory(
    $StageDir,
    $ZipPath,
    [System.IO.Compression.CompressionLevel]::Optimal,
    $false
)

$hash = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
$sumPath = Join-Path $OutDir "SHA256SUMS-windows-x86_64.txt"
[System.IO.File]::WriteAllText($sumPath, "$hash  $ZipName`n", [System.Text.UTF8Encoding]::new($false))

Write-Host "==> Packaged Windows release artifacts in ${OutDir}:"
Get-ChildItem -LiteralPath $OutDir | Format-Table Name, Length -AutoSize
