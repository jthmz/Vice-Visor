#requires -Version 5.1
<#
.SYNOPSIS
Exercise the bike lab and scooter controls offline with synthetic or private ride packages.
.DESCRIPTION
Use an x64 developer PowerShell with cl.exe and the normal Rust build tools.
This script compiles mock tests and the Rust test targets. It never opens
the game, enables the lab, installs a plugin, or writes into the model folder.
.PARAMETER BikeDirectory
Optional folder containing BOTH .vvbike files and their SHA-256 sidecars.
The ride checks reject parked-only packs. Omit for synthetic data.
#>
[CmdletBinding()]
param([ValidateNotNullOrEmpty()][string]$BikeDirectory)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$prior = $env:VICE_VISOR_BIKE_CHECK_DIR
$privateDir = $null
if ($BikeDirectory) {
    $privateDir = (Get-Item -LiteralPath $BikeDirectory).FullName
    foreach ($model in 'light-bee-x', 'ultra-bee') {
        foreach ($extension in '.vvbike', '.vvbike.sha256') {
            $file = Join-Path $privateDir ($model + $extension)
            if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing $file" }
        }
    }
}
if (Get-Process -Name vodka, larp -ErrorAction SilentlyContinue) {
    throw 'Close the game before starting the compiler.'
}
$compiler = Get-Command cl.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $compiler) { throw 'Run from x64 Developer PowerShell for Visual Studio.' }
$out = Join-Path $root 'target\vice-visor\bike-checks'
[void][IO.Directory]::CreateDirectory($out)
Push-Location -LiteralPath $root
try {
    $env:VICE_VISOR_BIKE_CHECK_DIR = $privateDir
    foreach ($suite in 'emoto', 'scenes', 'spawn', 'controls', 'teleport') {
        $source = Join-Path $root "plugins\vice-visor\tests\$($suite)_test.cpp"
        $test = Join-Path $out "$suite.exe"
        $obj = Join-Path $out "$suite.obj"
        & $compiler.Source /nologo /EHsc /std:c++17 /utf-8 $source "/Fo$obj" "/Fe$test"
        if ($LASTEXITCODE -ne 0) { throw "$suite mock compilation failed." }
        & $test
        if ($LASTEXITCODE -ne 0) { throw "$suite mock tests failed." }
    }
    & cargo check --locked -p larp --bin vodka
    if ($LASTEXITCODE -ne 0) { throw 'The Windows runner did not type-check.' }
    $filters = @(
        'emoto::', 'settings::menu::spawn::garage::', 'settings::menu::spawn::catalog::',
        'settings::menu::spawn::shop::', 'settings::visor::', 'overlay::perf::sampler::drive::',
        'settings::menu::spawn::tests::bike_cvt_', 'settings::menu::spawn::tests::live_power_stack_',
        'settings::menu::spawn::tests::all_positions_and_option_ranges_fit',
        'settings::menu::spawn::tests::offline_menu_to_plugin_and_back', 'teleport', 'modules::gameinput::script::',
        'overlay::visor::tests::'
    )
    & cargo test --locked --lib -p larp-gpu -p larp-hle -- @filters --nocapture
    if ($LASTEXITCODE -ne 0) { throw 'Bike, renderer or Garage checks failed.' }
    $kind = if ($privateDir) { 'Private' } else { 'Synthetic' }
    Write-Output "$kind bike checks passed. Rider fit and graphics still need a live test."
} finally {
    $env:VICE_VISOR_BIKE_CHECK_DIR = $prior
    Pop-Location
}
