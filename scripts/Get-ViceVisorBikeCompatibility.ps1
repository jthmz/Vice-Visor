#requires -Version 5.1
<#
.SYNOPSIS
Read-only E-Moto preflight for one local Windows runtime folder.
.DESCRIPTION
By default this inventories the expected files and reports an unknown pair.
Supply both SHA-256 values from a single independently verified Vice Visor
bike release. Never use the candidate's own files or adjacent version stamps
as the trust reference. No files are loaded as code, launched or changed.
.PARAMETER BundledBikes
Use only when the trusted reference runner includes its rideable bikes.
The switch has no effect on a mismatched pair or an incomplete override.
.EXAMPLE
.\scripts\Get-ViceVisorBikeCompatibility.ps1 -RuntimeDirectory "$env:LOCALAPPDATA\ViceVisor\runtime"
.EXAMPLE
.\scripts\Get-ViceVisorBikeCompatibility.ps1 -RuntimeDirectory C:\Rides\Play -TrustedRunnerSha256 $knownRunner -TrustedPluginSha256 $knownPlugin -BundledBikes
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][Alias('Path')][ValidateNotNullOrEmpty()][string]$RuntimeDirectory,
    [ValidatePattern('\A[0-9a-fA-F]{64}\z')][string]$TrustedRunnerSha256,
    [ValidatePattern('\A[0-9a-fA-F]{64}\z')][string]$TrustedPluginSha256,
    [switch]$BundledBikes
)
$ErrorActionPreference = 'Stop'
$reference = $PSBoundParameters.ContainsKey('TrustedRunnerSha256')
if ($reference -ne $PSBoundParameters.ContainsKey('TrustedPluginSha256') -or ($BundledBikes -and !$reference)) {
    throw 'Provide both trusted hashes from one known-good E-Moto pair, or omit all reference parameters.'
}
if ($RuntimeDirectory -match '^[\\/]{2}|::' -or [string]::IsNullOrWhiteSpace($RuntimeDirectory)) {
    throw 'Choose a local runtime folder.'
}
$root = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($RuntimeDirectory)
if ($root -notmatch '^[A-Za-z]:\\[^:]*$' -or
    [IO.DriveInfo]::new([IO.Path]::GetPathRoot($root)).DriveType -notin 'Fixed','Removable','Ram') {
    throw 'Choose a local runtime folder.'
}

# Never follow junctions into another profile. Only the fixed paths below
# are examined. No recursive discovery, registry lookups or manifest trust.
function Assert-BikePath([string]$Path) {
    $parent = [IO.Path]::GetDirectoryName($Path)
    if ($parent) { Assert-BikePath $parent }
    try { $attributes = [IO.File]::GetAttributes($Path) }
    catch [IO.FileNotFoundException], [IO.DirectoryNotFoundException] { return }
    if ($attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw "Linked path refused. Select the real local folder instead. $Path"
    }
}
Assert-BikePath $root
if (![IO.Directory]::Exists($root)) { throw 'Select an existing local runtime folder.' }
function Get-BikeFile([string]$Name) {
    $path = [IO.Path]::Combine($root,$Name)
    Assert-BikePath $path
    if ([IO.Directory]::Exists($path)) { throw "Expected a file at $Name." }
    if ([IO.File]::Exists($path)) { return [IO.FileInfo]::new($path) }
}

# Check the bounded envelope and slot against emoto/pack.rs. The runner
# alone validates the vertex data, rig, tire and camera fit.
function Test-BikeEnvelope([IO.FileInfo]$Pack, [IO.FileInfo]$Sidecar, [int]$Slot) {
    $sum = [IO.File]::OpenRead($Sidecar.FullName)
    try {
        if ($sum.Length -lt 64 -or $sum.Length -gt 70) { return 'invalid checksum file' }
        $bytes = [byte[]]::new($sum.Length)
        if ($sum.Read($bytes,0,$bytes.Length) -ne $bytes.Length) { return 'short checksum read' }
        $expected = [Text.Encoding]::ASCII.GetString($bytes).Trim()
        if ($expected -notmatch '\A[0-9a-fA-F]{64}\z') { return 'invalid checksum file' }
    } finally { $sum.Dispose() }

    $data = [IO.File]::OpenRead($Pack.FullName)
    try {
        if ($data.Length -lt 256 -or $data.Length -gt (256 + 28*65535 + 2*144000)) { return 'invalid size' }
        $header = [byte[]]::new(256)
        if ($data.Read($header,0,256) -ne 256) { return 'short header read' }
        $model = if ($Slot -in 1,3) { 0x10D323D555AC74DB } else { 0x502184DCCEADEC47 }
        $vertices = [BitConverter]::ToUInt32($header,24)
        $indices = [BitConverter]::ToUInt32($header,28)
        if ([Text.Encoding]::ASCII.GetString($header,0,8) -cne 'VVBK0001' -or
            [BitConverter]::ToUInt32($header,8) -ne $data.Length -or
            [BitConverter]::ToUInt32($header,12) -ne $Slot -or
            [BitConverter]::ToUInt64($header,16) -ne $model -or
            [BitConverter]::ToUInt32($header,172) -ne 2 -or
            $vertices -lt 12 -or $vertices -gt 65535 -or
            $indices -lt 12 -or $indices -gt 144000 -or $indices % 3 -ne 0 -or
            $data.Length -ne 256 + 28*$vertices + 2*$indices) {
            return 'invalid manual-fit header, model or slot'
        }
        $data.Position = 0
        if ((Get-FileHash -InputStream $data -Algorithm SHA256).Hash -ne $expected) { return 'checksum mismatch' }
    } finally { $data.Dispose() }
}

