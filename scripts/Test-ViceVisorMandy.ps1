#requires -Version 5.1
# Offline fixtures only. Never download or load a plugin.
[CmdletBinding()]
param()
if ($MyInvocation.InvocationName -eq '.') { throw 'Run these tests as a script to isolate test doubles.' }
$ErrorActionPreference = 'Stop'
# Windows PowerShell 5.1 exports Get-FileHash as a function. Load the
# module before defining local test doubles so auto-loading cannot replace them.
Import-Module Microsoft.PowerShell.Utility
$install = Join-Path $PSScriptRoot 'Install-ViceVisorMandy.ps1'
$temp = (Resolve-Path -LiteralPath ([IO.Path]::GetTempPath())).ProviderPath
$name = 'ViceVisor-MandyTests-' + [guid]::NewGuid().ToString('N')
$dir = [IO.Path]::GetFullPath((Join-Path $temp $name))
$exe = Join-Path $dir 'vodka.exe'
$folder = Join-Path $dir 'mods'
$plugin = Join-Path $folder 'mandy-love.asi'
$ini = Join-Path $folder 'protagonist-swap.ini'
$oldExtra = $env:LARP_MODS_DIR
$oldDisabled = $env:LARP_NO_MODS
$oldLocal = $env:LOCALAPPDATA
$fixture = @{ downloads = 0; running = $false; race = $false; payload = 'bad' }

function Get-Process {
    param($Name, $ErrorAction)
    if ($fixture.running) { [pscustomobject]@{ Path = $exe } }
}
function Invoke-WebRequest {
    param($Uri, $OutFile, $MaximumRedirection, $TimeoutSec, [switch]$UseBasicParsing)
    $fixture.downloads++
    if ($Uri -cne 'https://raw.githubusercontent.com/UnrisenWeaver/mandy-love-vodka/e72b195ef71d8f527fcd70b20117cdd44d3de22b/mod/mandy-love.asi' -or
        $MaximumRedirection -ne 0 -or $OutFile -notlike "$folder\*.part") { throw 'Unexpected request.' }
    [IO.File]::WriteAllText($OutFile, $fixture.payload)
    if ($fixture.race) { [IO.File]::WriteAllText($plugin, 'other installer') }
}
function Get-FileHash {
    param($LiteralPath, $Algorithm)
    # Only the inert success fixture simulates the reviewed upstream digest.
    if ($Algorithm -eq 'SHA256' -and [IO.File]::ReadAllText($LiteralPath) -ceq 'fixture') {
        return [pscustomobject]@{ Hash = '3A9ED87FAF2335F580DACA17C58D6E64F51EA125722999C5A770AB65E7981FE3' }
    }
    [pscustomobject]@{ Hash = 'invalid' }
}
function Assert-MandyRefusal([string]$Pattern) {
    try { & $install -RunnerPath $exe -AcceptNativeMod -WarningAction SilentlyContinue }
    catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw }
        return
    }
    throw "Expected refusal matching $Pattern"
}

