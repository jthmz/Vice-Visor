#requires -Version 5.1
<#
.SYNOPSIS
Build the setup helper and test first installation in a disposable offline fixture.
.PARAMETER PreviewDirectory
Write dashboard previews using sample settings to this directory.
#>
[CmdletBinding()]
param([string]$PreviewDirectory)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$files = @((Join-Path $root 'launcher\desktop\Updates.cs'), (Join-Path $root 'installer\Setup.cs'),
           (Join-Path $root 'installer\DesktopShortcut.cs'))
$tests = Join-Path $root 'installer\InstallTests.cs'
$errors = $null
$script = Join-Path $PSScriptRoot 'Install-ViceVisor.ps1'
[void][Management.Automation.Language.Parser]::ParseFile($script, [ref]$null, [ref]$errors)
if ($errors.Count) { throw $errors[0].Message }

$temp = (Resolve-Path -LiteralPath ([IO.Path]::GetTempPath())).ProviderPath
$name = 'ViceVisor-SetupTests-' + [guid]::NewGuid().ToString('N')
$target = [IO.Path]::GetFullPath((Join-Path $temp $name))
$dir = (New-Item -ItemType Directory -Path $target).FullName
try {
    $test = Join-Path $dir 'InstallTests.exe'
    $options = @('/nologo', '/langversion:5', '/target:exe', '/platform:x64',
                 '/optimize+', '/r:System.Web.Extensions.dll', '/r:System.Net.Http.dll', '/r:Microsoft.CSharp.dll')
    # Compile the setup entry point without running it. The setup tests use
    # an ephemeral key and stubbed downloads.
    & (Join-Path $root 'Install Vice Visor.cmd') --build-check
    if ($LASTEXITCODE) { throw 'Setup compilation failed.' }
    $modsOnly = Join-Path $dir 'manager only'
    & (Join-Path $PSScriptRoot 'Install-ViceVisorShortcut.ps1') -BuildOnly -ModsOnly -OutputDirectory $modsOnly
    if (-not [IO.File]::Exists((Join-Path $modsOnly 'ViceVisor-Mods.exe')) -or
        @(Get-ChildItem -LiteralPath $modsOnly -Force).Count -ne 1) {
        throw 'Expected only the manager in the -ModsOnly build.'
    }
    & (Join-Path $PSScriptRoot 'Install-ViceVisorShortcut.ps1') -BuildOnly -OutputDirectory $dir
    # Exercise CLI validation and the dashboard without loading user
    # preferences, contacting the updater or accessing a game session.
    $app = Join-Path $dir 'ViceVisor-Launch.exe'
    $badArgs = Start-Process -FilePath $app -ArgumentList '--home','--check' -WindowStyle Hidden -Wait -PassThru
    if ($badArgs.ExitCode -ne 2) { throw 'Launcher accepted an invalid combination of switches.' }
    $desktop = Join-Path $root 'launcher\desktop'
    $dashboard = @('Home.cs','Updates.cs','Cover.cs','RuntimePanel.cs','LarpCity.cs','RuntimeFiles.cs','SourceBuild.cs','mods\MandyPlay.cs','mods\SwapSettings.cs','mods\Artwork.cs','mods\Arcade.cs','mods\Coast.cs','mods\Mascot.cs','mods\Opening.cs','mods\Tile.cs','tests\HomeTests.cs') |
        ForEach-Object { Join-Path $desktop $_ }
    $homeTest = Join-Path $dir 'HomeTests.exe'
    $homeFlags = @('/nologo','/langversion:5','/target:exe','/codepage:65001','/warnaserror',
                   '/r:System.Drawing.dll','/r:System.Windows.Forms.dll', '/r:System.Web.Extensions.dll', '/r:System.Net.Http.dll', '/r:System.IO.Compression.dll',
                   "/win32icon:$desktop\ViceVisor-Sunset.ico",
                   "/resource:$root\crates\larp-gpu\src\overlay\visor\mascot.rgba,mascot.rgba")
    & $csc @homeFlags "/out:$homeTest" @dashboard
    if ($LASTEXITCODE) { throw 'Dashboard test compilation failed.' }
    $previewArgs = @()
    if ($PreviewDirectory) {
        $folder = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($PreviewDirectory)
        [void][IO.Directory]::CreateDirectory($folder)
        $previewArgs += $folder
    }
    & $homeTest @previewArgs
    if ($LASTEXITCODE) { throw 'Dashboard tests failed.' }
    $runtimeTest = Join-Path $dir 'RuntimeTests.exe'
    & $csc /nologo /langversion:5 /codepage:65001 /warnaserror /target:exe /r:System.IO.Compression.dll `
        /main:ViceVisorMods.RuntimeFilesTests "/out:$runtimeTest" "$desktop\RuntimeFiles.cs" "$desktop\tests\RuntimeFilesTests.cs"
    if ($LASTEXITCODE) { throw 'Runtime test compilation failed.' }
    & $runtimeTest
    if ($LASTEXITCODE) { throw 'Runtime checks failed.' }
    # A vendor update must change the command-line and desktop pins together.
    $pattern = '\b[0-9A-Fa-f]{64}\b'
    $scriptPins = [regex]::Matches((Get-Content (Join-Path $root 'scripts\get-runtimes.ps1') -Raw), $pattern).Value | Sort-Object
    $desktopPins = [regex]::Matches((Get-Content (Join-Path $desktop 'RuntimeFiles.cs') -Raw), $pattern).Value | Sort-Object
    if (-not $scriptPins -or -not $desktopPins -or (Compare-Object $scriptPins $desktopPins)) {
        throw 'The desktop runtime SHA-256 pins differ from scripts/get-runtimes.ps1.'
    }
    Write-Output "Desktop and command-line runtime manifests agree on $($desktopPins.Count) SHA-256 pins."
    $sourceTest = Join-Path $dir 'SourceBuildTests.exe'
    & $csc /nologo /langversion:5 /codepage:65001 /warnaserror /target:exe "/out:$sourceTest" `
        /r:System.Web.Extensions.dll /r:System.Net.Http.dll /r:System.IO.Compression.dll "$desktop\SourceBuild.cs" "$desktop\tests\SourceBuildTests.cs"
    if ($LASTEXITCODE) { throw 'Preview build test compilation failed.' }
    & $sourceTest $root
    if ($LASTEXITCODE) { throw 'Preview build checks failed.' }
    $options += @("/resource:$dir\ViceVisor-Launch.exe,ViceVisor-Launch.exe",
                  "/resource:$dir\ViceVisor-Mods.exe,ViceVisor-Mods.exe",
                  "/resource:$dir\ViceVisor-Sunset.ico,ViceVisor-Sunset.ico")
    & $csc @options "/out:$test" /main:InstallTests @files $tests
    if ($LASTEXITCODE) { throw 'Setup test compilation failed.' }
    & $test
    if ($LASTEXITCODE) { throw 'Setup tests failed.' }
    $dualTest = Join-Path $dir 'DualGpuTests.exe'
    & $csc @homeFlags "/out:$dualTest" /main:DualGpuTests @dashboard "$desktop\tests\DualGpuTests.cs"
    if ($LASTEXITCODE) { throw 'Dual GPU test compilation failed.' }
    & $dualTest @previewArgs
    if ($LASTEXITCODE) { throw 'Dual GPU profile tests failed.' }
} finally {
    $actual = Get-Item -LiteralPath $dir
    if ($actual.FullName -ne $target -or $actual.Name -ne $name -or
        ($actual.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Unexpected fixture directory. Cleanup skipped.'
    }
    Remove-Item -LiteralPath $actual.FullName -Recurse -Force
}
