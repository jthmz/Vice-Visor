#requires -Version 5.1
<#
.SYNOPSIS
Build the optional Vice Visor plugin for Windows x64 using MSVC.
.DESCRIPTION
Requires Visual Studio C++ tools and a Windows SDK. Caches only the four
ViceHook v0.9.0 headers and import library, all SHA-256 checked. This script
does not install a runtime or copy anything into the game or mods folder.
.PARAMETER SdkDir
Build offline. Supply a local directory containing main.h, types.h,
nativecaller.h, natives.h and ViceHook.lib. The SDK's inc/lib layout also works.
.PARAMETER OutputDir
Absolute directory for ViceVisor.asi. Defaults to target\vice-visor.
.PARAMETER BuildId
For a release, pass the same <commit12>-<yyyyMMddHHmmss> used as
VODKA_BUILD_ID when building the runner.
.EXAMPLE
.\scripts\build-vice-visor-plugin.ps1
.EXAMPLE
.\scripts\build-vice-visor-plugin.ps1 -SdkDir C:\Dev\ViceHook\template\SDK -OutputDir C:\Dev\Builds
#>
[CmdletBinding()]
param(
    [ValidateNotNullOrEmpty()][string]$SdkDir,
    [ValidateNotNullOrEmpty()][string]$OutputDir,
    [ValidateScript({ $_ -cmatch '\A[0-9a-f]{12}-[0-9]{14}\z' })][string]$BuildId
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$source = Join-Path $root 'plugins\vice-visor\plugin.cpp'
$target = Join-Path $root 'target\vice-visor'
if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
    throw "Cannot find the plugin source at $source"
}
if (-not $OutputDir) {
    $OutputDir = $target
} elseif ($OutputDir -notmatch '^(?:[A-Za-z]:[\\/]|\\\\[^\\]+\\[^\\]+)') {
    throw 'Use an absolute Windows path for -OutputDir.'
}
$OutputDir = [IO.Path]::GetFullPath($OutputDir)

function Find-ViceVisorCompilerSetup {
    $locations = @()
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $vswhere -PathType Leaf) {
        $locations += @(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)
    }
    if ($env:VSINSTALLDIR) { $locations += $env:VSINSTALLDIR }
    # Some standalone Build Tools installs have no complete vswhere registration.
    foreach ($base in @($env:ProgramFiles, ${env:ProgramFiles(x86)})) {
        foreach ($year in @('18', '2022', '2019')) {
            foreach ($edition in @('BuildTools', 'Community', 'Professional', 'Enterprise')) {
                $locations += Join-Path $base "Microsoft Visual Studio\$year\$edition"
            }
        }
    }
    foreach ($location in $locations) {
        $setup = Join-Path $location 'VC\Auxiliary\Build\vcvars64.bat'
        if (Test-Path -LiteralPath $setup -PathType Leaf) { return $setup }
    }
    throw 'Install Visual Studio C++ x64 Build Tools with a Windows SDK, then retry.'
}

