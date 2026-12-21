#requires -Version 5.1
# Standalone C++17 checks use simulated game calls only. No game data or SDK.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
if (Get-Process -Name vodka, larp -ErrorAction SilentlyContinue) {
    throw 'Close the game before starting the compiler.'
}
$root = Split-Path -Parent $PSScriptRoot
$compiler = Get-Command cl.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $compiler) { throw 'Run from x64 Developer PowerShell for Visual Studio.' }
$out = Join-Path $root 'target\vice-visor\bike-checks'
[void][IO.Directory]::CreateDirectory($out)
foreach ($suite in 'emoto', 'scenes', 'spawn', 'controls', 'electric_drive', 'rocket_flight', 'rocket_road', 'teleport', 'life', 'jason', 'story_cash', 'marina', 'spotlight') {
    $source = Join-Path $root "plugins\vice-visor\tests\$($suite)_test.cpp"
    $test = Join-Path $out "$suite.exe"
    $obj = Join-Path $out "$suite.obj"
    & $compiler.Source /nologo /EHsc /std:c++17 /utf-8 $source "/Fo$obj" "/Fe$test"
    if ($LASTEXITCODE -ne 0) { throw "$suite mock compilation failed." }
    & $test
    if ($LASTEXITCODE -ne 0) { throw "$suite mock tests failed." }
    Write-Output "Passed $suite."
}