[void][IO.Directory]::CreateDirectory($dir)
try {
    $env:LOCALAPPDATA = $dir
    $env:LARP_MODS_DIR = $null
    $env:LARP_NO_MODS = $null
    [IO.File]::WriteAllText($exe, 'runner fixture')
    & $install -RunnerPath $exe
    & $install -RunnerPath $exe -AcceptNativeMod -WhatIf
    if ((Test-Path -LiteralPath $folder) -or $fixture.downloads) { throw 'Dry run changed the fixture.' }
    foreach ($file in 'vice-visor-wardrobe.txt','plugins\modmee.asi') {
        $path = Join-Path $dir $file
        [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($path))
        [IO.File]::WriteAllText($path, 'wardrobe fixture')
        Assert-MandyRefusal 'full clothes editor'
        if ($fixture.downloads -or [IO.File]::ReadAllText($path) -ne 'wardrobe fixture') { throw 'Wardrobe conflict changed files.' }
        [IO.File]::Delete($path)
    }
    $fixture.running = $true
    Assert-MandyRefusal 'Close VODKA'
    $fixture.running = $false
    $env:LARP_NO_MODS = '1'
    Assert-MandyRefusal 'disabled'
    $env:LARP_NO_MODS = $null
    $env:LARP_MODS_DIR = [IO.Directory]::CreateDirectory((Join-Path $dir 'extra')).FullName
    [IO.File]::WriteAllText((Join-Path $env:LARP_MODS_DIR 'mandy-love.asi'), 'custom')
    Assert-MandyRefusal 'Existing swap'
    $env:LARP_MODS_DIR = $null
    [void][IO.Directory]::CreateDirectory($folder)
    foreach ($file in 'protagonist-swap.asi','ProtagonistSwapMod.dll','protagonist-swap.ini','mandy-love.asi.disabled','mandy-love.asi') {
        $path = Join-Path $folder $file
        [IO.File]::WriteAllText($path, 'custom')
        Assert-MandyRefusal 'Existing'
        if ([IO.File]::ReadAllText($path) -ne 'custom') { throw "Changed $file" }
        [IO.File]::Delete($path)
    }
    if ($fixture.downloads) { throw 'Conflict triggered a download.' }
    Assert-MandyRefusal 'SHA-256 mismatch'
    if (Get-ChildItem -LiteralPath $folder -Force) { throw 'Rejected payload left files behind.' }
    $fixture.payload = 'fixture'
    $fixture.race = $true
    Assert-MandyRefusal 'Move'
    if ([IO.File]::ReadAllText($plugin) -ne 'other installer') { throw 'Overwrote a concurrent install.' }
    [IO.File]::Delete($plugin)
    $fixture.race = $false
    & $install -RunnerPath $exe -AcceptNativeMod
    [IO.File]::WriteAllText($ini, 'custom')
    & $install -RunnerPath $exe -AcceptNativeMod
    if ($fixture.downloads -ne 3 -or [IO.File]::ReadAllText($plugin) -ne 'fixture' -or
        [IO.File]::ReadAllText($ini) -ne 'custom' -or @(Get-ChildItem -LiteralPath $folder -Force).Count -ne 2) {
        throw 'Install, cleanup or repeat check failed.'
    }
    # A private runtime alone is insufficient. The marker must be a file.
    $stock = Join-Path $dir 'AmericasLauncher\sources\vodka\target\release'
    $privateRuntime = Join-Path $dir 'ViceVisor\runtime'
    $marker = Join-Path $privateRuntime 'vice-visor-local.txt'
    foreach ($parent in $stock,$privateRuntime) {
        [void][IO.Directory]::CreateDirectory($parent)
        [IO.File]::WriteAllText((Join-Path $parent 'vodka.exe'), 'runner fixture')
    }
    $folder = Join-Path $stock 'mods'
    & $install -AcceptNativeMod
    if (-not [IO.File]::Exists((Join-Path $folder 'mandy-love.asi'))) { throw 'Expected Americas Launcher runtime.' }
    [void][IO.Directory]::CreateDirectory($marker)
    & $install -AcceptNativeMod
    [IO.Directory]::Delete($marker)
    [IO.File]::WriteAllText($marker, 'local')
    $folder = Join-Path $privateRuntime 'mods'
    & $install -AcceptNativeMod
    if (-not [IO.File]::Exists((Join-Path $folder 'mandy-love.asi'))) { throw 'Expected private runtime.' }
    [IO.File]::WriteAllText((Join-Path $folder 'mandy-love.asi'), 'custom')
    & $install -RunnerPath $exe -AcceptNativeMod
    if ($fixture.downloads -ne 5) { throw 'Explicit runner did not take precedence.' }
    Write-Host 'Mandy Love offline installer tests passed.'
} finally {
    $env:LOCALAPPDATA = $oldLocal
    $env:LARP_MODS_DIR = $oldExtra
    $env:LARP_NO_MODS = $oldDisabled
    $actual = Get-Item -LiteralPath $dir -Force
    if ($actual.FullName -ne $dir -or $actual.Name -ne $name -or
        ($actual.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Unexpected test directory. Cleanup skipped.'
    }
    Remove-Item -LiteralPath $actual.FullName -Recurse -Force
}
