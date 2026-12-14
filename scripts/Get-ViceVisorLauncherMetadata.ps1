#requires -Version 5.1
<#
.SYNOPSIS
Inspect a staged dashboard and return the unsigned fields for launcher.json.
.DESCRIPTION
Read-only. Does not execute the supplied EXE, open a signing container or
perform network requests. The game version determines the GitHub release tag.
The independent launcher version must match the checkout's AssemblyVersion.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$LauncherPath,
    [Parameter(Mandatory)][ValidatePattern('\A(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\z')][string]$Version,
    [Parameter(Mandatory)][string]$Commit
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ($Commit -cnotmatch '\A[0-9a-f]{40}\z') { throw 'Expected a full lowercase Git commit.' }
$null = [Version]::Parse($Version)

function Read-ViceVisorEmbeddedPin([IO.FileStream]$Stream) {
    # Windows PowerShell has a reflection-only context. Newer PowerShell
    # ships with the PE reader instead. Inspect only embedded resources.
    $name = 'ReleaseKey.xml'
    if ($PSVersionTable.PSEdition -eq 'Desktop') {
        # .NET Framework refuses a second reflection-only byte load of the
        # same assembly identity in one AppDomain (e.g. test then package).
        # Give each read its own context. The parent holds the file read-only
        # through this check and hashing. Pass the path as data, never as code.
        $resources = & "$PSHOME\powershell.exe" -NoProfile -NonInteractive -Command {
            param([string]$Path)
            $ErrorActionPreference = 'Stop'
            $assembly = [Reflection.Assembly]::ReflectionOnlyLoad([IO.File]::ReadAllBytes($Path))
            if (!$assembly.EntryPoint) { throw 'Missing desktop entry point.' }
            foreach ($resourceName in 'mascot.rgba', 'ReleaseKey.xml') {
                $info = $assembly.GetManifestResourceInfo($resourceName)
                if (!$info -or !($info.ResourceLocation -band [Reflection.ResourceLocation]::Embedded) -or
                    !($info.ResourceLocation -band [Reflection.ResourceLocation]::ContainedInManifestFile)) {
                    throw "Missing embedded $resourceName."
                }
                $resource = $assembly.GetManifestResourceStream($resourceName)
                try {
                    if (!$resource -or !$resource.Length) { throw "Empty resource $resourceName." }
                    if ($resourceName -ceq 'mascot.rgba') { $resource.Length; continue }
                    if ($resource.Length -gt 8192) { throw 'Bad embedded key size.' }
                    return [IO.StreamReader]::new($resource).ReadToEnd().Trim()
                } finally { if ($resource) { $resource.Dispose() } }
            }
        } -Args $Stream.Name
        if ($LASTEXITCODE -ne 0 -or @($resources).Count -ne 2 -or $resources[1] -isnot [string]) {
            throw 'Unable to inspect launcher resources.'
        }
        # Mascot.ReadSheet expects four uncompressed 32 x 32 RGBA images.
        if ($resources[0] -ne 16384) { throw 'Bad embedded mascot size.' }
        return $resources[1]
    }

    $pe = [Reflection.PortableExecutable.PEReader]::new($Stream, [Reflection.PortableExecutable.PEStreamOptions]::LeaveOpen)
    try {
        $reader = [Reflection.Metadata.PEReaderExtensions]::GetMetadataReader($pe)
        if (!$pe.PEHeaders.CorHeader.EntryPointTokenOrRelativeVirtualAddress) {
            throw 'Missing desktop entry point.'
        }
        $area = $pe.PEHeaders.CorHeader.ResourcesDirectory
        $keyResource = $null
        $hasMascot = $false
        foreach ($handle in $reader.ManifestResources) {
            $resource = $reader.GetManifestResource($handle)
            $resourceName = $reader.GetString($resource.Name)
            if ($resourceName -cne 'mascot.rgba' -and $resourceName -cne $name) { continue }
            if (!$resource.Implementation.IsNil -or $resource.Offset -gt $area.Size - 4) {
                throw "Expected an embedded $resourceName."
            }
            $block = $pe.GetSectionData($area.RelativeVirtualAddress)
            $size = [BitConverter]::ToInt32([byte[]]$block.GetContent($resource.Offset, 4), 0)
            if ($size -lt 1 -or ($resource.Offset + 4 + $size) -gt $area.Size) {
                throw "Bad embedded $resourceName size."
            }
            if ($resourceName -ceq 'mascot.rgba') {
                if ($size -ne 16384) { throw 'Bad embedded mascot size.' }
                $hasMascot = $true
                continue
            }
            if ($null -ne $keyResource) { throw 'Duplicate ReleaseKey.xml resources.' }
            if ($size -gt 8192) { throw 'Bad embedded key size.' }
            $raw = [byte[]]$block.GetContent(($resource.Offset + 4), $size)
            $keyResource = [Text.Encoding]::UTF8.GetString($raw).TrimStart([char]0xFEFF).Trim()
        }
        if (!$hasMascot) { throw 'Missing desktop mascot resource.' }
        if (!$keyResource) { throw 'Missing embedded ReleaseKey.xml.' }
        return $keyResource
    } finally { $pe.Dispose() }
}

$source = [IO.File]::ReadAllText((Join-Path $root 'launcher\desktop\ViceVisor.cs'))
if ($source -cmatch '(?m)^\[assembly:\s*AssemblyVersion\("(\d+\.\d+\.\d+\.0)"\)\]\s*$') {
    $expected = [Version]::Parse($Matches[1])
} else {
    throw 'The launcher source needs a four-part AssemblyVersion ending in .0.'
}
$pin = [IO.File]::ReadAllText((Join-Path $root 'launcher\ReleaseKey.xml')).Trim()
$file = Get-Item -LiteralPath $LauncherPath
$stream = [IO.File]::OpenRead($file.FullName)
try {
    if ($stream.Length -lt 1 -or $stream.Length -gt 16MB) { throw 'Unexpected launcher size.' }
    $id = [Reflection.AssemblyName]::GetAssemblyName($file.FullName)
    if ($id.Name -cne 'ViceVisor-Launch' -or $id.Version -ne $expected -or $expected -lt [Version]'1.1.0.0') {
        throw "Expected ViceVisor-Launch $expected built from the current checkout."
    }
    if ((Read-ViceVisorEmbeddedPin $stream) -cne $pin) {
        throw 'The launcher has a different release key from this checkout.'
    }
    $stream.Position = 0
    $hash = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash.ToLowerInvariant()
    [ordered]@{
        schema = 1
        version = $id.Version.ToString(3)
        commit = $Commit
        launcherSha256 = $hash
        launcherBytes = $stream.Length
        tag = "vice-visor-v$Version"
    }
} finally { $stream.Dispose() }
