#Requires -Version 7.0
<#
.SYNOPSIS
    Compile and link a Blood `--emit-ir --target x86_64-pc-windows-msvc` bundle in parallel
    using Clang + lld-link on Windows (no Blood compiler installation needed on Windows).
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$IrDir,
    [Parameter(Mandatory = $true)]
    [string]$OutExe,
    [string]$ExtraLibs = ""
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$IrDir = (Resolve-Path -LiteralPath $IrDir).Path
$OutExeFull = [System.IO.Path]::GetFullPath($OutExe)
$OutParent = Split-Path -Parent $OutExeFull
if (-not [string]::IsNullOrWhiteSpace($OutParent)) {
    New-Item -ItemType Directory -Force -Path $OutParent | Out-Null
}

$ccCmd = Get-Command clang.exe -ErrorAction SilentlyContinue
if (-not $ccCmd) {
    throw "clang.exe not found on PATH"
}
$cc = $ccCmd.Source

$manifestPath = Join-Path $IrDir "MANIFEST.txt"
if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) {
    throw "Missing MANIFEST.txt in $IrDir"
}
$manifest = @(Get-Content -LiteralPath $manifestPath)

$targetLine = ($manifest | Where-Object { $_ -like 'target: *' } | Select-Object -First 1)
$target = if ($targetLine) { $targetLine.Substring(8).Trim() } else { 'x86_64-pc-windows-msvc' }

$cflagsLine = ($manifest | Where-Object { $_ -like 'cflags: *' } | Select-Object -First 1)
$cflags = @()
if ($cflagsLine) {
    $cflags = @($cflagsLine.Substring(8).Trim() -split '\s+' | Where-Object { $_ -ne '' })
} else {
    $cflags = @('-O2', '-Wno-override-module', '-fms-runtime-lib=dll', "--target=$target")
}

$shards = @($manifest | ForEach-Object {
    if ($_ -match '^([0-9]{4}-[^ ]+\.ll) [0-9]') { $Matches[1] }
})
if ($shards.Count -eq 0) {
    throw "No .ll shards listed in $manifestPath"
}

$objDir = Join-Path $IrDir ".obj"
if (Test-Path -LiteralPath $objDir) {
    Remove-Item -LiteralPath $objDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $objDir | Out-Null

Write-Host "==> Compiling $($shards.Count) LLVM IR shards in parallel ($OutExeFull)..."
$shards | ForEach-Object -Parallel {
    $s = $_
    $src = Join-Path $using:IrDir $s
    $obj = Join-Path $using:objDir "$s.obj"
    $flags = $using:cflags
    & $using:cc -c @flags $src -o $obj
    if ($LASTEXITCODE -ne 0) {
        throw "clang failed compiling IR shard $s (exit $LASTEXITCODE)"
    }
} -ThrottleLimit ([Environment]::ProcessorCount)

$objs = @($shards | ForEach-Object { Join-Path $objDir "$_.obj" })

# Collect native C compilation jobs paired with their preceding native-cflags and package include dirs.
$defaultNativeCflags = @('-O3', '-fms-runtime-lib=dll', "--target=$target")
$curNativeCflags = $defaultNativeCflags
$nativeJobs = @()
$ni = 0
foreach ($line in $manifest) {
    if ($line -like 'native-cflags: *') {
        $parsed = @($line.Substring(15).Trim() -split '\s+' | Where-Object { $_ -ne '' })
        $curNativeCflags = if ($parsed.Count -gt 0) { $parsed } else { $defaultNativeCflags }
    } elseif ($line -match '^native-src: ([^ ]+) [0-9]') {
        $relSrc = $Matches[1]
        $ni++
        $incFlags = @()
        if ($relSrc -match '^(native/p[0-9]+)/') {
            $pkgDir = Join-Path $IrDir $Matches[1]
            if (Test-Path -LiteralPath $pkgDir -PathType Container) {
                $incFlags += @('-I', $pkgDir)
                foreach ($sub in @('c', 'win', 'mac', 'include')) {
                    $subDir = Join-Path $pkgDir $sub
                    if (Test-Path -LiteralPath $subDir -PathType Container) {
                        $incFlags += @('-I', $subDir)
                    }
                }
            }
        }
        $nativeJobs += [pscustomobject]@{
            Src   = (Join-Path $IrDir $relSrc)
            Obj   = (Join-Path $objDir ("native-{0:D4}.obj" -f $ni))
            Flags = @($curNativeCflags + $incFlags)
            Label = $relSrc
        }
    }
}

if ($nativeJobs.Count -gt 0) {
    Write-Host "==> Compiling $($nativeJobs.Count) native C file(s)..."
    foreach ($job in $nativeJobs) {
        & $cc -c @($job.Flags) $job.Src -o $job.Obj
        if ($LASTEXITCODE -ne 0) {
            throw "clang failed compiling native source $($job.Label) (exit $LASTEXITCODE)"
        }
        $objs += $job.Obj
    }
}

$rsp = Join-Path $objDir "objects.rsp"
$rspLines = @($objs | ForEach-Object { '"' + ($_.Replace('\', '/').Replace('"', '\"')) + '"' })
[System.IO.File]::WriteAllText($rsp, (($rspLines -join "`n") + "`n"), [System.Text.UTF8Encoding]::new($false))

$linkFlags = @(
    '-fms-runtime-lib=dll',
    '-fuse-ld=lld',
    '-Wl,/Brepro',
    '-Wl,/NODEFAULTLIB:libcmt',
    '-Wl,/STACK:8388608',
    '-Wl,/OPT:REF',
    '-Wl,/OPT:SAFEICF',
    '-Wl,/DEBUG:NONE',
    "--target=$target"
)
$sysLibs = @(
    '-lkernel32',
    '-lsynchronization',
    '-lbcrypt',
    '-lws2_32',
    '-llegacy_stdio_definitions',
    '-lmsvcrt',
    '-lucrt',
    '-lvcruntime'
)
foreach ($extra in ($ExtraLibs -split '[,\s]+' | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })) {
    $sysLibs += "-l$extra"
}

# Link LLVM's compiler-rt builtins (e.g. __truncdfhf2 for Float16Array) when present alongside clang.exe.
$resDir = (& $cc --print-resource-dir 2>$null | Select-Object -First 1)
if (-not [string]::IsNullOrWhiteSpace($resDir)) {
    $rtBuiltins = Join-Path $resDir.Trim() "lib\windows\clang_rt.builtins-x86_64.lib"
    if (Test-Path -LiteralPath $rtBuiltins -PathType Leaf) {
        $sysLibs += $rtBuiltins
    }
}

Write-Host "==> Linking $OutExeFull from $($objs.Count) objects..."
& $cc @linkFlags -o $OutExeFull "@$rsp" @sysLibs
if ($LASTEXITCODE -ne 0) {
    throw "lld-link failed for $OutExeFull (exit $LASTEXITCODE)"
}
Write-Host "==> Linked $OutExeFull ($((Get-Item -LiteralPath $OutExeFull).Length) bytes)"
