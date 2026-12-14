#requires -Version 5.1
<#
.SYNOPSIS
Build and install the optional Vice Visor desktop launcher for Windows.
.DESCRIPTION
Uses the .NET Framework compiler and the public release key in this checkout.
Installation checks the existing Americas Launcher setup without starting
the game. The desktop shortcut uses a new launcher filename. The original
ViceVisor.exe and the updates-off preference stay in place.
.PARAMETER BuildOnly
Build the launcher and icon without checking or changing the game setup,
desktop or installed launcher. The default output is target\vice-visor\desktop.
.PARAMETER OutputDirectory
Choose a build directory with -BuildOnly.
.EXAMPLE
.\scripts\Install-ViceVisorShortcut.ps1 -BuildOnly -OutputDirectory .\target\shortcut
.EXAMPLE
.\scripts\Install-ViceVisorShortcut.ps1
#>
[CmdletBinding()]
param(
    [switch]$BuildOnly,
    [ValidateNotNullOrEmpty()][string]$OutputDirectory
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$compiler = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$sources = Join-Path $root 'launcher\desktop'
$main = Join-Path $sources 'ViceVisor.cs'
$updates = Join-Path $sources 'Updates.cs'
$key = Join-Path $root 'launcher\ReleaseKey.xml'
$iconName = 'ViceVisor-Sunset.ico'
$icon = Join-Path $sources $iconName
$exeName = 'ViceVisor-Launch.exe'

foreach ($file in @($compiler, $main, $updates, $key, $icon)) {
    if (-not [IO.File]::Exists($file)) { throw "Missing build input $file" }
}

if ($BuildOnly) {
    $destination = if ($OutputDirectory) {
        $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
    } else {
        Join-Path $root 'target\vice-visor\desktop'
    }
} else {
    if ($OutputDirectory) { throw 'Use -OutputDirectory only with -BuildOnly.' }
    $destination = Join-Path $env:LOCALAPPDATA 'ViceVisor'
    $homeDir = Join-Path $env:LOCALAPPDATA 'AmericasLauncher'
    $privateRuntime = Join-Path $destination 'runtime'
    $release = if ([IO.File]::Exists((Join-Path $privateRuntime 'vice-visor-local.txt'))) {
        $privateRuntime
    } else {
        Join-Path $homeDir 'sources\vodka\target\release'
    }
    foreach ($file in @('vodka.exe', 'mods\ViceVisor.asi', 'mods\ViceHook.dll')) {
        if (-not [IO.File]::Exists((Join-Path $release $file))) {
            throw "Install $file under $release before installing this shortcut."
        }
    }
    if (-not [IO.File]::Exists((Join-Path $homeDir 'config.json'))) {
        throw 'Configure your game path in Americas Launcher first.'
    }
    $desktop = [Environment]::GetFolderPath('DesktopDirectory')
    if (-not [IO.Directory]::Exists($desktop)) { throw 'Could not find the current user desktop.' }
    $link = Join-Path $desktop 'Vice Visor.lnk'
    $shell = New-Object -ComObject WScript.Shell
}

$exePath = Join-Path $destination $exeName
$iconPath = Join-Path $destination $iconName
$id = [guid]::NewGuid().ToString('N')
$stage = Join-Path $destination ".build-$id"
$stagedExe = Join-Path $stage $exeName
$stagedIcon = Join-Path $stage $iconName
$stagedLink = $null
$backup = Join-Path $destination "backups\shortcut-$id"

# Each replacement is local to its own volume, including redirected desktops.
# Keep previous installed files together for manual rollback.
function Publish-ViceVisorFile([string]$Source, [string]$Target) {
    if ([IO.File]::Exists($Target)) {
        if (-not $BuildOnly) {
            [void][IO.Directory]::CreateDirectory($backup)
            [IO.File]::Copy($Target, (Join-Path $backup ([IO.Path]::GetFileName($Target))))
        }
        $old = "$Target.$id.old"
        [IO.File]::Replace($Source, $Target, $old, $true)
        [IO.File]::Delete($old)
    } else {
        [IO.File]::Move($Source, $Target)
    }
}

[void][IO.Directory]::CreateDirectory($stage)
try {
    $options = @(
        '/nologo', '/target:winexe', '/optimize+',
        '/r:System.Web.Extensions.dll', '/r:System.Windows.Forms.dll', '/r:System.Net.Http.dll',
        "/resource:$key,ReleaseKey.xml", "/win32icon:$icon", "/out:$stagedExe",
        $main, $updates
    )
    & $compiler @options
    if ($LASTEXITCODE -ne 0 -or -not [IO.File]::Exists($stagedExe)) {
        throw 'Vice Visor launcher compilation failed.'
    }
    [IO.File]::Copy($icon, $stagedIcon)
    if (-not $BuildOnly) {
        # Let the launcher's own path resolver handle relative GameExe paths.
        $check = Start-Process -FilePath $stagedExe -ArgumentList '--check' -WorkingDirectory $release -WindowStyle Hidden -Wait -PassThru
        if ($check.ExitCode -ne 0) {
            throw 'Launcher check failed. Verify GameFolder and GameExe in Americas Launcher.'
        }
        $stagedLink = Join-Path $desktop "Vice Visor-$id.lnk"
        $shortcut = $shell.CreateShortcut($stagedLink)
        $shortcut.TargetPath = $exePath
        $shortcut.Arguments = ''
        $shortcut.WorkingDirectory = $release
        $shortcut.IconLocation = "$iconPath,0"
        $shortcut.Description = 'Launch Vice Visor for offline story mode'
        $shortcut.Save()
        $readback = $shell.CreateShortcut($stagedLink)
        if ($readback.TargetPath -ne $exePath -or $readback.Arguments -or
            $readback.WorkingDirectory -ne $release -or $readback.IconLocation -ne "$iconPath,0") {
            throw 'Windows could not save the requested shortcut.'
        }
        if (Test-Path -LiteralPath $link) {
            $existing = $shell.CreateShortcut($link)
            $allowed = @($exePath, (Join-Path $destination 'ViceVisor.exe'))
            if ($existing.TargetPath -notin $allowed -or $existing.Arguments) {
                throw "An unrelated shortcut already exists at $link. It was left unchanged."
            }
        }
    }
    Publish-ViceVisorFile $stagedExe $exePath
    Publish-ViceVisorFile $stagedIcon $iconPath
    if ($BuildOnly) {
        Write-Output "Built $exePath and $iconPath"
    } else {
        Publish-ViceVisorFile $stagedLink $link
        Write-Output "Installed $link"
        if ([IO.Directory]::Exists($backup)) { Write-Output "Backed up previous files in $backup" }
    }
} finally {
    foreach ($temporary in @($stagedLink, $stagedExe, $stagedIcon)) {
        if ($temporary -and [IO.File]::Exists($temporary)) { [IO.File]::Delete($temporary) }
    }
    [IO.Directory]::Delete($stage)
}
