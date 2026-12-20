#requires -Version 5.1
# Inert local fixtures. No game, downloads, compiler or machine-specific reference files.
$ErrorActionPreference = 'Stop'
$checker = Join-Path $PSScriptRoot '..\Get-ViceVisorBikeCompatibility.ps1'
$temp = (Get-Item -LiteralPath ([IO.Path]::GetTempPath())).FullName
$leaf = 'vice-compat-' + [guid]::NewGuid().ToString('N')
$sandbox = Join-Path $temp $leaf
$runtime = Join-Path $sandbox 'Unknown wrapper [test]'
$models = @('light-bee-x','ultra-bee','volta-72','ember-mx','xe-pro-r')

function Get-FixtureTree {
    $rows = foreach ($entry in Get-ChildItem -LiteralPath $sandbox -Force -Recurse | Sort-Object FullName) {
        if ($entry.PSIsContainer) { $entry.FullName }
        else { $entry.FullName + ' ' + (Get-FileHash -LiteralPath $entry.FullName -Algorithm SHA256).Hash }
    }
    $rows -join "`n"
}

function Assert-Preflight([string]$Status, [hashtable]$Reference, [string]$Override='Absent', [string]$Source='Unknown') {
    $before = Get-FixtureTree
    $result = & $checker -RuntimeDirectory $runtime @Reference
    if ((Get-FixtureTree) -cne $before) { throw 'Preflight modified the fixture tree.' }
    if ($result.Status -ne $Status -or $result.SuitableForTest -ne ($Status -eq 'Candidate') -or
        $result.OverrideStatus -ne $Override -or $result.BikeSource -ne $Source) {
        throw "Expected $Status/$Override/$Source. Got $($result.Status)/$($result.OverrideStatus)/$($result.BikeSource)."
    }
    $result
}

function Assert-Refused([hashtable]$Parameters) {
    $before = Get-FixtureTree
    $rejected = $false
    try { & $checker -RuntimeDirectory $runtime @Parameters | Out-Null } catch { $rejected = $true }
    if (!$rejected -or (Get-FixtureTree) -cne $before) { throw 'Unsafe input accepted or fixture changed.' }
}

