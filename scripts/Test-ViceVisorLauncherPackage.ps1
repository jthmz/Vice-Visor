#requires -Version 5.1
<#
.SYNOPSIS
Check a built desktop EXE against the unsigned launcher packaging protocol.
.DESCRIPTION
Use the EXE produced by Install-ViceVisorShortcut.ps1 -BuildOnly. This test
never signs anything, creates a key, executes a candidate or contacts GitHub.
#>
[CmdletBinding()]
param([string]$LauncherPath)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (!$LauncherPath) { $LauncherPath = Join-Path $root 'target\vice-visor\desktop\ViceVisor-Launch.exe' }
$reader = Join-Path $PSScriptRoot 'Get-ViceVisorLauncherMetadata.ps1'
$file = (Get-Item -LiteralPath $LauncherPath).FullName
$commit = '0123456789abcdef0123456789abcdef01234567'
$version = '0.0.9'

function Assert-ViceVisorRejection([string]$Path, [string]$Reason) {
    try { $null = & $reader -LauncherPath $Path -Version $version -Commit $commit }
    catch {
        if ($_.Exception.Message -notlike "*$Reason*") { throw }
        return
    }
    throw "Accepted a launcher that should have been rejected ($Reason)."
}

$metadata = & $reader -LauncherPath $file -Version $version -Commit $commit
$wire = $metadata | ConvertTo-Json -Compress | ConvertFrom-Json
$expected = [Reflection.AssemblyName]::GetAssemblyName($file).Version
if (($wire.PSObject.Properties.Name -join ',') -cne 'schema,version,commit,launcherSha256,launcherBytes,tag' -or
    $wire.schema -ne 1 -or $wire.version -cne $expected.ToString(3) -or $wire.commit -cne $commit -or
    $wire.launcherSha256 -cne (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() -or
    $wire.launcherBytes -ne (Get-Item -LiteralPath $file).Length -or $wire.tag -cne "vice-visor-v$version") {
    throw 'Unexpected launcher descriptor fields.'
}
$mods = Join-Path (Split-Path -Parent $file) 'ViceVisor-Mods.exe'
if ([IO.File]::Exists($mods)) { Assert-ViceVisorRejection $mods 'Expected ViceVisor-Launch' }

$target = Join-Path $root 'target'
[void][IO.Directory]::CreateDirectory($target)
$path = Join-Path $target ('launcher-check-' + [Guid]::NewGuid().ToString('N') + '.exe')
$fixture = [IO.File]::Open($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
try {
    $fixture.Dispose()
    Assert-ViceVisorRejection $path 'Unexpected launcher size'
    $fixture = [IO.File]::OpenWrite($path)
    try { $fixture.SetLength(16MB + 1) } finally { $fixture.Dispose() }
    Assert-ViceVisorRejection $path 'Unexpected launcher size'

    # In a release, this shell reads the build and then the staged copy.
    # .NET Framework can reject the second read if they share a load context.
    [IO.File]::Copy($file, $path, $true)
    $staged = & $reader -LauncherPath $path -Version $version -Commit $commit
    if ($staged.launcherSha256 -cne $wire.launcherSha256) { throw 'Staging changed launcher metadata.' }

    # The framework compiler embeds the raw atlas after a 32-bit length.
    # Shorten just that resource in the disposable EXE, never the real art.
    $image = [IO.File]::ReadAllBytes($file)
    $atlas = [IO.File]::ReadAllBytes((Join-Path $root 'crates\larp-gpu\src\overlay\visor\mascot.rgba'))
    $latin = [Text.Encoding]::GetEncoding(28591)
    $offset = $latin.GetString($image).IndexOf($latin.GetString($atlas), [StringComparison]::Ordinal) - 4
    if ($atlas.Length -ne 16384 -or $offset -lt 0 -or [BitConverter]::ToInt32($image, $offset) -ne $atlas.Length) {
        throw 'Could not locate the expected uncompressed mascot resource in the test image.'
    }
    [BitConverter]::GetBytes([int]($atlas.Length - 1)).CopyTo($image, $offset)
    [IO.File]::WriteAllBytes($path, $image)
    Assert-ViceVisorRejection $path 'Bad embedded mascot size'

    # Corrupt only a disposable copy. The compiled assembly keeps its valid
    # version and name. Include a decoy copy of the expected key outside the
    # resource table to ensure the check actually reads the embedded key.
    $image = [IO.File]::ReadAllBytes($file)
    $pin = [IO.File]::ReadAllText((Join-Path $root 'launcher\ReleaseKey.xml')).Trim()
    $start = [Text.Encoding]::ASCII.GetString($image).IndexOf($pin, [StringComparison]::Ordinal)
    if ($start -lt 0) { throw 'Could not locate the embedded public key in the test image.' }
    $image[$start] = 0x3F
    [IO.File]::WriteAllBytes($path, $image)
    [IO.File]::AppendAllText($path, $pin, [Text.Encoding]::ASCII)
    Assert-ViceVisorRejection $path 'different release key'
} finally {
    $fixture.Dispose()
    [IO.File]::Delete($path)
}
Write-Output "Launcher packaging checks passed for version $($wire.version) on game tag $($wire.tag)."