$setup = Find-ViceVisorCompilerSetup
Write-Host "MSVC x64 setup: $setup"
$release = 'https://raw.githubusercontent.com/0x000NULL/vicehook/v0.9.0'
$hashes = [ordered]@{
    'main.h'         = '2608439F0982C9BE5C41176694B4FF0BC8075641519E285EA497453CA77FBCF1'
    'types.h'        = '14E437491598F71CF956CBC17276FF65C70FB1C41847FB15FCF477770FE1D359'
    'nativecaller.h' = 'E58040F98946D93A1909EF73E5805B2B33178F2A2E721E7B3B38E311A0C7BFB0'
    'natives.h'      = '75647BA7E6633C78C773DD7E614BDC5A8BD4E5903A8F1BC55CDE946D156CC1D0'
    'ViceHook.lib'   = '29B5193D87325AAF896B132B7D787569DE73353D966282AF5D6BAF97AD89225E'
}
$offline = $PSBoundParameters.ContainsKey('SdkDir')
if ($offline) {
    $SdkDir = (Get-Item -LiteralPath $SdkDir).FullName
} else {
    $SdkDir = Join-Path $target 'sdk-v0.9.0'
    [void][IO.Directory]::CreateDirectory($SdkDir)
}
$build = Join-Path $target 'msvc'
[void][IO.Directory]::CreateDirectory($build)
foreach ($name in $hashes.Keys) {
    $file = Join-Path $SdkDir $name
    $isLibrary = $name -eq 'ViceHook.lib'
    if ($offline -and -not (Test-Path -LiteralPath $file -PathType Leaf)) {
        $subdir = if ($isLibrary) { 'lib' } else { 'inc' }
        $file = Join-Path $SdkDir "$subdir\$name"
    }
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
        if ($offline) { throw "Missing $name under $SdkDir. No files were downloaded." }
        $relative = if ($isLibrary) { 'template/SDK/lib/ViceHook.lib' } else { "sdk/inc/$name" }
        $part = "$file.$([guid]::NewGuid().ToString('N')).part"
        try {
            Invoke-WebRequest -Uri "$release/$relative" -UseBasicParsing -OutFile $part -TimeoutSec 90
            if ((Get-FileHash -LiteralPath $part -Algorithm SHA256).Hash -ne $hashes[$name]) {
                throw "SHA-256 mismatch for downloaded $name. Stopping the build."
            }
            [IO.File]::Move($part, $file)
        } finally {
            if ([IO.File]::Exists($part)) { [IO.File]::Delete($part) }
        }
    }
    $actual = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
    # GitHub's release ZIP uses CRLF in main.h. The raw header uses LF.
    $zipHeader = $name -eq 'main.h' -and $actual -eq 'AC8DA75809148980CCE2FF6E16AA835B89FDC32B634B9FA6A5B251832C63DF3D'
    if ($actual -ne $hashes[$name] -and -not $zipHeader) {
        throw "SHA-256 mismatch for $file. Supply a clean ViceHook v0.9.0 SDK."
    }
    if ($isLibrary) {
        $library = $file
    } elseif ($name -eq 'main.h') {
        $include = Split-Path -Parent $file
    } elseif ((Split-Path -Parent $file) -ne $include) {
        throw 'Put all four SDK headers in the same folder.'
    }
}

# Run the compiler in a disposable environment. Paths are passed as quoted
# environment variables, leaving the caller's PATH, INCLUDE and LIB untouched.
$compiler = New-Object System.Diagnostics.ProcessStartInfo
$compiler.FileName = Join-Path $env:SystemRoot 'System32\cmd.exe'
$compiler.WorkingDirectory = $build
$compiler.UseShellExecute = $false
$compiler.EnvironmentVariables['VV_SETUP'] = $setup
$compiler.EnvironmentVariables['VV_INCLUDE'] = $include
$compiler.EnvironmentVariables['VV_SOURCE'] = $source
$compiler.EnvironmentVariables['VV_LIBRARY'] = $library
$define = if ($BuildId) { "/DVV_BUILD_ID=$BuildId" } else { '' }
$compiler.Arguments = '/d /v:off /c call "%VV_SETUP%" >nul && cl.exe /nologo /O2 /MT /EHsc /std:c++17 /LD /utf-8 {0} /I"%VV_INCLUDE%" "%VV_SOURCE%" "%VV_LIBRARY%" /Fe:ViceVisor.asi /link /MACHINE:X64' -f $define
$process = [Diagnostics.Process]::Start($compiler)
try {
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) { throw "MSVC failed with exit code $($process.ExitCode)." }
} finally {
    $process.Dispose()
}
[void][IO.Directory]::CreateDirectory($OutputDir)
$built = Join-Path $build 'ViceVisor.asi'
$result = Join-Path $OutputDir 'ViceVisor.asi'
if ($built -ne $result) { Copy-Item -LiteralPath $built -Destination $result }
Get-FileHash -LiteralPath $result -Algorithm SHA256
