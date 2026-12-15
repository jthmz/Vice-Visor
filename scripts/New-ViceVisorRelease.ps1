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
.PARAMETER ExpectedBuildId
Check the staged runner and plugin for the same explicit build ID and verify
its commit prefix against HEAD before signing. See docs/desktop-updates.md.
.PARAMETER LauncherPath
Also package ViceVisor-Launch.exe and a separately signed launcher.json for
the same release tag. The desktop version comes from AssemblyVersion.
.PARAMETER StudioEditorPath
Also package a verified x64 modmee_core.dll from Build-ViceLifeWardrobe.ps1
with copies of this release's runner and plugin for Studio on VODKA 0.7.3.
Attach all three studio-* binaries and studio.json to the same release.
Include the corresponding editor source and notices when distributing it.
The separate VISE runtime and loaders are not bundled.
.EXAMPLE
.\scripts\New-ViceVisorRelease.ps1 -Initialize
.EXAMPLE
.\scripts\New-ViceVisorRelease.ps1 -Version 1.2.3 -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -OutputDirectory C:\Releases\vice-visor-v1.2.3
.EXAMPLE
.\scripts\New-ViceVisorRelease.ps1 -Version 1.2.3 -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -LauncherPath .\target\vice-visor\desktop\ViceVisor-Launch.exe -OutputDirectory C:\Releases\vice-visor-v1.2.3
.EXAMPLE
.\scripts\New-ViceVisorRelease.ps1 -Version 1.2.3 -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -StudioEditorPath C:\build\fit\modmee_core.dll -OutputDirectory C:\Releases\vice-visor-v1.2.3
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
    [ValidateNotNullOrEmpty()][string]$LauncherPath,

    [Parameter(ParameterSetName='Package')]
    [ValidateNotNullOrEmpty()][string]$StudioEditorPath,

    [Parameter(ParameterSetName='Package')]
    [ValidateNotNullOrEmpty()][string]$ExpectedBuildId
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
    if ($ExpectedBuildId) {
        & git -C $root ls-files --error-unmatch -- scripts/Assert-ViceVisorBuildId.ps1 | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'Commit the build ID checker first.' }
    }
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

function Assert-ViceVisorStudioMarkers([string]$Path, [string[]]$Markers) {
    # Like Assert-StudioBuild in New-ViceLifeStudio.ps1, read without loading
    # native code. Retain enough bytes to find names spanning two chunks.
    $remaining = [Collections.Generic.List[string]]::new($Markers)
    $overlap = ($Markers | Measure-Object -Property Length -Maximum).Maximum - 1
    $buffer = [byte[]]::new(65536)
    $tail = ''
    $stream = [IO.File]::OpenRead($Path)
    try {
        while (($n = $stream.Read($buffer, 0, $buffer.Length)) -gt 0) {
            $chunk = $tail + [Text.Encoding]::ASCII.GetString($buffer, 0, $n)
            for ($i = $remaining.Count - 1; $i -ge 0; $i--) {
                if ($chunk.Contains($remaining[$i])) { $remaining.RemoveAt($i) }
            }
            if (!$remaining.Count) { return }
            $tail = $chunk.Substring([Math]::Max(0, $chunk.Length - $overlap))
        }
        throw "Missing Studio interface in $Path ($($remaining[0].TrimEnd([char]0)))."
    } finally { $stream.Dispose() }
}

