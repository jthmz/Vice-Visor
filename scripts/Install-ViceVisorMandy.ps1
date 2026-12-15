#requires -Version 5.1
<#
.SYNOPSIS
Check the selected VODKA install for Mandy Love. No download by default.
.PARAMETER RunnerPath
Path to the vodka.exe you play with. Defaults to the Vice Visor desktop shortcut's runtime.
.PARAMETER AcceptNativeMod
Download and install the pinned third-party native plugin for Xbox build 1.0.2.1.
This runs code on your PC the next time VODKA starts. Back up saves first.
.EXAMPLE
.\scripts\Install-ViceVisorMandy.ps1 -RunnerPath 'D:\VODKA\vodka.exe' -AcceptNativeMod
#>
[CmdletBinding(SupportsShouldProcess)]
param(
    [ValidateNotNullOrEmpty()][string]$RunnerPath,
    [switch]$AcceptNativeMod
)
$ErrorActionPreference = 'Stop'
if (-not $PSBoundParameters.ContainsKey('RunnerPath')) {
    $privateRuntime = Join-Path $env:LOCALAPPDATA 'ViceVisor\runtime'
    $RunnerPath = if ([IO.File]::Exists((Join-Path $privateRuntime 'vice-visor-local.txt'))) {
        Join-Path $privateRuntime 'vodka.exe'
    } else {
        Join-Path $env:LOCALAPPDATA 'AmericasLauncher\sources\vodka\target\release\vodka.exe'
    }
}
$commit = 'e72b195ef71d8f527fcd70b20117cdd44d3de22b'
$uri = "https://raw.githubusercontent.com/UnrisenWeaver/mandy-love-vodka/$commit/mod/mandy-love.asi"
$expected = '3A9ED87FAF2335F580DACA17C58D6E64F51EA125722999C5A770AB65E7981FE3'
$runner = Get-Item -LiteralPath $RunnerPath -Force
if ($runner -isnot [IO.FileInfo] -or $runner.Name -ne 'vodka.exe' -or
    ($runner.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw 'Choose the actual vodka.exe with -RunnerPath.'
}
$mods = Join-Path $runner.DirectoryName 'mods'
$target = Join-Path $mods 'mandy-love.asi'

function Assert-MandyDestination {
    if ([IO.File]::Exists((Join-Path $runner.DirectoryName 'vice-visor-wardrobe.txt')) -or
        [IO.File]::Exists((Join-Path $runner.DirectoryName 'plugins\modmee.asi'))) {
        throw 'Keep Mandy Love separate from the full clothes editor. Choose a different runtime.'
    }
    if (([string]$env:LARP_NO_MODS).Trim() -eq '1') { throw 'Native mods are disabled by LARP_NO_MODS.' }
    $folders = @($mods)
    if ($env:LARP_MODS_DIR) {
        $extra = (Get-Item -LiteralPath $env:LARP_MODS_DIR -Force).FullName.TrimEnd('\')
        if ($extra -ne $mods) { $folders += $extra }
    }
    foreach ($folder in $folders) {
        if (-not (Test-Path -LiteralPath $folder)) { continue }
        $dir = Get-Item -LiteralPath $folder -Force
        if ($dir -isnot [IO.DirectoryInfo] -or ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Choose a regular mods directory. Check $folder"
        }
        foreach ($file in Get-ChildItem -LiteralPath $folder -Force) {
            if ($file.Name -notmatch '^(mandy[-_ ]?love|protagonist[-_ ]?swap)') { continue }
            if ($file.PSIsContainer -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw "Unexpected mod path. Check $($file.FullName)"
            }
            if ($file.FullName -eq $target) { continue }
            if ($folder -eq $mods -and $file.Name -in 'protagonist-swap.ini','protagonist-swap.log' -and
                [IO.File]::Exists($target)) { continue }
            throw "Existing swap mod or custom file. Review $($file.FullName) before installing."
        }
    }
}

function Assert-MandyStopped {
    foreach ($process in Get-Process -Name vodka -ErrorAction SilentlyContinue) {
        if (-not $process.Path -or $process.Path -eq $runner.FullName) {
            throw 'Close VODKA before installing Mandy Love.'
        }
    }
}

Write-Host "Mandy Love for Xbox build 1.0.2.1 only. Checking $target"
Write-Warning 'Back up saves first. After a character or wardrobe change, save in a new slot and reload once.'
Assert-MandyDestination
if ([IO.File]::Exists($target)) {
    if ((Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash -ne $expected) {
        throw 'Existing mandy-love.asi differs from the pinned build. Nothing was overwritten.'
    }
    Write-Host 'The pinned Mandy Love plugin is already installed. Settings were left alone.'
    return
}
if (-not $AcceptNativeMod) {
    Write-Host 'Check only. To install third-party native code from UnrisenWeaver/mandy-love-vodka, add -AcceptNativeMod.'
    return
}
Assert-MandyStopped
if (-not $PSCmdlet.ShouldProcess($target, 'Download, verify and install Mandy Love')) { return }
[void][IO.Directory]::CreateDirectory($mods)
$part = Join-Path $mods ("vv-" + [guid]::NewGuid().ToString('N') + '.part')
try {
    Invoke-WebRequest -Uri $uri -UseBasicParsing -MaximumRedirection 0 -TimeoutSec 90 -OutFile $part
    if ((Get-FileHash -LiteralPath $part -Algorithm SHA256).Hash -ne $expected) {
        throw 'SHA-256 mismatch. The downloaded plugin was rejected.'
    }
    Assert-MandyStopped
    Assert-MandyDestination
    # Same-volume publication. File.Move fails if another installer won the race.
    [IO.File]::Move($part, $target)
    Write-Host "Installed mandy-love.asi (SHA-256 $expected)."
    Write-Host 'Start VODKA with native mods enabled. Check F10 > Player > Play Lucia as > Mandy.'
} finally {
    if ([IO.File]::Exists($part)) { [IO.File]::Delete($part) }
}
