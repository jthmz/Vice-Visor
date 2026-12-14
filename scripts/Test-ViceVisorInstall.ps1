#requires -Version 5.1
<#
.SYNOPSIS
Build the setup helper and test first installation in a disposable offline fixture.
#>
[CmdletBinding()]
param()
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
    # Compile the production entry point without running it. Only the test
    # executable is launched, with an ephemeral key and stubbed downloads.
    & (Join-Path $root 'Install Vice Visor.cmd') --build-check
    if ($LASTEXITCODE) { throw 'Setup compilation failed.' }
    $modsOnly = Join-Path $dir 'manager only'
    & (Join-Path $PSScriptRoot 'Install-ViceVisorShortcut.ps1') -BuildOnly -ModsOnly -OutputDirectory $modsOnly
    if (-not [IO.File]::Exists((Join-Path $modsOnly 'ViceVisor-Mods.exe')) -or
        @(Get-ChildItem -LiteralPath $modsOnly -Force).Count -ne 1) {
        throw 'Expected only the manager in the -ModsOnly build.'
    }
    & (Join-Path $PSScriptRoot 'Install-ViceVisorShortcut.ps1') -BuildOnly -OutputDirectory $dir
    $options += @("/resource:$dir\ViceVisor-Launch.exe,ViceVisor-Launch.exe",
                  "/resource:$dir\ViceVisor-Mods.exe,ViceVisor-Mods.exe",
                  "/resource:$dir\ViceVisor-Sunset.ico,ViceVisor-Sunset.ico")
    & $csc @options "/out:$test" /main:InstallTests @files $tests
    if ($LASTEXITCODE) { throw 'Setup test compilation failed.' }
    & $test
    if ($LASTEXITCODE) { throw 'Setup tests failed.' }
} finally {
    $actual = Get-Item -LiteralPath $dir
    if ($actual.FullName -ne $target -or $actual.Name -ne $name -or
        ($actual.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Unexpected fixture directory. Cleanup skipped.'
    }
    Remove-Item -LiteralPath $actual.FullName -Recurse -Force
}
