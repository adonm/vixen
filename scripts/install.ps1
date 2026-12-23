#Requires -Version 5.1
<#
.SYNOPSIS
    Per-user, zero-UAC Windows installer and uninstaller for Vixen tagged GitHub Releases.

.DESCRIPTION
    Quick install (latest tagged release):
      irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

    Pin a version:
      $env:VIXEN_VERSION = "v1.1.0"; irm https://github.com/adonm/vixen/releases/latest/download/install.ps1 | iex

    Uninstall (preserves user profile/DB data):
      & ([scriptblock]::Create((irm https://github.com/adonm/vixen/releases/latest/download/install.ps1))) -Uninstall

    Managed layout under %LOCALAPPDATA%\Programs\Vixen (or -InstallRoot):
      versions\<tag>\{vixen.exe, vixen-net.exe, vixen-tab.exe, vixen.svg, LICENSE}
      current -> versions\<tag>   (NTFS directory junction; requires zero admin rights)
      install.json
      User PATH entry: %LOCALAPPDATA%\Programs\Vixen\current
      Start Menu shortcut: %APPDATA%\Microsoft\Windows\Start Menu\Programs\Vixen.lnk
#>
[CmdletBinding()]
param(
    [string]$Version = "",
    [string]$Repo = "",
    [string]$ArchivePath = "",
    [string]$ChecksumsPath = "",
    [string]$InstallRoot = "",
    [switch]$NoPathUpdate,
    [switch]$NoShortcut,
    [switch]$Uninstall
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {
    # PowerShell 7+ manages TLS automatically.
}

if ([string]::IsNullOrWhiteSpace($Repo)) {
    $Repo = if (-not [string]::IsNullOrWhiteSpace($env:VIXEN_REPO)) { $env:VIXEN_REPO } else { "adonm/vixen" }
}
if ([string]::IsNullOrWhiteSpace($Version)) {
    $Version = if (-not [string]::IsNullOrWhiteSpace($env:VIXEN_VERSION)) { $env:VIXEN_VERSION } else { "latest" }
}
if ([string]::IsNullOrWhiteSpace($InstallRoot)) {
    $InstallRoot = if (-not [string]::IsNullOrWhiteSpace($env:VIXEN_INSTALL_ROOT)) {
        $env:VIXEN_INSTALL_ROOT
    } else {
        Join-Path $env:LOCALAPPDATA "Programs\Vixen"
    }
}

$CurrentDir = Join-Path $InstallRoot "current"
$VersionsDir = Join-Path $InstallRoot "versions"
$ReceiptPath = Join-Path $InstallRoot "install.json"
$ShortcutPath = Join-Path ([Environment]::GetFolderPath("Programs")) "Vixen.lnk"

function Normalize-VixenTag {
    param([string]$Raw)
    $t = $Raw.Trim()
    if ($t -eq "latest" -or $t.StartsWith("v")) { return $t }
    if ($t -match '^[0-9]') { return "v$t" }
    return $t
}

function Assert-SafeTag {
    param([string]$Tag)
    if ($Tag -notmatch '^[0-9A-Za-z][0-9A-Za-z.+_-]{0,127}$') {
        throw "Invalid release version tag: $Tag"
    }
}

function Assert-SafeRepo {
    param([string]$Slug)
    if ($Slug -notmatch '^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$' -or $Slug.Contains("..")) {
        throw "Invalid GitHub repository slug: $Slug"
    }
}

function Normalize-PathEntry {
    param([string]$Entry)
    if ([string]::IsNullOrWhiteSpace($Entry)) { return "" }
    $s = $Entry.Trim().Trim('"').Replace('/', '\')
    while ($s.Length -gt 3 -and $s.EndsWith('\')) {
        $s = $s.Substring(0, $s.Length - 1)
    }
    return $s
}

function Broadcast-EnvChange {
    try {
        Add-Type -Namespace VixenInstall -Name NativeMethods -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll", SetLastError = true, CharSet = System.Runtime.InteropServices.CharSet.Auto)]
public static extern System.IntPtr SendMessageTimeoutW(
    System.IntPtr hWnd, uint Msg, System.UIntPtr wParam, string lParam,
    uint fuFlags, uint uTimeout, out System.UIntPtr lpdwResult);
'@ -ErrorAction SilentlyContinue
        $res = [System.UIntPtr]::Zero
        [void][VixenInstall.NativeMethods]::SendMessageTimeoutW([System.IntPtr]0xffff, 0x001A, [System.UIntPtr]::Zero, "Environment", 0x0002, 2000, [ref]$res)
    } catch {
        # Best-effort broadcast.
    }
}

function Update-UserPath {
    param(
        [string]$Entry,
        [switch]$Remove
    )
    $normTarget = (Normalize-PathEntry $Entry).ToLowerInvariant()
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
    if ($null -eq $key) {
        $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey("Environment")
    }
    try {
        $raw = $key.GetValue("Path", "", [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        if ($null -eq $raw) { $raw = "" }
        $parts = @()
        $found = $false
        foreach ($seg in ($raw -split ';')) {
            if ([string]::IsNullOrWhiteSpace($seg)) { continue }
            $expanded = [Environment]::ExpandEnvironmentVariables($seg)
            $nRaw = (Normalize-PathEntry $seg).ToLowerInvariant()
            $nExp = (Normalize-PathEntry $expanded).ToLowerInvariant()
            if ($nRaw -eq $normTarget -or $nExp -eq $normTarget) {
                $found = $true
                if (-not $Remove) {
                    $parts += $seg
                }
            } else {
                $parts += $seg
            }
        }
        if (-not $Remove -and -not $found) {
            $parts += $Entry
        }
        $next = ($parts -join ';')
        if ($next -ne $raw) {
            $key.SetValue("Path", $next, [Microsoft.Win32.RegistryValueKind]::ExpandString)
            Broadcast-EnvChange
        }
    } finally {
        $key.Close()
    }
}

function Set-DirectoryJunction {
    param(
        [string]$LinkPath,
        [string]$TargetPath
    )
    if (Test-Path -LiteralPath $LinkPath) {
        $item = Get-Item -LiteralPath $LinkPath -Force
        if ($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
            [System.IO.Directory]::Delete($LinkPath, $false)
        } else {
            throw "Refusing to replace non-junction path at $LinkPath"
        }
    }
    New-Item -ItemType Junction -Path $LinkPath -Target $TargetPath | Out-Null
}

function Set-StartMenuShortcut {
    param(
        [string]$LinkFile,
        [string]$TargetExe
    )
    $parent = Split-Path -Parent $LinkFile
    if (-not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Force -Path $parent | Out-Null
    }
    $shell = New-Object -ComObject WScript.Shell
    $sc = $shell.CreateShortcut($LinkFile)
    $sc.TargetPath = $TargetExe
    $sc.WorkingDirectory = Split-Path -Parent $TargetExe
    $sc.Description = "Vixen — 100% Blood capability-gated web browser"
    $sc.Save()
}

function Resolve-LatestTag {
    param([string]$RepoSlug)
    $url = "https://github.com/$RepoSlug/releases/latest"
    $req = [System.Net.HttpWebRequest]::Create($url)
    $req.Method = "HEAD"
    $req.AllowAutoRedirect = $true
    $req.Timeout = 30000
    $req.UserAgent = "vixen-install"
    $resp = $req.GetResponse()
    try {
        $finalUri = $resp.ResponseUri.AbsoluteUri
    } finally {
        $resp.Close()
    }
    if ($finalUri -match '^https://github\.com/[^/]+/[^/]+/releases/tag/([^/?#]+)$') {
        return $Matches[1]
    }
    throw "Could not resolve latest release tag from $url (got: $finalUri)"
}

function Verify-Sha256Sums {
    param(
        [string]$SumsFile,
        [string]$AssetName,
        [string]$AssetPath
    )
    $matchesFound = 0
    $expected = ""
    foreach ($rawLine in (Get-Content -LiteralPath $SumsFile)) {
        $line = $rawLine.Trim()
        if ([string]::IsNullOrWhiteSpace($line) -or $line.StartsWith("#")) { continue }
        if ($line -match '^([0-9a-fA-F]{64})\s+\*?\.?/?(.+)$') {
            $sum = $Matches[1].ToLowerInvariant()
            $name = $Matches[2].Trim()
            if ($name -eq $AssetName) {
                $expected = $sum
                $matchesFound++
            }
        }
    }
    if ($matchesFound -eq 0) {
        throw "Missing SHA-256 entry for $AssetName in $SumsFile"
    }
    if ($matchesFound -gt 1) {
        throw "Conflicting duplicate SHA-256 entries for $AssetName in $SumsFile"
    }
    $actual = (Get-FileHash -LiteralPath $AssetPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        throw "SHA-256 mismatch for $AssetName (expected $expected, got $actual)"
    }
}

function Expand-SafeZip {
    param(
        [string]$ZipFile,
        [string]$DestDir
    )
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    New-Item -ItemType Directory -Force -Path $DestDir | Out-Null
    $fullDest = [System.IO.Path]::GetFullPath($DestDir)
    if (-not $fullDest.EndsWith([System.IO.Path]::DirectorySeparatorChar)) {
        $fullDest += [System.IO.Path]::DirectorySeparatorChar
    }
    $zip = [System.IO.Compression.ZipFile]::OpenRead($ZipFile)
    try {
        foreach ($entry in $zip.Entries) {
            $rel = $entry.FullName.Replace('/', '\')
            if ([string]::IsNullOrWhiteSpace($rel)) { continue }
            if ([System.IO.Path]::IsPathRooted($rel) -or $rel.Contains("..")) {
                throw "Refusing unsafe archive member path: $($entry.FullName)"
            }
            $outPath = [System.IO.Path]::GetFullPath((Join-Path $fullDest $rel))
            if (-not $outPath.StartsWith($fullDest, [System.StringComparison]::OrdinalIgnoreCase)) {
                throw "Refusing Zip-Slip archive member: $($entry.FullName)"
            }
            if ($entry.FullName.EndsWith("/") -or $entry.FullName.EndsWith("\")) {
                New-Item -ItemType Directory -Force -Path $outPath | Out-Null
            } else {
                $parent = Split-Path -Parent $outPath
                if (-not (Test-Path -LiteralPath $parent)) {
                    New-Item -ItemType Directory -Force -Path $parent | Out-Null
                }
                [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $outPath, $true)
            }
        }
    } finally {
        $zip.Dispose()
    }
}

if ($Uninstall) {
    if (-not $NoPathUpdate) {
        Update-UserPath -Entry $CurrentDir -Remove
    }
    if (-not $NoShortcut -and (Test-Path -LiteralPath $ShortcutPath)) {
        Remove-Item -LiteralPath $ShortcutPath -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $CurrentDir) {
        $item = Get-Item -LiteralPath $CurrentDir -Force
        if ($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
            [System.IO.Directory]::Delete($CurrentDir, $false)
        }
    }
    if (Test-Path -LiteralPath $VersionsDir) {
        Remove-Item -LiteralPath $VersionsDir -Recurse -Force
    }
    Remove-Item -LiteralPath $ReceiptPath -Force -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath $InstallRoot) {
        $remaining = @(Get-ChildItem -LiteralPath $InstallRoot -Force)
        if ($remaining.Count -eq 0) {
            Remove-Item -LiteralPath $InstallRoot -Force
        }
    }
    Write-Host "Removed Vixen. Any user data under $InstallRoot was preserved."
    return
}

if (-not [Environment]::Is64BitOperatingSystem) {
    throw "Vixen Windows releases require 64-bit Windows (x86_64)."
}

$Version = Normalize-VixenTag $Version
if ($Version -ne "latest") {
    Assert-SafeTag $Version
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("vixen-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null
try {
    $method = "release"
    $zipFile = ""
    $zipName = ""

    if (-not [string]::IsNullOrWhiteSpace($ArchivePath)) {
        if (-not (Test-Path -LiteralPath $ArchivePath -PathType Leaf)) {
            throw "Archive not found: $ArchivePath"
        }
        $zipFile = (Resolve-Path -LiteralPath $ArchivePath).Path
        $zipName = Split-Path -Leaf $zipFile
        $method = "archive"
        if ($Version -eq "latest") {
            if ($zipName -match '^vixen-([^-]+)-windows-x86_64\.zip$') {
                $Version = $Matches[1]
            } else {
                $Version = "local"
            }
        }
        Assert-SafeTag $Version
        if (-not [string]::IsNullOrWhiteSpace($ChecksumsPath)) {
            if (-not (Test-Path -LiteralPath $ChecksumsPath -PathType Leaf)) {
                throw "Checksums file not found: $ChecksumsPath"
            }
            Verify-Sha256Sums -SumsFile $ChecksumsPath -AssetName $zipName -AssetPath $zipFile
        }
    } else {
        Assert-SafeRepo $Repo
        if ($Version -eq "latest") {
            $Version = Resolve-LatestTag -RepoSlug $Repo
        }
        Assert-SafeTag $Version
        $baseUrl = "https://github.com/$Repo/releases/download/$Version"
        $zipName = "vixen-$Version-windows-x86_64.zip"
        $zipFile = Join-Path $TempDir $zipName
        $sumsFile = Join-Path $TempDir "SHA256SUMS.txt"

        Write-Host "Downloading Vixen $Version (windows-x86_64) from github.com/$Repo..."
        Invoke-WebRequest -UseBasicParsing -Uri "$baseUrl/SHA256SUMS.txt" -OutFile $sumsFile
        Invoke-WebRequest -UseBasicParsing -Uri "$baseUrl/$zipName" -OutFile $zipFile
        Verify-Sha256Sums -SumsFile $sumsFile -AssetName $zipName -AssetPath $zipFile
    }

    $ExtractDir = Join-Path $TempDir "extract"
    Expand-SafeZip -ZipFile $zipFile -DestDir $ExtractDir

    foreach ($reqBin in @("vixen.exe", "vixen-net.exe", "vixen-tab.exe")) {
        $p = Join-Path $ExtractDir $reqBin
        if (-not (Test-Path -LiteralPath $p -PathType Leaf)) {
            throw "Release archive is missing required executable: $reqBin"
        }
    }

    $verOut = & (Join-Path $ExtractDir "vixen.exe") --version
    if ($LASTEXITCODE -ne 0) {
        throw "Downloaded vixen.exe failed pre-flight --version check ($LASTEXITCODE)."
    }

    New-Item -ItemType Directory -Force -Path $VersionsDir | Out-Null
    $TargetVerDir = Join-Path $VersionsDir $Version
    $StageDir = Join-Path $VersionsDir (".staging-" + [System.Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

    foreach ($file in @("vixen.exe", "vixen-net.exe", "vixen-tab.exe", "vixen.svg", "LICENSE")) {
        $src = Join-Path $ExtractDir $file
        if (Test-Path -LiteralPath $src -PathType Leaf) {
            Copy-Item -LiteralPath $src -Destination (Join-Path $StageDir $file)
        }
    }

    $replacedDir = ""
    if (Test-Path -LiteralPath $TargetVerDir) {
        $replacedDir = Join-Path $VersionsDir (".replaced-" + [System.Guid]::NewGuid().ToString("N"))
        Move-Item -LiteralPath $TargetVerDir -Destination $replacedDir
    }
    Move-Item -LiteralPath $StageDir -Destination $TargetVerDir
    if (-not [string]::IsNullOrWhiteSpace($replacedDir)) {
        Remove-Item -LiteralPath $replacedDir -Recurse -Force -ErrorAction SilentlyContinue
    }

    Set-DirectoryJunction -LinkPath $CurrentDir -TargetPath $TargetVerDir

    if (-not $NoPathUpdate) {
        Update-UserPath -Entry $CurrentDir
    }
    if (-not $NoShortcut) {
        Set-StartMenuShortcut -LinkFile $ShortcutPath -TargetExe (Join-Path $CurrentDir "vixen.exe")
    }

    $receipt = [ordered]@{
        app      = "vixen"
        repo     = $Repo
        version  = $Version
        target   = "windows-x86_64"
        method   = $method
        shortcut = (-not $NoShortcut)
    } | ConvertTo-Json -Compress
    [System.IO.File]::WriteAllText($ReceiptPath, "$receipt`n", [System.Text.UTF8Encoding]::new($false))

    # Keep active + 1 previous version for rollback.
    $others = @(Get-ChildItem -LiteralPath $VersionsDir -Directory |
        Where-Object { $_.Name -ne $Version -and -not $_.Name.StartsWith(".") } |
        Sort-Object LastWriteTimeUtc -Descending)
    if ($others.Count -gt 1) {
        foreach ($old in $others[1..($others.Count - 1)]) {
            Remove-Item -LiteralPath $old.FullName -Recurse -Force -ErrorAction SilentlyContinue
        }
    }

    Write-Host "Installed $verOut (windows-x86_64) -> $CurrentDir\vixen.exe"
    Write-Host "  Active version : $CurrentDir -> versions\$Version"
    if (-not $NoShortcut) {
        Write-Host "  Start Menu     : $ShortcutPath"
    }
    Write-Host ""
    Write-Host "Open a new terminal and run: vixen"
    Write-Host "Uninstall : & ([scriptblock]::Create((irm https://github.com/$Repo/releases/latest/download/install.ps1))) -Uninstall"
} finally {
    Remove-Item -LiteralPath $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