function New-ViceVisorStudioMetadata([string]$Directory, [string]$EditorPath, [System.Collections.IDictionary]$Release) {
    # Keep caps and engine in sync with StudioManifest in launcher/desktop/Updates.cs.
    # Only accept an explicit version in [package], never a dependency version.
    $engine = $null
    $inPackage = $false
    foreach ($line in [IO.File]::ReadAllLines((Join-Path $root 'apps\larp\Cargo.toml'))) {
        if ($line -cmatch '^\s*\[') {
            $inPackage = $line -cmatch '^\s*\[package\]\s*(?:#.*)?$'
        } elseif ($inPackage -and $line -cmatch '^\s*version\s*=\s*"([^"]+)"\s*(?:#.*)?$') {
            $engine = $Matches[1]
            break
        }
    }
    if ($engine -cne '0.7.3') { throw 'Studio requires apps/larp/Cargo.toml [package] version 0.7.3.' }
    $file = Get-Item -LiteralPath $EditorPath
    if ($file.PSIsContainer -or $file.Name -ine 'modmee_core.dll') {
        throw 'Studio requires the modmee_core.dll built by Build-ViceLifeWardrobe.ps1.'
    }
    if ($Release.runnerBytes -lt 1 -or $Release.runnerBytes -gt 128MB -or
        $Release.pluginBytes -lt 1 -or $Release.pluginBytes -gt 32MB -or
        $file.Length -lt 1 -or $file.Length -gt 32MB) {
        throw 'Studio needs nonempty binaries up to 128 MiB for the runner and 32 MiB each for the plugin and editor.'
    }

    Assert-ViceVisorStudioMarkers (Join-Path $Directory 'vodka.exe') @('ViceVisorLifeV2', 'VICE_VISOR_STUDIO')
    Assert-ViceVisorStudioMarkers (Join-Path $Directory 'ViceVisor.asi') @('ViceVisorLifeV2')
    $editor = Join-Path $Directory 'studio-modmee_core.dll'
    $editorHash = Copy-ViceVisorBinary $file.FullName $editor $true
    if ((Get-Item -LiteralPath $editor).Length -ne $file.Length -or $editorHash -eq $Release.pluginSha256) {
        throw 'The staged Studio editor changed size or duplicates the plugin.'
    }
    # These markers are a sanity check. The publisher must verify the build origin.
    Assert-ViceVisorStudioMarkers $editor @(('core_init' + [char]0), ('core_tick' + [char]0), ('core_shutdown' + [char]0))

    # Copy the already staged pair so both channels ship identical binaries.
    $runner = Join-Path $Directory 'studio-vodka.exe'
    $plugin = Join-Path $Directory 'studio-ViceVisor.asi'
    $runnerHash = Copy-ViceVisorBinary (Join-Path $Directory 'vodka.exe') $runner $false
    $pluginHash = Copy-ViceVisorBinary (Join-Path $Directory 'ViceVisor.asi') $plugin $true
    if ($runnerHash -ne $Release.runnerSha256 -or $pluginHash -ne $Release.pluginSha256) {
        throw 'The staged Studio runner or plugin differs from the stable release.'
    }
    return [ordered]@{
        schema = 1
        channel = 'vice-life-studio'
        version = $Release.version
        commit = $Release.commit
        engine = $engine
        runnerBytes = $Release.runnerBytes
        pluginBytes = $Release.pluginBytes
        editorBytes = $file.Length
        runnerSha256 = $runnerHash
        pluginSha256 = $pluginHash
        editorSha256 = $editorHash
    }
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
        if ($ExpectedBuildId) {
            & "$PSScriptRoot\Assert-ViceVisorBuildId.ps1" -Path $runner,$plugin -ExpectedBuildId $ExpectedBuildId -Commit $commit
        }
        $metadata = [ordered]@{
            schema = 1
            version = $Version
            commit = $commit
            runnerSha256 = $runnerHash
            pluginSha256 = $pluginHash
            runnerBytes = (Get-Item -LiteralPath $runner).Length
            pluginBytes = (Get-Item -LiteralPath $plugin).Length
        }
        if ($StudioEditorPath) {
            $studio = New-ViceVisorStudioMetadata $stage $StudioEditorPath $metadata
            Write-ViceVisorDescriptor (Join-Path $stage 'studio.json') $studio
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
            foreach ($name in 'vodka.exe', 'ViceVisor.asi', 'vice-visor.json', 'ViceVisor-Launch.exe', 'launcher.json',
                'studio-vodka.exe', 'studio-ViceVisor.asi', 'studio-modmee_core.dll', 'studio.json') {
                $path = Join-Path $stage $name
                if ([IO.File]::Exists($path)) {
                    # File.Copy preserves read-only attributes from the build inputs.
                    [IO.File]::SetAttributes($path, [IO.FileAttributes]::Normal)
                    [IO.File]::Delete($path)
                }
            }
            [IO.Directory]::Delete($stage)
        }
    }
    $result = [ordered]@{ Tag = "vice-visor-v$Version"; Commit = $commit; Directory = $out }
    if ($LauncherPath) { $result['LauncherVersion'] = $desktop.version }
    if ($StudioEditorPath) { $result['StudioEngine'] = $studio.engine }
    [pscustomobject]$result
} finally {
    $rsa.Dispose()
}
