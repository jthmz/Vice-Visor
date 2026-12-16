#requires -Version 5.1
# Only synthetic bytes. No signing key, build, network or running installation.
$ErrorActionPreference = 'Stop'
$read = Join-Path $PSScriptRoot '..\Get-ViceVisorEngine.ps1'
$dir = Join-Path ([IO.Path]::GetTempPath()) ('visor-[engine]-' + [guid]::NewGuid().ToString('N'))
$runner = Join-Path $dir 'runner.bin'
$plugin = Join-Path $dir 'plugin.bin'
$manifest = Join-Path $dir 'Cargo.toml'
$stamp = Join-Path $dir 'test-engine.txt'
$release = @{RunnerPath=$runner; ManifestPath=$manifest}
$studio = @{RunnerPath=$runner; Studio=$true; PluginPath=$plugin; OriginalDirectory=$dir}
function Assert-EngineRejected([hashtable]$Options,[string]$Reason) {
    try { $null = & $read @Options }
    catch {
        if ($_.Exception.Message -notmatch $Reason) { throw }
        return
    }
    throw "Expected engine rejection matching $Reason."
}
[void][IO.Directory]::CreateDirectory($dir)
try {
    [IO.File]::WriteAllLines($manifest,[string[]]@('[dependencies]','version = "0.7.3"'))
    [IO.File]::WriteAllText($runner,'VODKA-BUILD-ID:dev;')
    [IO.File]::WriteAllText($plugin,'plugin')
    Assert-EngineRejected $release 'canonical'
    [IO.File]::AppendAllLines($manifest,[string[]]@('[package] # runner','version = "0.7.6" # active'))
    Assert-EngineRejected $release 'Missing VODKA'
    $new = 'VODKA-ENGINE:0.7.6;'
    $old = 'VODKA-ENGINE:0.7.3;'
    foreach ($cut in 1,13,18) {
        [IO.File]::WriteAllText($runner,('x' * (65536 - $cut)) + $new + $new)
        if ((& $read @release) -cne '0.7.6') { throw 'Missed a split or repeated engine marker.' }
        Assert-EngineRejected $studio 'Expected VODKA 0.7.3'
    }
    foreach ($other in $old,($new + $old),($new + $new.TrimEnd(';'))) {
        [IO.File]::WriteAllText($runner,$other)
        Assert-EngineRejected $release 'mismatch'
    }
    [IO.File]::WriteAllLines($manifest,[string[]]@('[package]','version = "0.7.3"'))
    [IO.File]::WriteAllText($runner,'VODKA-BUILD-ID:dev;')
    if ((& $read @release) -cne '0.7.3') { throw 'Legacy package rejected.' }
    Assert-EngineRejected $studio 'verified VODKA'
    $exe = (Get-FileHash -LiteralPath $runner).Hash
    $asi = (Get-FileHash -LiteralPath $plugin).Hash
    [IO.File]::WriteAllLines($stamp,[string[]]@('0.7.3',$exe,$asi))
    if ((& $read @studio) -cne '0.7.3') { throw 'Legacy local pair rejected.' }
    [IO.File]::AppendAllText($plugin,'modified')
    Assert-EngineRejected $studio 'verified VODKA'
    [IO.File]::WriteAllText($runner,$new)
    Assert-EngineRejected $release 'mismatch'
    [IO.File]::WriteAllLines($manifest,[string[]]@('[package]','version = "0.07.6"'))
    Assert-EngineRejected $release 'canonical'
} finally {
    foreach ($file in $runner,$plugin,$manifest,$stamp) { [IO.File]::Delete($file) }
    [IO.Directory]::Delete($dir,$false)
}
# Use production catalog data, without running setup or loading any native DLL.
$catalog = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\..\launcher\desktop\RuntimeFiles.cs'))
$filter = Join-Path $PSScriptRoot '..\Get-ViceLifeStudioRuntime.ps1'
$members = @(& $filter -CatalogText $catalog)
$names = @($members | ForEach-Object { $_.Groups[1].Value })
if ($names.Count -ne 36 -or $names -contains 'dlss/nvngx_latewarp.dll' -or
    $names -notcontains 'dlss/nvngx_dlss.dll' -or $names -notcontains 'SDL3.dll') {
    throw 'Studio must still stage the reviewed 0.7.3 catalog.'
}
try {
    $null = & $filter -CatalogText $catalog.Replace('dlss/nvngx_latewarp.dll','dlss/new-unreviewed.dll')
    throw 'An unrelated catalog entry replaced the reviewed exclusion.'
} catch { if ($_.Exception.Message -notmatch 'runtime catalog has changed') { throw } }
Write-Output 'Vice Visor engine and Studio catalog checks passed.'
