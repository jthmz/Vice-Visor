#requires -Version 5.1
# Offline. Compile with the Windows framework compiler used by both installers.
[CmdletBinding()]
param([string]$PreviewDirectory)
$ErrorActionPreference = 'Stop'
$desktop = Join-Path (Split-Path -Parent $PSScriptRoot) 'launcher\desktop'
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$testDir = Join-Path ([IO.Path]::GetTempPath()) ('vv-mod-tests-' + [guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($testDir)
$oldOutput = $env:VV_MODS_PREVIEWS
try {
    $env:VV_MODS_PREVIEWS = $null
    if ($PreviewDirectory) {
        $env:VV_MODS_PREVIEWS = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($PreviewDirectory)
    }
    $opts = @('/nologo','/langversion:5','/codepage:65001','/warnaserror','/target:exe')
    $settings = Join-Path $testDir 'SwapSettingsTests.exe'
    & $csc @opts "/out:$settings" "$desktop\mods\SwapSettings.cs" "$desktop\tests\SwapSettingsTests.cs"
    if ($LASTEXITCODE) { throw 'Could not compile the settings tests.' }
    & $settings
    if ($LASTEXITCODE) { throw 'Settings tests failed.' }
    $mods = Join-Path $testDir 'ModsTests.exe'
    $opts += @('/r:System.Drawing.dll','/r:System.Web.Extensions.dll','/r:System.Windows.Forms.dll',
        '/main:ViceVisorMods.ModsUiTests',"/win32icon:$desktop\ViceVisor-Mods.ico",
        "/resource:$desktop\..\..\crates\larp-gpu\src\overlay\visor\mascot.rgba,mascot.rgba")
    foreach ($slot in 1..9) {
        $opts += "/resource:$desktop\mods\gallery\mandy-0$slot.jpg,mandy-0$slot.jpg"
    }
    & $csc @opts "/out:$mods" /r:System.IO.Compression.dll "$desktop\RuntimeFiles.cs" "$desktop\mods\*.cs" "$desktop\tests\ModStoreTests.cs" "$desktop\tests\ModsUiTests.cs"
    if ($LASTEXITCODE) { throw 'Could not compile the Mods Manager tests.' }
    & $mods
    if ($LASTEXITCODE) { throw 'Mods Manager tests failed.' }
} finally {
    $env:VV_MODS_PREVIEWS = $oldOutput
    foreach ($file in 'SwapSettingsTests.exe','ModsTests.exe') { [IO.File]::Delete((Join-Path $testDir $file)) }
    [IO.Directory]::Delete($testDir)
}
