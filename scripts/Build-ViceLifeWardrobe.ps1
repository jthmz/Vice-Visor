#requires -Version 5.1
# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
Build the optional Vice Life wardrobe changes for Modmee Character Editor 0.31.21.
.DESCRIPTION
Offline build from two pinned GitHub source archives. See docs/vice-life-wardrobe.md.
Always uses a fresh output directory. No installation or game access.
.EXAMPLE
.\scripts\Build-ViceLifeWardrobe.ps1 -ArchiveDirectory C:\src -OutputDirectory C:\build\fit
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$ArchiveDirectory,
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$OutputDirectory,
    [switch]$PrepareOnly
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archives = (Get-Item -LiteralPath $ArchiveDirectory).FullName
$out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
if (Test-Path -LiteralPath $out) { throw 'Choose a new output directory. Existing builds are never overwritten.' }
$source = Join-Path $out 'source'
$src = Join-Path $source 'modmee\source\src'

function Get-WardrobeArchive([string]$Name, [string]$Digest) {
    $path = Join-Path $archives "$Name.zip"
    if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $Digest) {
        throw "Unexpected source for $Name. Check the official tagged archive in docs/vice-life-wardrobe.md."
    }
    return $path
}

# Modmee/modmee-character-editor v0.31.21, 5e26cc043afcd8c012a77709fd7e0427e0df55c1
$editor = Get-WardrobeArchive 'modmee-character-editor-0.31.21' '1700C910CB19C6F076F32283830B90705D2B1F9FE7E51FC4A6F56DCE41B9616F'
# letilav0/VISE v0.5.2, f817cae2ab812838534d7d5a4d6b139b20a5b031
$vise = Get-WardrobeArchive 'VISE-0.5.2' '72AF6B04A36FC05FD92B66BB22B8AB12BF376349EF63D0901D0A2D84E87724D5'

function Expand-WardrobeSource([string]$Archive, [string]$Folder, [string]$Allowed) {
    $prefix = [IO.Path]::GetFileNameWithoutExtension($Archive) + '/'
    $zip = [IO.Compression.ZipFile]::OpenRead($Archive)
    try {
        foreach ($entry in $zip.Entries) {
            if (!$entry.FullName.StartsWith($prefix, [StringComparison]::Ordinal)) { continue }
            $name = $entry.FullName.Substring($prefix.Length)
            if ($name -cnotmatch $Allowed) { continue }
            $path = Join-Path (Join-Path $source $Folder) $name
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($path))
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $path, $false)
        }
    } finally { $zip.Dispose() }
}

[void](New-Item -ItemType Directory -Path $out)
Expand-WardrobeSource $editor 'modmee' '^(LICENSE|NOTICE[-a-zA-Z]*\.md|README\.md|source/(CMakeLists\.txt|src/[A-Za-z0-9_]+\.(cpp|h|hpp|inc)))$'
Expand-WardrobeSource $vise 'VISE' '^(LICENSE|sdk/include/[A-Za-z0-9_]+\.(h|hpp))$'
$creator = Join-Path $src 'creator.inc'
$plugin = Join-Path $src 'plugin.cpp'
$wear = Join-Path $src 'wear_ui.inc'
if ((Get-FileHash -LiteralPath $wear).Hash -ne 'B020DD063F355114F1E0637F67BC637D3275606471562A6BF1CC49C8230178B0') {
    throw 'Unexpected wardrobe writer source. Refusing to modify the staged copy.'
}
if ((Get-FileHash -LiteralPath $plugin).Hash -ne '0F710C34F91B926F71655213568502AC8B435DFB8D1F69D4A7D024100D58882B') {
    throw 'Unexpected look writer source. Refusing to modify the staged copy.'
}
if ((Get-FileHash -LiteralPath $creator).Hash -ne '1CEA13AA765DF828D1D737B5A6088D440F31E743341A3C6487B9CC336AB57A89') {
    throw 'Unexpected editor source. Refusing to modify the staged copy.'
}
$tools = Join-Path $source 'scripts\wardrobe'
[void][IO.Directory]::CreateDirectory($tools)
Copy-Item -LiteralPath $PSCommandPath -Destination (Join-Path $source 'scripts')
foreach ($name in @('vice_life_wardrobe.inc', 'wardrobe_test.cpp', 'editor_load_test.cpp',
        'vice_life_random_outfit.inc', 'random_outfit_test.cpp',
        'vice_life_fitting.inc', 'fitting_test.cpp',
        'vice_life_arrival.inc', 'arrival_test.cpp', 'Set-ViceLifeArrival.ps1',
        'vice_life_load_card.inc', 'vice_life_clothes.inc', 'Set-ViceLifeEditorFlow.ps1', 'Set-ViceLifeEditorStyle.ps1',
        'Set-ViceLifeThumbnails.ps1')) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "wardrobe\$name") -Destination $tools
    if ($name.EndsWith('.inc')) {
        Copy-Item -LiteralPath (Join-Path $tools $name) -Destination $src
    }
}

