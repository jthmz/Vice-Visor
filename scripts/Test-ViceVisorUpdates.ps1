#requires -Version 5.1
<#
.SYNOPSIS
Run the Windows updater tests offline using only temporary files and a new test key.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
& "$PSScriptRoot\tests\vice-visor-engine.ps1"
$root = Split-Path -Parent $PSScriptRoot
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$sources = @(
    (Join-Path $root 'launcher\desktop\Updates.cs')
    (Join-Path $root 'launcher\desktop\tests\UpdateTests.cs')
)
foreach ($file in @($csc) + $sources) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing $file" }
}

$temp = (Resolve-Path -LiteralPath ([IO.Path]::GetTempPath())).ProviderPath
$name = 'ViceVisor-UpdateTests-' + [Guid]::NewGuid().ToString('N')
$expected = [IO.Path]::GetFullPath((Join-Path $temp $name))
$dir = (New-Item -ItemType Directory -Path $expected).FullName
try {
    $exe = Join-Path $dir 'UpdateTests.exe'
    & $csc /nologo /langversion:5 /platform:x64 /target:exe /optimize+ /out:$exe `
        /reference:System.Web.Extensions.dll /reference:System.Net.Http.dll @sources
    if ($LASTEXITCODE -ne 0) { throw 'Updater test compilation failed.' }
    & $exe
    if ($LASTEXITCODE -ne 0) { throw 'Updater tests failed.' }

    # Exercise the real --home -> copied helper -> --home path on disk.
    # In these throwaway builds the LocalAppData root, mutex names, network
    # transport, game detection, UI and public pin are all test fixtures.
    $desktop = Join-Path $root 'launcher\desktop'
    $entry = [IO.File]::ReadAllText((Join-Path $desktop 'ViceVisor.cs'))
    $core = [IO.File]::ReadAllText((Join-Path $desktop 'Updates.cs'))
    function Set-TestSource([string]$Text,[string]$Needle,[string]$Replacement) {
        if (!$Text.Contains($Needle)) { throw "Test fixture source mismatch at $Needle" }
        return $Text.Replace($Needle,$Replacement)
    }
    $entry = Set-TestSource $entry 'Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData)' 'SwapFixture.Root'
    $entry = Set-TestSource $entry 'ViceVisorMods.Home.Status.Running()' 'ViceVisorMods.Home.GameRunning()'
    $entry = Set-TestSource $entry 'Local\ViceVisor.' "Local\$name."
    # No real runner or settings. Both forms of Play must still reach the
    # normal game updater and consume any dashboard marker before starting.
    $entry = Set-TestSource $entry 'var plan=Plan();' 'var plan=new ProcessStartInfo();'
    $entry = Set-TestSource $entry 'return Play(plan);' 'return Play(SwapFixture.Game(plan,GameLock));'
    $entry = Set-TestSource $entry 'MessageBox.Show(' 'SwapFixture.Notice(GameLock,'
    $core = Set-TestSource $core 'new Updates(dir, home, Fetch, running,' 'new Updates(dir, home, SwapFixture.Fetch, running,'
    $version = [regex]::Match($entry,'AssemblyVersion\("([0-9.]+)"\)').Groups[1].Value
    if (!$version) { throw 'Missing AssemblyVersion' }
    $desktopDir = [IO.Directory]::CreateDirectory((Join-Path $dir 'ViceVisor')).FullName
    $feed = [IO.Directory]::CreateDirectory((Join-Path $dir 'feed')).FullName
    $installed = Join-Path $desktopDir 'ViceVisor-Launch.exe'
    $candidate = Join-Path $feed 'ViceVisor-Launch.exe'
    $open = Join-Path $desktopDir 'opened.txt'
    $pin = Join-Path $dir 'test-key.xml'
    $atlas = Join-Path $root 'crates\larp-gpu\src\overlay\visor\mascot.rgba'
    $shortAtlas = Join-Path $dir 'short-mascot.rgba'
    [IO.File]::WriteAllBytes($shortAtlas,[byte[]]::new(16383))
    $wrapper = Join-Path $dir 'MockDesktop.cs'
    $app = Join-Path $dir 'Main.cs'
    $update = Join-Path $dir 'Updates.cs'
    [IO.File]::WriteAllText($update,$core)
    [IO.File]::WriteAllText($wrapper,@'
using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Threading;
using System.Windows.Forms;
internal static class SwapFixture
{
    internal static string Root {
        get { return Path.GetDirectoryName(Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location)); }
    }
    internal static ProcessStartInfo Game(ProcessStartInfo plan,string gameLock) {
        if (plan.EnvironmentVariables[Updates.LauncherResume]!=null) throw new Exception("Leaked marker");
        using (Mutex.OpenExisting(gameLock)) { }
        File.AppendAllText(Path.Combine(Root,"play.txt"),"P");
        bool fail=File.Exists(Path.Combine(Root,"fail-game"));
        return new ProcessStartInfo(Path.Combine(Environment.SystemDirectory,"cmd.exe"),
            fail ? "/d /c exit 23" : "/d /c exit 0") {
            UseShellExecute=false, CreateNoWindow=true, WorkingDirectory=Root,
            RedirectStandardOutput=true, RedirectStandardError=true
        };
    }
    internal static void Notice(string gameLock,string text,string title,MessageBoxButtons buttons,MessageBoxIcon icon) {
        Mutex open;
        bool held=Mutex.TryOpenExisting(gameLock,out open);
        if (held) open.Dispose();
        File.WriteAllText(Path.Combine(Root,"notice.txt"),(held ? "locked " : "free ")+text);
    }
    internal static byte[] Fetch(string uri,long cap) {
        const string prefix="https://github.com/jthmz/Vice-Visor/releases/";
        if (uri!=prefix+"latest/download/launcher.json" &&
            uri!=prefix+"download/vice-visor-v0.3.2/ViceVisor-Launch.exe")
            throw new IOException("Unexpected fixture URL");
        Thread.Sleep(300); // UI has already closed before the request completes.
        string path=Path.Combine(Root,"feed",Path.GetFileName(uri));
        if (uri==prefix+"latest/download/launcher.json" && !File.Exists(path)) {
            File.AppendAllText(Path.Combine(Root,"checks.txt"),"C");
            return null;
        }
        byte[] data=File.ReadAllBytes(path);
        if (data.LongLength>cap) throw new IOException("Exceeded size budget");
        return data;
    }
}
namespace ViceVisorMods {
    internal static class ModStore {
        internal static string GameConfigPath(string local,bool privateRuntime) {
            if (local!=SwapFixture.Root) throw new InvalidOperationException("Unexpected config root");
            return Path.Combine(local,privateRuntime ? @"ViceVisor\game.json" : @"AmericasLauncher\config.json");
        }
        internal static string GamePath(string config) { throw new InvalidOperationException("Unexpected game path check"); }
        internal static bool MatchesGame(string game) { throw new InvalidOperationException("Unexpected character check"); }
    }
    internal static class App {
        internal static int Main(string[] args) { throw new InvalidOperationException("Unexpected mods UI"); }
    }
    internal sealed class MandyPlay {
        internal static readonly MandyPlay Installed=new MandyPlay();
        internal static bool Selected(string home) { return false; }
        internal static void RequireTrusted(string state) { throw new InvalidOperationException(); }
        internal static string Validate(string home,string runner) { throw new InvalidOperationException(); }
        internal static void Configure(ProcessStartInfo plan) { throw new InvalidOperationException(); }
        internal void Sync(string home,string runner,Func<string> state,Func<bool> busy) { throw new InvalidOperationException(); }
    }
    internal static class StudioRuntime {
        internal static void Validate(string root) { throw new InvalidOperationException(); }
        internal static bool ValidateStory(string root) { throw new InvalidOperationException(); }
        internal static void Configure(ProcessStartInfo plan,string data,bool studio,bool storyEditor=false,bool life=false) { throw new InvalidOperationException(); }
    }
    internal static class SourceChoice {
        internal static Version ActiveEngine(string folder,string file) { throw new InvalidOperationException(); }
    }
    internal static class LarpCity {
        internal const string Version="fixture";
        internal static ProcessStartInfo Plan(string home,string game,bool small) {
            throw new InvalidOperationException("Community launch must never be selected during a signed Play update.");
        }
    }
    internal static class Home {
        internal static bool GameRunning() { return false; }
        internal static int ShowDashboard(string home) {
            if (home!=Path.Combine(SwapFixture.Root,"ViceVisor"))
                throw new InvalidOperationException("Outside test directory");
            File.WriteAllText(Path.Combine(home,"opened.txt"),Assembly.GetExecutingAssembly().GetName().Version.ToString());
            return 0;
        }
    }
}
'@)
    $cfg = [Security.Cryptography.CspParameters]::new(24)
    $cfg.Flags = [Security.Cryptography.CspProviderFlags]::CreateEphemeralKey -bor [Security.Cryptography.CspProviderFlags]::NoPrompt
    $fixtureKey = [Security.Cryptography.RSACryptoServiceProvider]::new(3072,$cfg)
    function New-TestLauncher([string]$VersionNumber,[string]$Output,[string]$Art=$atlas) {
        $code = Set-TestSource $entry ('AssemblyVersion("'+$version+'")') ('AssemblyVersion("'+$VersionNumber+'.0")')
        [IO.File]::WriteAllText($app,$code)
        & $csc /nologo /target:winexe /main:ViceVisor /langversion:5 /codepage:65001 /warnaserror "/out:$Output" /reference:System.Windows.Forms.dll `
            /reference:System.Web.Extensions.dll /reference:System.Net.Http.dll "/resource:$pin,ReleaseKey.xml" `
            "/resource:$Art,mascot.rgba" $wrapper $app $update
        if ($LASTEXITCODE) { throw "Cannot build dashboard fixture $VersionNumber" }
    }
    function Test-LaunchHandoff([string]$ExpectedVersion) {
        if ([IO.File]::Exists($open)) { [IO.File]::Delete($open) }
        $process = Start-Process -FilePath $installed -ArgumentList '--home' -WorkingDirectory $desktopDir `
            -WindowStyle Hidden -PassThru -Wait
        if ($process.ExitCode -ne 0 -or ![IO.File]::Exists($open) -or [IO.File]::ReadAllText($open) -ne $ExpectedVersion) {
            $log = Join-Path $desktopDir 'logs\updates.log'
            if ([IO.File]::Exists($log)) { Get-Content -LiteralPath $log -Tail 8 }
            throw "Dashboard failed to reopen at $ExpectedVersion"
        }
    }
    try {
        $fixtureKey.PersistKeyInCsp=$false
        [IO.File]::WriteAllText($pin,$fixtureKey.ToXmlString($false))
        New-TestLauncher '1.1.0' $installed
        $oldHash = (Get-FileHash -LiteralPath $installed).Hash
        # A missing launcher feed is normal for older game releases. Direct
        # play checks it once. The dashboard's Play child skips that request.
        foreach ($fromDashboard in $false,$true) {
            $info = [Diagnostics.ProcessStartInfo]::new($installed)
            $info.WorkingDirectory = $desktopDir
            $info.UseShellExecute = $false
            $info.CreateNoWindow = $true
            $info.WindowStyle = [Diagnostics.ProcessWindowStyle]::Hidden
            $info.EnvironmentVariables.Remove('VICE_VISOR_LAUNCHER_RESUME')
            if ($fromDashboard) { $info.EnvironmentVariables['VICE_VISOR_LAUNCHER_RESUME'] = '1' }
            $child = [Diagnostics.Process]::Start($info)
            try {
                if (!$child.WaitForExit(15000) -or $child.ExitCode -ne 0) { throw 'Play did not reach the test runner.' }
            } finally { $child.Dispose() }
            $plays = if ($fromDashboard) { 'PP' } else { 'P' }
            if ([IO.File]::ReadAllText((Join-Path $dir 'checks.txt')) -cne 'C' -or
                [IO.File]::ReadAllText((Join-Path $dir 'play.txt')) -cne $plays) {
                throw 'Unexpected launcher checks or game starts during Play.'
            }
        }
        Write-Output 'PASS Direct play checks the launcher once, dashboard Play skips the duplicate check'
        # Use the real process and log handling on a harmless stub. The player
        # must be able to retry even if the last exit dialog is still open.
        $marker = Join-Path $dir 'fail-game'
        $notice = Join-Path $dir 'notice.txt'
        [IO.File]::WriteAllText($marker,'')
        try {
            $child = [Diagnostics.Process]::Start($info)
            try {
                if (!$child.WaitForExit(15000) -or $child.ExitCode -ne 23 -or
                    [IO.File]::ReadAllText($notice) -notlike 'free VODKA exited with code 23.*.log') {
                    throw 'The exit warning must preserve the game code, show the log and release the Play lock.'
                }
            } finally { $child.Dispose() }
        } finally { [IO.File]::Delete($marker) }
        $child = [Diagnostics.Process]::Start($info)
        try {
            if (!$child.WaitForExit(15000) -or $child.ExitCode -ne 0 -or
                [IO.File]::ReadAllText((Join-Path $dir 'play.txt')) -cne 'PPPP') {
                throw 'Retry failed after a game exit.'
            }
        } finally { $child.Dispose() }
        Write-Output 'PASS Retry after failed Play (lock released before warning, log path and exit code preserved)'
        foreach ($next in '1.1.1','1.1.2','1.1.3') {
            $art = $atlas
            if ($next -eq '1.1.2') {
                # Signed binary with the wrong embedded publisher pin must fail
                # its startup probe. The original dashboard should still open.
                [IO.File]::WriteAllText($pin,'wrong test key')
            } elseif ($next -eq '1.1.3') {
                # Correct publisher pin, but the art is one byte too short to draw.
                [IO.File]::WriteAllText($pin,$fixtureKey.ToXmlString($false))
                $art = $shortAtlas
            }
            New-TestLauncher $next $candidate $art
            $newHash = (Get-FileHash -LiteralPath $candidate).Hash.ToLowerInvariant()
            $payload = [Text.Encoding]::UTF8.GetBytes((@{
                schema=1; version=$next; commit=('a'*40); tag='vice-visor-v0.3.2'
                launcherBytes=(Get-Item -LiteralPath $candidate).Length; launcherSha256=$newHash
            } | ConvertTo-Json -Compress))
            $sig = $fixtureKey.SignData($payload,[Security.Cryptography.CryptoConfig]::MapNameToOID('SHA256'))
            [IO.File]::WriteAllText((Join-Path $feed 'launcher.json'),(@{
                payload=[Convert]::ToBase64String($payload); signature=[Convert]::ToBase64String($sig)
            } | ConvertTo-Json -Compress))
            $before = (Get-FileHash -LiteralPath $installed).Hash
            Test-LaunchHandoff $(if ($next -eq '1.1.1') {'1.1.0.0'} else {'1.1.1.0'})
            if ((Get-FileHash -LiteralPath $installed).Hash -ne $before -or
                (Get-FileHash -LiteralPath (Join-Path $desktopDir 'launcher-pending.bin')).Hash -ne $newHash) {
                throw 'A quick dashboard exit did not leave the authenticated launcher staged'
            }
            Test-LaunchHandoff '1.1.1.0'
            if ((Get-FileHash -LiteralPath (Join-Path $desktopDir 'launcher-previous.bin')).Hash -ne $oldHash) {
                throw 'Unexpected launcher backup'
            }
            $after = (Get-FileHash -LiteralPath $installed).Hash
            if ($next -eq '1.1.1' -and $after -ne $newHash) { throw 'New launcher did not take over' }
            if ($next -ne '1.1.1' -and ($after -ne $before -or
                [IO.File]::ReadAllText((Join-Path $desktopDir 'launcher-rejected.sha256')) -ne $newHash)) {
                throw "Invalid launcher fixture $next did not block launcher swap"
            }
        }
        Write-Output 'PASS LauncherProcessHandoff (quick exit, update, restart, backup, bad pin and truncated atlas rejection)'
    } finally {
        $fixtureKey.Dispose()
    }
} finally {
    # The harness only creates fixtures beside its temporary executable.
    $target = Get-Item -LiteralPath $dir
    if ($target.FullName -ne $expected -or $target.Name -ne $name -or
        ($target.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Unexpected test directory. Skipping cleanup.'
    }
    Remove-Item -LiteralPath $target.FullName -Recurse -Force
}
