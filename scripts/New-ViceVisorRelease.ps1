#requires -Version 5.1
<#
.SYNOPSIS
Package the Windows x64 runner and plugin and sign a Vice Visor release manifest.
.DESCRIPTION
Publisher only. Run in PowerShell on Windows under the signing account.
Initialize once, before embedding launcher\ReleaseKey.xml in the launcher.
Keep that public key under version control. Windows holds the private key in
the publisher's user profile. This script cannot replace a missing signing key
while the public key exists.

Build both binaries from the clean commit being released. The output directory
must be new. The script copies both binaries unchanged, signs their metadata
and prints the intended tag. Tagging and publishing are separate operations.
.PARAMETER LauncherPath
Also package ViceVisor-Launch.exe and a separately signed launcher.json for
the same release tag. The desktop version comes from AssemblyVersion.
.EXAMPLE
.\scripts\New-ViceVisorRelease.ps1 -Initialize
.EXAMPLE
.\scripts\New-ViceVisorRelease.ps1 -Version 1.2.3 -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -OutputDirectory C:\Releases\vice-visor-v1.2.3
.EXAMPLE
.\scripts\New-ViceVisorRelease.ps1 -Version 1.2.3 -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -LauncherPath .\target\vice-visor\desktop\ViceVisor-Launch.exe -OutputDirectory C:\Releases\vice-visor-v1.2.3
#>
[CmdletBinding(DefaultParameterSetName='Package')]
param(
    [Parameter(Mandatory, ParameterSetName='Initialize')]
    [switch]$Initialize,

    [Parameter(Mandatory, ParameterSetName='Package')]
    [ValidatePattern('\A(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\z')]
    [string]$Version,

    [Parameter(Mandatory, ParameterSetName='Package')]
    [ValidateNotNullOrEmpty()][string]$RunnerPath,

    [Parameter(Mandatory, ParameterSetName='Package')]
    [ValidateNotNullOrEmpty()][string]$PluginPath,

    [Parameter(Mandatory, ParameterSetName='Package')]
    [ValidateNotNullOrEmpty()][string]$OutputDirectory,

    [Parameter(ParameterSetName='Package')]
    [ValidateNotNullOrEmpty()][string]$LauncherPath
)

$ErrorActionPreference = 'Stop'
if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) {
    throw 'Run the publisher tool on the Windows signing computer.'
}
$root = Split-Path -Parent $PSScriptRoot
$pin = Join-Path $root 'launcher\ReleaseKey.xml'
$utf8 = [Text.UTF8Encoding]::new($false)
$sha256 = [Security.Cryptography.HashAlgorithmName]::SHA256
$pkcs1 = [Security.Cryptography.RSASignaturePadding]::Pkcs1

function Open-ViceVisorSigningKey {
    $provider = [Security.Cryptography.CspParameters]::new(24)
    $provider.KeyContainerName = 'ViceVisor.Release.v1.jthmz'
    $provider.KeyNumber = [Security.Cryptography.KeyNumber]::Signature
    $quiet = [Security.Cryptography.CspProviderFlags]::NoPrompt
    $provider.Flags = $quiet -bor [Security.Cryptography.CspProviderFlags]::UseExistingKey
    try {
        return [Security.Cryptography.RSACryptoServiceProvider]::new(3072, $provider)
    } catch {
        # NTE_BAD_KEYSET only. Never create a replacement on an access or key error.
        $cause = $_.Exception.GetBaseException()
        if ($cause.HResult -ne -2146893802) { throw }
        if (-not $Initialize -or (Test-Path -LiteralPath $pin)) {
            throw 'The publisher key is unavailable. Use the original Windows signing profile.'
        }
    }
    $provider.Flags = $quiet -bor [Security.Cryptography.CspProviderFlags]::UseNonExportableKey
    $created = [Security.Cryptography.RSACryptoServiceProvider]::new(3072, $provider)
    $created.PersistKeyInCsp = $true
    return $created
}

function Get-ViceVisorCommit {
    $id = & git -C $root rev-parse --verify HEAD
    if ($LASTEXITCODE -ne 0 -or $id -cnotmatch '\A[0-9a-f]{40}\z') {
        throw 'Expected a checked-out Git commit with a 40-character ID.'
    }
    $changes = & git -C $root status --porcelain=v1 --untracked-files=normal
    if ($LASTEXITCODE -ne 0 -or $changes) {
        throw 'Start from a clean Git checkout before signing a release.'
    }
    & git -C $root ls-files --error-unmatch -- launcher/ReleaseKey.xml scripts/New-ViceVisorRelease.ps1 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Commit the public key and packaging script first.' }
    if ($LauncherPath) {
        & git -C $root ls-files --error-unmatch -- launcher/desktop/ViceVisor.cs scripts/Get-ViceVisorLauncherMetadata.ps1 | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'Commit the launcher and its metadata reader first.' }
    }
    return $id
}