# Only the complete Surprise routine gets additional time to settle. Keep
# the original interruption, owner, validity, preview and undo checks.
$code = [IO.File]::ReadAllText($creator)
function Update-WardrobeAnchor([string]$Old, [string]$New) {
    # The ZIP uses LF and a Windows checkout of these scripts may use CRLF.
    $Old = $Old.Replace("`r`n", "`n")
    $New = $New.Replace("`r`n", "`n")
    if (!$script:code.Contains($Old) -or $script:code.IndexOf($Old) -ne $script:code.LastIndexOf($Old)) {
        throw "Expected one upstream anchor for $Old."
    }
    $script:code = $script:code.Replace($Old, $New)
}
Update-WardrobeAnchor 'void su_surprise_compose()' @'
// Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
// Preflight the random set, then inspect the settled editor copy once.
#include "vice_life_wardrobe.inc"
void su_surprise_compose()
'@
Update-WardrobeAnchor '    su_surprise_clothes();' '    vv_wardrobe::compose();'
Update-WardrobeAnchor '    logf("creator: surprise me - the whole character:' @'
    vv_wardrobe::track_note();
    logf("creator: surprise me - the whole character:
'@
Update-WardrobeAnchor '        if (g_now - s.ready < 0.5)' @'
        // The model can arrive before its pending outfit. Give the look
        // writer a bounded head start before submitting random clothes.
        if (g_now - s.ready < 0.5 || (vv_wardrobe::dressing() && g_now - s.ready < 2.25))
'@
Update-WardrobeAnchor '    if (!(calm && g_now - s.calm_at >= 0.3) && t <= 6.0 && g_cc.open)' @'
    // The original 6/6.5 s limits can interrupt a late retry. Only our
    // unchanged copy can wait longer, within the shared fitting deadline.
    const bool fitting_copy = copy && t >= 6.0 && vv_wardrobe::fitting();
    if (!(calm && g_now - s.calm_at >= 0.3) && (t <= 6.0 || fitting_copy) && g_cc.open)
'@
Update-WardrobeAnchor '    } else if (copy && g_cc.open && t <= 6.5)' '    } else if (copy && g_cc.open && (t <= 6.5 || fitting_copy))'
Update-WardrobeAnchor ' (not calm: let go after 6 s)' ' (not calm: fitting timed out)'
Update-WardrobeAnchor '    if (copy && in_owner_script(d.owner) && exists(d.h)) {' @'
    // During the half-second settle interval do not capture the copy every frame.
    const bool check_fit = calm && (t <= 6.0 ? vv_wardrobe::fit_remaining() > 0 : fitting_copy);
    if (copy && check_fit && vv_wardrobe::dressing()) {
        vv_wardrobe::roll.recheck = 0;
        return;
    }
    if (copy && check_fit && g_now < vv_wardrobe::roll.recheck && vv_wardrobe::same_preview())
        return;
    if (copy && in_owner_script(d.owner) && exists(d.h)) {
'@
Update-WardrobeAnchor '        for (const auto& kv : wd_cur().kinds)' @'
        if (check_fit && vv_wardrobe::settling(cur, g_now))
            return;
        if (check_fit && vv_wardrobe::repair_window() && vv_wardrobe::retry(cur)) {
            s.calm_at = g_now + 0.3;
            return;
        }
        for (const auto& kv : wd_cur().kinds)
'@
Update-WardrobeAnchor '                if (contains(cur, i.h))' '                if (vv_wardrobe::equipped(cur, i.h))'
Update-WardrobeAnchor '    logf("creator: surprise done -' @'
    vv_wardrobe::report_unresolved(picked - shown, calm, t, g_now - s.at);
    vv_wardrobe::finish_note(shown, picked, left, calm);
    logf("creator: surprise done -
'@
[IO.File]::WriteAllText($creator, $code, [Text.UTF8Encoding]::new($false))
$code = [IO.File]::ReadAllText($plugin)
Update-WardrobeAnchor '    if (g_now < g_next && !coll_valid(g_pending))' @'
    // Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
    // Frame, shape and camera updates above stay live during a fitting.
    if (!coll_valid(g_pending) && (g_now < g_next || vv_wardrobe::fitting()))
'@
Update-WardrobeAnchor '    const auto want = exact ? g_wd_exact.items : want_from(now);' @'
    // A fresh look, a real game outfit or any change to the copy releases it.
    const bool fitted = !exact && vv_wardrobe::preserve(now) &&
        !full_reselect(who) && !game_layers(who) && story_ok(who, now);
    const auto want = exact ? g_wd_exact.items : fitted ? now : want_from(now);
'@
[IO.File]::WriteAllText($plugin, $code, [Text.UTF8Encoding]::new($false))
$code = [IO.File]::ReadAllText($wear)
Update-WardrobeAnchor '    if (g_wd_copy.ask(want, &why)) {' @'
    // Modified 2026-12-14 by Vice Visor contributors (GPL-3.0-or-later).
    if (changed && !restoring && !removing && !returning && !rec && !pending &&
        !undoing_cap && !returning_cover && !retry_wrist)
        vv_wardrobe::order_retry(want, cur);
    if (g_wd_copy.ask(want, &why)) {
'@
$code = "namespace vv_wardrobe { void order_retry(std::vector<Item>&, const std::vector<Item>&); }`n" + $code
[IO.File]::WriteAllText($wear, $code, [Text.UTF8Encoding]::new($false))
. (Join-Path $tools 'Set-ViceLifeEditorStyle.ps1')
Set-ViceLifeEditorStyle -SourceRoot $src
. (Join-Path $tools 'Set-ViceLifeEditorFlow.ps1')
. (Join-Path $tools 'Set-ViceLifeArrival.ps1')
. (Join-Path $tools 'Set-ViceLifeThumbnails.ps1')
Set-ViceLifeThumbnails -SourceDirectory $src
Write-Host "Prepared Modmee 0.31.21, VISE 0.5.2 headers, original notices and tests in $source"
if ($PrepareOnly) { return }

function Find-WardrobeTools {
    $locations = @()
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $vswhere -PathType Leaf) {
        $locations += @(& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)
    }
    foreach ($base in @($env:ProgramFiles, ${env:ProgramFiles(x86)})) {
        foreach ($year in @('18', '2022', '2019')) {
            foreach ($edition in @('BuildTools', 'Community', 'Professional', 'Enterprise')) {
                $locations += Join-Path $base "Microsoft Visual Studio\$year\$edition"
            }
        }
    }
    foreach ($location in $locations) {
        $file = Join-Path $location 'VC\Auxiliary\Build\vcvars64.bat'
        if (Test-Path -LiteralPath $file -PathType Leaf) { return $file }
    }
    throw 'Install Visual Studio x64 C++ Build Tools and a Windows SDK.'
}
function Assert-WardrobeIdle {
    if (Get-Process -Name vodka -ErrorAction SilentlyContinue) {
        throw 'Close VODKA before compiling. Use -PrepareOnly to inspect the staged source without compiling.'
    }
}
Assert-WardrobeIdle
$setup = Find-WardrobeTools
$build = Join-Path $out 'build'
[void][IO.Directory]::CreateDirectory($build)
function Invoke-WardrobeCompiler([string]$Command) {
    $info = New-Object Diagnostics.ProcessStartInfo
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.FileName = Join-Path $env:SystemRoot 'System32\cmd.exe'
    $info.WorkingDirectory = $build
    $info.EnvironmentVariables['VV_SETUP'] = $setup
    $info.Arguments = '/d /v:off /c call "%VV_SETUP%" >nul && ' + $Command
    $p = [Diagnostics.Process]::Start($info)
    try {
        $stdout = $p.StandardOutput.ReadToEndAsync()
        $stderr = $p.StandardError.ReadToEndAsync()
        $p.WaitForExit()
        if ($stdout.Result) { Write-Host $stdout.Result.TrimEnd() }
        if ($stderr.Result) { Write-Host $stderr.Result.TrimEnd() }
        if ($p.ExitCode -ne 0) { throw "Wardrobe test or compile failed ($($p.ExitCode))." }
    } finally { $p.Dispose() }
}
$cl = 'cl.exe /nologo /std:c++20 /utf-8 /W3 /MT /I..\source\modmee\source\src'
Invoke-WardrobeCompiler "$cl /EHsc ..\source\scripts\wardrobe\wardrobe_test.cpp /Fe:wardrobe_test.exe && .\wardrobe_test.exe"
Assert-WardrobeIdle
Invoke-WardrobeCompiler "$cl /EHsc ..\source\scripts\wardrobe\editor_load_test.cpp /Fe:editor_load_test.exe && .\editor_load_test.exe"
Assert-WardrobeIdle
Invoke-WardrobeCompiler "$cl /EHsc ..\source\scripts\wardrobe\random_outfit_test.cpp /Fe:random_outfit_test.exe && .\random_outfit_test.exe"
Assert-WardrobeIdle
Invoke-WardrobeCompiler "$cl /EHsc ..\source\scripts\wardrobe\fitting_test.cpp /Fe:fitting_test.exe && .\fitting_test.exe"
Assert-WardrobeIdle
Invoke-WardrobeCompiler "$cl /EHsc ..\source\scripts\wardrobe\arrival_test.cpp /Fe:arrival_test.exe && .\arrival_test.exe"
Assert-WardrobeIdle
# Same sources, defines, exception model and runtime as Modmee's CMake core target.
Invoke-WardrobeCompiler "$cl /O2 /EHa /bigobj /DNDEBUG /DLOOK_ONLY /D_CRT_SECURE_NO_WARNINGS /I..\source\VISE\sdk\include /LD ..\source\modmee\source\src\plugin.cpp ..\source\modmee\source\src\thumbcap.cpp /Fe:modmee_core.dll /link /MACHINE:X64"
$binary = Join-Path $out 'modmee_core.dll'
Copy-Item -LiteralPath (Join-Path $build 'modmee_core.dll') -Destination $binary
Get-FileHash -Algorithm SHA256 -LiteralPath $binary