function Write-FixtureBike([int]$Index, [int]$Mode=2, [int]$Slot=($Index+1), [switch]$WrongDonor) {
    # Minimum envelope only. This deliberately does not contain a rideable mesh.
    $bytes = [byte[]]::new(256 + 28*12 + 2*12)
    [Text.Encoding]::ASCII.GetBytes('VVBK0001').CopyTo($bytes,0)
    [BitConverter]::GetBytes([uint32]$bytes.Length).CopyTo($bytes,8)
    [BitConverter]::GetBytes([uint32]$Slot).CopyTo($bytes,12)
    $model = if ($Index -in 1,3,4 -and !$WrongDonor) { 0x502184DCCEADEC47 } else { 0x10D323D555AC74DB }
    [BitConverter]::GetBytes([uint64]$model).CopyTo($bytes,16)
    [BitConverter]::GetBytes([uint32]12).CopyTo($bytes,24)
    [BitConverter]::GetBytes([uint32]12).CopyTo($bytes,28)
    [BitConverter]::GetBytes([uint32]$Mode).CopyTo($bytes,172)
    $path = "$runtime\e-moto\$($models[$Index]).vvbike"
    [IO.File]::WriteAllBytes($path,$bytes)
    [IO.File]::WriteAllText("$path.sha256",(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash)
}

try {
    foreach ($folder in 'mods','D3D12','e-moto') {
        [void][IO.Directory]::CreateDirectory("$runtime\$folder")
    }
    [IO.File]::WriteAllText("$runtime\other.exe",'unrelated wrapper')
    [IO.File]::WriteAllText("$runtime\mods\other.asi",'untouched plugin')
    $empty = Assert-Preflight MissingFiles @{}
    if ($empty.MissingFiles.Count -ne 5 -or $empty.PairMatches) { throw 'Missing files were not reported.' }
    foreach ($file in 'vodka.exe','mods\ViceVisor.asi','mods\ViceHook.dll','SDL3.dll','D3D12\D3D12Core.dll') {
        [IO.File]::WriteAllText("$runtime\$file","fixture $file")
    }
    $trusted = @{
        TrustedRunnerSha256 = (Get-FileHash -LiteralPath "$runtime\vodka.exe").Hash.ToLowerInvariant()
        TrustedPluginSha256 = (Get-FileHash -LiteralPath "$runtime\mods\ViceVisor.asi").Hash
    }
    $bundled = $trusted.Clone()
    $bundled.BundledBikes = $true
    [IO.File]::WriteAllLines("$runtime\engine-version.txt",[string[]]@('0.7.6',$trusted.TrustedRunnerSha256,$trusted.TrustedPluginSha256))
    $unknown = Assert-Preflight Unverified @{}
    if ($unknown.PairMatches -or $unknown.OverrideIssues.Count) { throw 'Trusted a local stamp or required optional overrides.' }
    Assert-Refused @{ BundledBikes=$true }
    Assert-Refused @{ TrustedPluginSha256=$trusted.TrustedPluginSha256 }
    Assert-Refused @{ TrustedRunnerSha256=$trusted.TrustedRunnerSha256 }
    Assert-Refused @{ TrustedRunnerSha256='not-a-digest'; TrustedPluginSha256=$trusted.TrustedPluginSha256 }
    $pair = Assert-Preflight UnknownBikeSource $trusted
    if (!$pair.PairMatches) { throw 'Missed a known pair.' }
    Assert-Preflight Candidate $bundled Absent Bundled | Out-Null
    foreach ($file in 'vodka.exe','mods\ViceVisor.asi') {
        [IO.File]::WriteAllText("$runtime\$file",'different build')
        $mismatch = Assert-Preflight DifferentPair $bundled
        if ($mismatch.PairMatches) { throw "Ignored mismatched $file." }
        [IO.File]::WriteAllText("$runtime\$file","fixture $file")
    }
    foreach ($file in 'mods\ViceVisor.asi','mods\ViceHook.dll','SDL3.dll','D3D12\D3D12Core.dll') {
        [IO.File]::WriteAllText("$runtime\$file",'')
        $source = if ($file -eq 'mods\ViceVisor.asi') { 'Unknown' } else { 'Bundled' }
        $missing = Assert-Preflight MissingFiles $bundled Absent $source
        if ($missing.MissingFiles.Count -ne 1 -or $missing.MissingFiles[0] -ne $file) { throw "Ignored empty $file." }
        [IO.File]::WriteAllText("$runtime\$file","fixture $file")
    }
    Write-FixtureBike 0
    $incomplete = Assert-Preflight InvalidOverride $bundled Incomplete
    if ($incomplete.OverrideIssues.Count -ne 6) { throw 'Wrong list of missing override files.' }
    foreach ($i in 1,2,3) { Write-FixtureBike $i }
    Assert-Preflight Unverified @{} Checked LocalOverride | Out-Null
    Assert-Preflight Candidate $trusted Checked LocalOverride | Out-Null
    $arctic = "$runtime\e-moto\xe-pro-r.vvbike"
    Write-FixtureBike 4
    Assert-Preflight Candidate $trusted Checked LocalOverride | Out-Null
    [IO.File]::Delete($arctic)
    Assert-Preflight InvalidOverride $bundled Incomplete | Out-Null
    Write-FixtureBike 4
    [IO.File]::Delete("$arctic.sha256")
    Assert-Preflight InvalidOverride $bundled Incomplete | Out-Null
    Write-FixtureBike 4 -Slot 4
    Assert-Preflight InvalidOverride $trusted Invalid | Out-Null
    Write-FixtureBike 4 -WrongDonor
    Assert-Preflight InvalidOverride $trusted Invalid | Out-Null
    Write-FixtureBike 4
    [IO.File]::WriteAllText("$arctic.sha256",('0' * 64))
    Assert-Preflight InvalidOverride $trusted Invalid | Out-Null
    Write-FixtureBike 4
    Write-FixtureBike 3 -Mode 0
    Assert-Preflight InvalidOverride $bundled Invalid | Out-Null
    Write-FixtureBike 3 -Slot 1
    Assert-Preflight InvalidOverride $trusted Invalid | Out-Null
    Write-FixtureBike 3
    $sidecar = "$runtime\e-moto\ember-mx.vvbike.sha256"
    foreach ($digest in @('x',('a'*64),('b'*71))) {
        [IO.File]::WriteAllText($sidecar,$digest)
        Assert-Preflight InvalidOverride $trusted Invalid | Out-Null
    }
    [IO.File]::Delete($sidecar)
    Assert-Preflight InvalidOverride $bundled Incomplete | Out-Null
    Write-FixtureBike 3
    [IO.File]::WriteAllBytes("$runtime\e-moto\ember-mx.vvbike",[byte[]]::new(12))
    Assert-Preflight InvalidOverride $trusted Invalid | Out-Null
} finally {
    $target = Get-Item -LiteralPath $sandbox -Force
    if ($target.FullName -cne $sandbox -or $target.Name -cne $leaf -or
        ($target.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unexpected fixture directory.' }
    Remove-Item -LiteralPath $target.FullName -Recurse -Force
}
Write-Output 'Bike compatibility checks passed. No runtime files changed.'
