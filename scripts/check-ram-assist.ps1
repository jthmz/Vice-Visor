#requires -Version 5.1
# Focused checks, no personal files or running game needed.
[CmdletBinding()]
param([switch]$LabOnly, [switch]$Stress)
$ErrorActionPreference = 'Stop'
if ($Stress -and $LabOnly) { throw 'Use -Stress with the full check.' }
$priorStress = $env:LARP_TEST_4GIB
Push-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
try {
    & node scripts/tests/ram-assist-lab.cjs
    if ($LASTEXITCODE -ne 0) { throw 'RAM Assist Lab checks failed.' }
    & node scripts/tests/auto-budget.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Auto budget calculator checks failed.' }
    & node scripts/tests/route-planner.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Vice Visor route planner checks failed.' }
    & node scripts/tests/leonida-sightings.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Leonida sightings board checks failed.' }
    & node scripts/tests/vice-recorder.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Session replay checks failed.' }
    & node scripts/tests/vice-radio.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Vice Radio checks failed.' }
    if ($LabOnly) { return }
    $env:LARP_TEST_4GIB = $null
    $testArgs = @('test','--locked','--lib','-p','larp-game','-p','larp-gpu','-p','larp-hle','--',
        'ram_assist','dual_gpu','arc_layout','arc_compute','emoto::','settings::','cardmem::','pager::','modules::dstorage::','shadow::host_ram_floor','ownedslab::','overlay::','population::','gameinput::tests::')
    & cargo @testArgs
    if ($LASTEXITCODE -ne 0) { throw 'RAM Assist runtime checks failed.' }
    if ($Stress) {
        $env:LARP_TEST_4GIB = '1'
        $ErrorActionPreference = 'Continue'
        $output = & cargo test --locked --lib -p larp-hle -- asset_cache:: --nocapture 2>&1
        $result = $LASTEXITCODE
        $ErrorActionPreference = 'Stop'
        $output | ForEach-Object { Write-Output "$_" }
        if ($result -ne 0) { throw 'Asset cache stress test failed.' }
        if (-not ($output -match '4 GiB retained')) { throw 'The 4 GiB allocation was not confirmed. Check free RAM and commit headroom.' }
    }
} finally {
    $env:LARP_TEST_4GIB = $priorStress
    Pop-Location
}