function Copy-ViceVisorBinary([string]$Source, [string]$Destination, [bool]$IsPlugin) {
    $file = Get-Item -LiteralPath $Source
    [IO.File]::Copy($file.FullName, $Destination, $false)
    # Catch swapped, truncated or non-x64 inputs before they can be signed.
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Destination))
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw "Missing MZ header in $Source" }
        $reader.BaseStream.Position = 0x3C
        $offset = $reader.ReadUInt32()
        $reader.BaseStream.Position = $offset
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
            throw "Expected a Windows x64 binary at $Source"
        }
        $reader.BaseStream.Position = $offset + 22
        if ([bool]($reader.ReadUInt16() -band 0x2000) -ne $IsPlugin) {
            throw "Incorrect binary type for $Destination"
        }
    } finally {
        $reader.Dispose()
    }
    return (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Write-ViceVisorDescriptor([string]$Path, [System.Collections.IDictionary]$Fields) {
    $payload = $utf8.GetBytes(($Fields | ConvertTo-Json -Compress))
    $signature = $rsa.SignData($payload, $sha256, $pkcs1)
    if (-not $rsa.VerifyData($payload, $signature, $sha256, $pkcs1)) {
        throw 'Release signature verification failed.'
    }
    $envelope = [ordered]@{
        payload = [Convert]::ToBase64String($payload)
        signature = [Convert]::ToBase64String($signature)
    }
    [IO.File]::WriteAllText($Path, ($envelope | ConvertTo-Json -Compress), $utf8)
}

$rsa = Open-ViceVisorSigningKey
try {
    if ($rsa.KeySize -ne 3072 -or $rsa.PublicOnly -or $rsa.CspKeyContainerInfo.MachineKeyStore) {
        throw 'Expected a per-user 3072-bit RSA signing key.'
    }
    $publicKey = $rsa.ToXmlString($false)
    if (Test-Path -LiteralPath $pin) {
        if ([IO.File]::ReadAllText($pin).Trim() -cne $publicKey) {
            throw 'The publisher key does not match the public key pinned in this checkout.'
        }
    } elseif ($Initialize) {
        $stream = [IO.File]::Open($pin, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
        try {
            $bytes = $utf8.GetBytes($publicKey + [Environment]::NewLine)
            $stream.Write($bytes, 0, $bytes.Length)
        } finally {
            $stream.Dispose()
        }
    } else {
        throw 'Missing launcher\ReleaseKey.xml. Restore it from the published source.'
    }
    if ($Initialize) {
        Write-Output "Verified the publisher public key at $pin"
        return
    }

    # Match System.Version in the launcher, including its signed 32-bit component limit.
    $null = [Version]::Parse($Version)
    $commit = Get-ViceVisorCommit
    $out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
    if (Test-Path -LiteralPath $out) { throw "Choose a new release directory. $out already exists." }
    $parent = Split-Path -Parent $out
    $stage = Join-Path $parent ('.vice-visor-' + [Guid]::NewGuid().ToString('N'))
    [void][IO.Directory]::CreateDirectory($stage)
    try {
        $runner = Join-Path $stage 'vodka.exe'
        $plugin = Join-Path $stage 'ViceVisor.asi'
        $manifest = Join-Path $stage 'vice-visor.json'
        $runnerHash = Copy-ViceVisorBinary $RunnerPath $runner $false
        $pluginHash = Copy-ViceVisorBinary $PluginPath $plugin $true
        $metadata = [ordered]@{
            schema = 1
            version = $Version
            commit = $commit
            runnerSha256 = $runnerHash
            pluginSha256 = $pluginHash
            runnerBytes = (Get-Item -LiteralPath $runner).Length
            pluginBytes = (Get-Item -LiteralPath $plugin).Length
        }
        if ($LauncherPath) {
            $app = Join-Path $stage 'ViceVisor-Launch.exe'
            [IO.File]::Copy((Get-Item -LiteralPath $LauncherPath).FullName, $app, $false)
            $desktop = & "$PSScriptRoot\Get-ViceVisorLauncherMetadata.ps1" -LauncherPath $app -Version $Version -Commit $commit
            Write-ViceVisorDescriptor (Join-Path $stage 'launcher.json') $desktop
        }
        Write-ViceVisorDescriptor $manifest $metadata
        # Publish the directory locally in one move. An existing destination wins.
        [IO.Directory]::Move($stage, $out)
    } finally {
        if ([IO.Directory]::Exists($stage)) {
            foreach ($name in 'vodka.exe', 'ViceVisor.asi', 'vice-visor.json', 'ViceVisor-Launch.exe', 'launcher.json') {
                [IO.File]::Delete((Join-Path $stage $name))
            }
            [IO.Directory]::Delete($stage)
        }
    }
    $result = [ordered]@{ Tag = "vice-visor-v$Version"; Commit = $commit; Directory = $out }
    if ($LauncherPath) { $result['LauncherVersion'] = $desktop.version }
    [pscustomobject]$result
} finally {
    $rsa.Dispose()
}