$runner = 'vodka.exe'
$plugin = 'mods\ViceVisor.asi'
$hashes = @{}
$missing = @(foreach ($name in $runner,$plugin,'mods\ViceHook.dll','SDL3.dll','D3D12\D3D12Core.dll') {
    $file = Get-BikeFile $name
    if (!$file -or !$file.Length) { $name; continue }
    if ($name -in $runner,$plugin) {
        if ($file.Length -gt 128MB) { throw "Unsupported size for $name." }
        $hashes[$name] = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
    }
})
$matchesPair = $reference -and $hashes[$runner] -eq $TrustedRunnerSha256 -and
    $hashes[$plugin] -eq $TrustedPluginSha256

$models = @('light-bee-x','ultra-bee','volta-72','ember-mx','xe-pro-r')
$present = 0
$expectedFiles = 0
$issues = @(for ($i = 0; $i -lt $models.Count; $i++) {
    $name = "e-moto\$($models[$i]).vvbike"
    $pack = Get-BikeFile $name
    $sidecar = Get-BikeFile "$name.sha256"
    # A four-bike release has no Arctic override. Check both files if either exists.
    if ($models[$i] -eq 'xe-pro-r' -and !$pack -and !$sidecar) { continue }
    $expectedFiles += 2
    if ($pack) { $present++ } else { "Missing $name" }
    if ($sidecar) { $present++ } else { "Missing $name.sha256" }
    if ($pack -and $sidecar) {
        $issue = Test-BikeEnvelope $pack $sidecar ($i + 1)
        if ($issue) { "$name - $issue" }
    }
})
$override = if ($present -eq 0) { 'Absent' } elseif ($present -lt $expectedFiles) { 'Incomplete' }
    elseif ($issues.Count) { 'Invalid' } else { 'Checked' }
if (!$present) { $issues = @() }
$source = if ($override -eq 'Checked') { 'LocalOverride' }
    elseif ($override -eq 'Absent' -and $matchesPair -and $BundledBikes) { 'Bundled' }
    else { 'Unknown' }
$status = if ($missing.Count) { 'MissingFiles' }
    elseif (!$reference) { 'Unverified' }
    elseif (!$matchesPair) { 'DifferentPair' }
    elseif ($override -in 'Incomplete','Invalid') { 'InvalidOverride' }
    elseif ($source -eq 'Unknown') { 'UnknownBikeSource' }
    else { 'Candidate' }

[pscustomobject]@{
    RuntimeDirectory = $root
    Status = $status
    SuitableForTest = $status -eq 'Candidate'
    PairMatches = $matchesPair
    RunnerSha256 = $hashes[$runner]
    PluginSha256 = $hashes[$plugin]
    MissingFiles = $missing
    OverrideStatus = $override
    OverrideIssues = $issues
    BikeSource = $source
    Guidance = if ($status -eq 'Candidate') {
        'Check dependencies and model provenance before a separate offline test. Back up saves, then use F10 > Spawn > E-Moto.'
    } else {
        'Leave this folder untouched. Use a separate, verified Vice Visor VODKA build side by side with its own runtime, mods and saves. Do not copy a plugin into another wrapper.'
    }
    Limitations = 'Only the runner and plugin are matched to caller-supplied hashes. Runtime DLLs are checked for presence only. Pack headers and checksums cannot prove trust, geometry, game compatibility or riding behavior.'
}
