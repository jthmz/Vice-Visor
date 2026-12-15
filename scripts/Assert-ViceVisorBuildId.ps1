#requires -Version 5.1
# Check for stale build products without loading native code or opening a signing key.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string[]]$Path,
    [Parameter(Mandatory)][string]$ExpectedBuildId,
    [Parameter(Mandatory)][string]$Commit
)
$ErrorActionPreference = 'Stop'
if ($Commit -cnotmatch '\A[0-9a-f]{40}\z' -or $ExpectedBuildId -cnotmatch '\A[0-9a-f]{12}-[0-9]{14}\z' -or
    !$ExpectedBuildId.StartsWith($Commit.Substring(0, 12) + '-', [StringComparison]::Ordinal)) {
    throw 'Expected a build ID with the current commit prefix and a 14-digit UTC timestamp.'
}

$marker = "VODKA-BUILD-ID:$ExpectedBuildId;"
$buffer = [byte[]]::new(65536)
foreach ($file in $Path) {
    $stream = [IO.File]::OpenRead((Get-Item -LiteralPath $file).FullName)
    try {
        $found = $false
        $tail = ''
        while (($n = $stream.Read($buffer, 0, $buffer.Length)) -gt 0) {
            $chunk = $tail + [Text.Encoding]::ASCII.GetString($buffer, 0, $n)
            # Keep looking after a match so a second, conflicting ID cannot pass.
            foreach ($hit in [regex]::Matches($chunk, 'VODKA-BUILD-ID:(dev|[0-9a-f]{12}-[0-9]{14});')) {
                if ($hit.Value -cne $marker) {
                    throw "Unexpected build ID in $file. Found $($hit.Value) expected $marker"
                }
                $found = $true
            }
            # Retain enough bytes for a marker split across reads.
            $tail = $chunk.Substring([Math]::Max(0, $chunk.Length - $marker.Length + 1))
        }
        if (!$found) { throw "Missing build ID in $file. Rebuild the pair with ID $ExpectedBuildId." }
    } finally {
        $stream.Dispose()
    }
}
