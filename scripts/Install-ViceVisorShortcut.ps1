#requires -Version 5.1
<#
.SYNOPSIS
Build and install the Vice Visor desktop launcher and Mods Manager for Windows.
.DESCRIPTION
Uses the .NET Framework compiler and the public release key in this checkout.
Launcher installation checks the existing Americas Launcher setup without
starting the game. The original ViceVisor.exe and the updates-off preference
stay in place. Installing the manager does not download or enable any mods.
.PARAMETER BuildOnly
Build the selected apps without checking or changing the game setup,
desktop or installed launcher. The default output is target\vice-visor\desktop.
.PARAMETER OutputDirectory
Choose a build directory with -BuildOnly.
.PARAMETER ModsOnly
Build or install just Vice Visor Mods. Leave the play shortcut and launcher alone.
.PARAMETER DirectPlay
Make the Vice Visor shortcut start the game directly instead of opening the
dashboard. The same executable supports both modes.
.EXAMPLE
.\scripts\Install-ViceVisorShortcut.ps1 -BuildOnly -OutputDirectory .\target\shortcut
.EXAMPLE
.\scripts\Install-ViceVisorShortcut.ps1 -ModsOnly
.EXAMPLE
.\scripts\Install-ViceVisorShortcut.ps1
#>
[CmdletBinding()]
param(
    [switch]$BuildOnly,
    [ValidateNotNullOrEmpty()][string]$OutputDirectory,
    [switch]$ModsOnly,
    [switch]$DirectPlay
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$compiler = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$sources = Join-Path $root 'launcher\desktop'
$main = Join-Path $sources 'ViceVisor.cs'
$updates = Join-Path $sources 'Updates.cs'
$dashboard = @('Home.cs','Cover.cs','RuntimePanel.cs','RuntimeFiles.cs','SourceBuild.cs','mods\Artwork.cs','mods\Arcade.cs','mods\Coast.cs','mods\Mascot.cs','mods\Opening.cs','mods\Tile.cs') |
    ForEach-Object { Join-Path $sources $_ }
$mascot = Join-Path $root 'crates\larp-gpu\src\overlay\visor\mascot.rgba'
$key = Join-Path $root 'launcher\ReleaseKey.xml'
$iconName = 'ViceVisor-Sunset.ico'
$icon = Join-Path $sources $iconName
$exeName = 'ViceVisor-Launch.exe'
$modsExeName = 'ViceVisor-Mods.exe'
$modsIcon = Join-Path $sources 'ViceVisor-Mods.ico'
$modsSources = @(Get-ChildItem -LiteralPath (Join-Path $sources 'mods') -File -Filter '*.cs' |
    Sort-Object Name | Select-Object -ExpandProperty FullName)
if (-not $modsSources.Count) { throw 'Missing Mods Manager sources.' }

$inputs = @($compiler, $modsIcon, $mascot)
if (-not $ModsOnly) { $inputs += @($main, $updates, $key, $icon) + $dashboard }
foreach ($file in $inputs) {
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
    if (-not $ModsOnly) {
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
    }
    $desktop = [Environment]::GetFolderPath('DesktopDirectory')
    if (-not [IO.Directory]::Exists($desktop)) { throw 'Could not find the current user desktop.' }
    $link = Join-Path $desktop 'Vice Visor.lnk'
    $modsLink = Join-Path $desktop 'Vice Visor Mods.lnk'
    $shell = New-Object -ComObject WScript.Shell
}

$exePath = Join-Path $destination $exeName
$modsExePath = Join-Path $destination $modsExeName
$iconPath = Join-Path $destination $iconName
$id = [guid]::NewGuid().ToString('N')
$stage = Join-Path $destination ".build-$id"
$stagedExe = Join-Path $stage $exeName
$stagedModsExe = Join-Path $stage $modsExeName
$stagedIcon = Join-Path $stage $iconName
$stagedLink = $null
$stagedModsLink = $null
$backup = Join-Path $destination "backups\shortcut-$id"

# Validate both shortcuts before replacing any files on the desktop.
function Assert-ViceVisorDesktopLink([string]$LinkPath, [string[]]$Allowed) {
    if (Test-Path -LiteralPath $LinkPath) {
        if (-not [IO.File]::Exists($LinkPath)) { throw "Cannot create shortcut at $LinkPath." }
        $existing = $shell.CreateShortcut($LinkPath)
        $dashboardLink = $existing.TargetPath -eq $exePath -and $existing.Arguments -ceq '--home'
        if ($existing.TargetPath -notin $Allowed -or ($existing.Arguments -and -not $dashboardLink)) {
            throw "An unrelated shortcut already exists at $LinkPath. It was left unchanged."
        }
    }
}

function New-ViceVisorDesktopLink {
    param(
        [string]$Staged, [string]$Target, [string]$WorkingDirectory,
        [string]$IconFile, [string]$Description, [string]$Arguments = ''
    )
    $shortcut = $shell.CreateShortcut($Staged)
    $shortcut.TargetPath = $Target
    $shortcut.Arguments = $Arguments
    $shortcut.WorkingDirectory = $WorkingDirectory
    $shortcut.IconLocation = "$IconFile,0"
    $shortcut.Description = $Description
    $shortcut.Save()
    $readback = $shell.CreateShortcut($Staged)
    if ($readback.TargetPath -ne $Target -or $readback.Arguments -cne $Arguments -or
        $readback.WorkingDirectory -ne $WorkingDirectory -or $readback.IconLocation -ne "$IconFile,0") {
        throw "Windows could not save the requested shortcut for $Target."
    }
}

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
    $common = @(
        '/nologo', '/target:winexe', '/optimize+', '/langversion:5', '/utf8output', '/codepage:65001',
        '/r:System.Web.Extensions.dll', '/r:System.Windows.Forms.dll', '/r:System.Net.Http.dll',
        "/resource:$mascot,mascot.rgba", '/r:System.Drawing.dll'
    )
    $modsOptions = $common + @(
        '/r:System.Xml.dll', '/r:System.Core.dll',
        "/win32icon:$modsIcon", "/out:$stagedModsExe"
    )
    & $compiler @modsOptions @modsSources
    if ($LASTEXITCODE -ne 0 -or -not [IO.File]::Exists($stagedModsExe)) {
        throw 'Vice Visor Mods Manager compilation failed.'
    }
    if (-not $ModsOnly) {
        $options = $common + @(
            "/resource:$key,ReleaseKey.xml", "/win32icon:$icon", "/out:$stagedExe",
            '/r:System.IO.Compression.dll', $main, $updates
        )
        & $compiler @options @dashboard
        if ($LASTEXITCODE -ne 0 -or -not [IO.File]::Exists($stagedExe)) {
            throw 'Vice Visor launcher compilation failed.'
        }
        [IO.File]::Copy($icon, $stagedIcon)
    }
    if (-not $BuildOnly) {
        $stagedModsLink = Join-Path $desktop "Vice Visor Mods-$id.lnk"
        New-ViceVisorDesktopLink $stagedModsLink $modsExePath $destination $modsExePath 'Manage Vice Visor story mods'
        if (-not $ModsOnly) {
            # Let the launcher's own path resolver handle relative GameExe paths.
            $check = Start-Process -FilePath $stagedExe -ArgumentList '--check' -WorkingDirectory $release -WindowStyle Hidden -Wait -PassThru
            if ($check.ExitCode -ne 0) {
                throw 'Launcher check failed. Verify GameFolder and GameExe in Americas Launcher.'
            }
            $stagedLink = Join-Path $desktop "Vice Visor-$id.lnk"
            $playArguments = if ($DirectPlay) { '' } else { '--home' }
            New-ViceVisorDesktopLink $stagedLink $exePath $release $iconPath 'Launch Vice Visor for offline story mode' $playArguments
            Assert-ViceVisorDesktopLink $link @($exePath, (Join-Path $destination 'ViceVisor.exe'))
        }
        Assert-ViceVisorDesktopLink $modsLink @($modsExePath)
    }
    Publish-ViceVisorFile $stagedModsExe $modsExePath
    if (-not $ModsOnly) {
        Publish-ViceVisorFile $stagedExe $exePath
        Publish-ViceVisorFile $stagedIcon $iconPath
    }
    if ($BuildOnly) {
        Write-Output "Built $modsExePath"
        if (-not $ModsOnly) { Write-Output "Built $exePath and $iconPath" }
    } else {
        Publish-ViceVisorFile $stagedModsLink $modsLink
        Write-Output "Installed $modsLink"
        if (-not $ModsOnly) {
            Publish-ViceVisorFile $stagedLink $link
            Write-Output "Installed $link"
        }
        if ([IO.Directory]::Exists($backup)) { Write-Output "Backed up previous files in $backup" }
    }
} finally {
    foreach ($temporary in @($stagedLink, $stagedExe, $stagedIcon, $stagedModsLink, $stagedModsExe)) {
        if ($temporary -and [IO.File]::Exists($temporary)) { [IO.File]::Delete($temporary) }
    }
    [IO.Directory]::Delete($stage)
}
