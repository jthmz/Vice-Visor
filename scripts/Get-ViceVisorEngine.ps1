#requires -Version 5.1
# Read only the staged runner. No binary loading, network or signing key.
[CmdletBinding(DefaultParameterSetName='Release')]
param(
    [Parameter(Mandatory)][string]$RunnerPath,
    [Parameter(Mandatory, ParameterSetName='Release')][string]$ManifestPath,
    [Parameter(Mandatory, ParameterSetName='Studio')][switch]$Studio,
    [Parameter(Mandatory, ParameterSetName='Studio')][string]$PluginPath,
    [Parameter(Mandatory, ParameterSetName='Studio')][string]$OriginalDirectory
)
$ErrorActionPreference = 'Stop'
$expected = '0.7.3' # Only this engine has a supported Studio profile.
if (!$Studio) {
    if ([IO.FileInfo]::new($ManifestPath).Length -gt 65536) { throw 'Oversized runner Cargo.toml.' }
    $expected = $null
    $package = $false
    foreach ($line in [IO.File]::ReadAllLines($ManifestPath)) {
        if ($line -cmatch '^\s*\[') {
            $package = $line -cmatch '^\s*\[package\]\s*(?:#.*)?$'
        } elseif ($package -and $line -cmatch '^\s*version\s*=\s*"([^"]+)"\s*(?:#.*)?$') {
            if ($expected) { throw 'Duplicate runner package version.' }
            $expected = $Matches[1]
        }
    }
    [version]$parsed = $null
    if (!$expected -or $expected.Length -gt 16 -or ![version]::TryParse($expected,[ref]$parsed) -or
        $parsed.Build -lt 0 -or $parsed.Revision -ge 0 -or $parsed.ToString() -cne $expected) {
        throw 'Expected a canonical x.y.z version in apps/larp/Cargo.toml [package].'
    }
}

# Match the exact version marker generated from the compiled CARGO_PKG_VERSION.
# Check all copies, including markers spanning two reads. A stale build must
# never acquire the version of a newer checkout just by being repackaged.
$prefix = 'VODKA-ENGINE:'
$marker = "$prefix$expected;"
$found = $false
$buffer = [byte[]]::new(65536)
$tail = ''
$stream = [IO.File]::OpenRead($RunnerPath)
try {
    if ($stream.Length -lt 1 -or $stream.Length -gt 128MB) { throw 'Invalid runner length.' }
    while (($n = $stream.Read($buffer, 0, $buffer.Length)) -gt 0) {
        $chunk = $tail + [Text.Encoding]::ASCII.GetString($buffer, 0, $n)
        $offset = 0
        while (($offset = $chunk.IndexOf($prefix, $offset, [StringComparison]::Ordinal)) -ge 0) {
            if ($offset + $marker.Length -gt $chunk.Length -and $stream.Position -lt $stream.Length) { break }
            if ($offset + $marker.Length -gt $chunk.Length -or $chunk.Substring($offset,$marker.Length) -cne $marker) {
                throw "Runner engine mismatch. Expected VODKA $expected."
            }
            $found = $true
            $offset += $marker.Length
        }
        $tail = $chunk.Substring([Math]::Max(0,$chunk.Length - $marker.Length + 1))
    }
} finally { $stream.Dispose() }
if ($found) { return $expected }
if (!$Studio) {
    if ($expected -ceq '0.7.3') { return $expected } # Legacy release checkouts predate the marker.
    throw "Missing VODKA engine marker. Rebuild the runner from $expected."
}

# A pre-marker Studio input needs independent evidence for this exact pair,
# never the version of the current checkout. Support the published 0.4.2
# release (0308bfb) and hash-bound desktop builds of the same engine.
$exe = (Get-FileHash -LiteralPath $RunnerPath -Algorithm SHA256).Hash
$asi = (Get-FileHash -LiteralPath $PluginPath -Algorithm SHA256).Hash
if ($exe -eq '7dc9357ddd102a4e1ebd0557eebc32f460f8e4dc5aac65b1b756aed4487231f6' -and
    $asi -eq '1891dc78fa3d2da12a9538e0840224793623661028e13e38ee5ba46733be6b42') { return $expected }
foreach ($name in 'test-engine.txt','engine-version.txt') {
    $stamp = [IO.FileInfo]::new([IO.Path]::Combine($OriginalDirectory,$name))
    if (!$stamp.Exists -or $stamp.Length -gt 256 -or ($stamp.Attributes -band [IO.FileAttributes]::ReparsePoint)) { continue }
    $lines = [IO.File]::ReadAllLines($stamp.FullName)
    if ($lines.Length -eq 3 -and $lines[0] -ceq $expected -and $lines[1] -eq $exe -and $lines[2] -eq $asi) {
        return $expected
    }
}
throw 'Studio requires a verified VODKA 0.7.3 pair. Use a matching legacy dashboard build or the original 0.4.2 pair.'
