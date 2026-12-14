// Offline tests run entirely under the temporary folder created by
// scripts/Test-ViceVisorInstall.ps1. The "executables" here are text files.
using System;
using System.IO;
using System.Security.Cryptography;
using System.Text;
using System.Web.Script.Serialization;

internal static class InstallTests
{
    private static readonly JavaScriptSerializer Json=new JavaScriptSerializer();
    private static RSACryptoServiceProvider signing;
    private static readonly byte[] Binary=Encoding.UTF8.GetBytes("released runner");
    private static readonly byte[] Plugin=Encoding.UTF8.GetBytes("released plugin");

    private static string Digest(byte[] input)
    {
        using (var sha=SHA256.Create()) return BitConverter.ToString(sha.ComputeHash(input)).Replace("-","");
    }

    private static void Check(bool ok,string message)
    {
        if (!ok) throw new Exception(message);
    }

    private static void Reject<T>(Action run) where T:Exception
    {
        try { run(); }
        catch (T) { return; }
        throw new Exception("Expected "+typeof(T).Name);
    }

    private sealed class Fixture
    {
        internal readonly string Home, Dir, State, Runner, Asi, Hook, Config, Current, Game;
        internal bool Running, FailProbe, BadAsset, FailSignature, MissingRelease;
        internal int Requests, Probes;
        internal Action DuringDownload, DuringProbe;

        internal Fixture()
        {
            string root=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,Guid.NewGuid().ToString("N"));
            Home=Path.Combine(root,"AmericasLauncher");
            State=Directory.CreateDirectory(Path.Combine(root,"ViceVisor")).FullName;
            Dir=Path.Combine(Home,@"sources\vodka\target\release");
            Directory.CreateDirectory(Path.Combine(Dir,"mods"));
            Runner=Path.Combine(Dir,"vodka.exe");
            Asi=Path.Combine(Dir,@"mods\ViceVisor.asi");
            Hook=Path.Combine(Dir,@"mods\ViceHook.dll");
            Config=Path.Combine(Home,"config.json");
            Current=Path.Combine(State,"installed.json");
            Game=Path.Combine(root,"game_scarlett_master.exe");
            File.WriteAllText(Runner,"stock runner");
            File.WriteAllText(Hook,"test hook");
            File.WriteAllText(Game,"fixture");
            File.WriteAllText(Config,Json.Serialize(new {GameFolder=root,GameExe=Path.GetFileName(Game)}));
        }

        internal string Preflight()
        {
            return Setup.Check(Home,Digest(Encoding.UTF8.GetBytes("test hook")),()=>Running);
        }

        private byte[] Fetch(string url,long max)
        {
            ++Requests;
            const string releases="https://github.com/jthmz/Vice-Visor/releases/";
            const string tag=releases+"download/vice-visor-v2.3.4/";
            if (url==releases+"latest/download/vice-visor.json") {
                if (MissingRelease) return null;
                var payload=Encoding.UTF8.GetBytes(Json.Serialize(new {
                    schema=1,version="2.3.4",commit=new string('b',40),
                    runnerBytes=Binary.Length,runnerSha256=Digest(Binary),
                    pluginBytes=Plugin.Length,pluginSha256=Digest(Plugin)
                }));
                byte[] signature=signing.SignData(payload,CryptoConfig.MapNameToOID("SHA256"));
                if (FailSignature) signature[0]^=1;
                return Encoding.UTF8.GetBytes(Json.Serialize(new {
                    payload=Convert.ToBase64String(payload),signature=Convert.ToBase64String(signature)
                }));
            }
            if (url==tag+"vodka.exe" && max==Binary.Length) return Binary;
            if (url==tag+"ViceVisor.asi" && max==Plugin.Length) {
                if (DuringDownload!=null) DuringDownload();
                return BadAsset ? new byte[Plugin.Length] : Plugin;
            }
            throw new Exception("Unexpected request "+url);
        }

        internal Updates Open()
        {
            return new Updates(Dir,State,Fetch,()=>Running,delegate {
                ++Probes;
                Check(File.ReadAllText(Runner)=="released runner" && File.ReadAllText(Asi)=="released plugin",
                    "Probe did not see the new pair");
                if (DuringProbe!=null) DuringProbe();
                return !FailProbe;
            },signing.ToXmlString(false));
        }

        internal void VerifyStock()
        {
            Check(File.ReadAllText(Runner)=="stock runner" && !File.Exists(Asi) && !File.Exists(Current)
                && File.ReadAllText(Hook)=="test hook" && File.ReadAllText(Game)=="fixture","Original files changed");
            Check(!Open().Interrupted,"Unfinished install");
        }
    }

    private static void Prerequisites()
    {
        var f=new Fixture();
        Check(f.Preflight()==f.Dir,"Configured folder rejected");
        File.WriteAllText(f.Config,Json.Serialize(new { GameExe=f.Game }));
        Check(f.Preflight()==f.Dir,"Absolute path rejected");
        f.Running=true;
        Reject<InvalidOperationException>(()=>f.Preflight());
        f.Running=false;
        File.WriteAllText(f.Hook,"unknown");
        Reject<InvalidDataException>(()=>f.Preflight());
        File.Delete(f.Hook);
        Reject<FileNotFoundException>(()=>f.Preflight());
        File.WriteAllText(f.Config,"{}");
        Reject<InvalidDataException>(()=>f.Preflight());
        File.Delete(f.Config);
        Reject<FileNotFoundException>(()=>f.Preflight());
        Check(f.Requests==0 && !File.Exists(f.Asi),"Preflight wrote files or fetched a release");
    }

    private static void FirstInstallAndRepair()
    {
        var f=new Fixture();
        Reject<FileNotFoundException>(()=>f.Open().Refresh(true));
        f.VerifyStock();
        var staged=Directory.CreateDirectory(Path.Combine(f.State,"pending")).FullName;
        File.WriteAllText(Path.Combine(staged,"vice-visor.json"),"bad local data");
        Check(f.Open().Install().StartsWith("Installed 2.3.4"),"No stable install");
        int requests=f.Requests;
        Check(f.Open().Install().StartsWith("Current version"),"Repeat setup failed");
        Check(f.Probes==1 && f.Requests==requests+1,"Reinstalled on repeat");
        f.Open().Rollback();
        f.VerifyStock();
        Check(File.Exists(Path.Combine(f.State,"updates-off")),"Rollback did not pause");
    }

    private static void RejectBadRelease()
    {
        var f=new Fixture { FailSignature=true };
        Reject<InvalidDataException>(()=>f.Open().Install());
        Check(f.Requests==1,"Unverified signature reached downloads");
        f.FailSignature=false;
        f.BadAsset=true;
        Reject<InvalidDataException>(()=>f.Open().Install());
        f.MissingRelease=true;
        Reject<InvalidOperationException>(()=>f.Open().Install());
        Check(f.Probes==0,"Invalid release reached the probe");
        f.VerifyStock();
    }

    private static void RespectPauseAndSession()
    {
        var f=new Fixture { Running=true };
        Reject<InvalidOperationException>(()=>f.Open().Install());
        f.Running=false;
        File.WriteAllText(Path.Combine(f.State,"updates-off"),"");
        Reject<InvalidOperationException>(()=>f.Open().Install());
        Check(f.Requests==0,"Downloaded when paused or active");
        f.VerifyStock();
    }

    private static void ConcurrentChange()
    {
        var f=new Fixture();
        f.DuringDownload=()=>File.WriteAllText(f.Asi,"custom build");
        Reject<IOException>(()=>f.Open().Install());
        Check(File.ReadAllText(f.Asi)=="custom build" && File.ReadAllText(f.Runner)=="stock runner",
              "Concurrent edit was lost");
        var g=new Fixture();
        g.DuringDownload=()=>g.Running=true;
        Reject<InvalidOperationException>(()=>g.Open().Install());
        g.VerifyStock();
    }

    private static void AutomaticRecovery()
    {
        var f=new Fixture { FailProbe=true };
        Reject<InvalidDataException>(()=>f.Open().Install());
        f.VerifyStock();
        f.DuringProbe=()=>f.Running=true;
        Reject<InvalidOperationException>(()=>f.Open().Install());
        Check(f.Open().Interrupted,"Expected recovery journal");
        f.Running=false;
        f.Open().Recover();
        f.VerifyStock();
    }

    private static void ProtectModifiedFiles()
    {
        foreach (bool runner in new[] { false,true }) {
            var f=new Fixture();
            f.Open().Install();
            string path=runner ? f.Runner : f.Asi;
            File.WriteAllText(path,"recompiled");
            Reject<InvalidDataException>(()=>f.Open().Install());
            Reject<InvalidDataException>(()=>f.Open().Rollback());
            Check(File.ReadAllText(path)=="recompiled" && File.Exists(f.Asi)
                && File.Exists(f.Current) && !f.Open().Interrupted,"Lost a local build");
        }
    }

    private static void LegacyBackup()
    {
        var f=new Fixture();
        File.WriteAllText(f.Asi,"existing plugin");
        f.Open().Install();
        File.Delete(Path.Combine(f.State,@"previous\next.json"));
        f.Open().Rollback();
        Check(File.ReadAllText(f.Asi)=="existing plugin" && File.ReadAllText(f.Runner)=="stock runner",
              "Could not use a legacy backup");
    }

    private static void DesktopLink()
    {
        var f=new Fixture();
        string desktop=Directory.CreateDirectory(Path.Combine(f.Home,"test desktop")).FullName;
        string link=Path.Combine(desktop,"Vice Visor.lnk");
        string exe=Path.Combine(f.State,"ViceVisor-Launch.exe");
        string modsLink=Path.Combine(desktop,"Vice Visor Mods.lnk");
        string modsExe=Path.Combine(f.State,"ViceVisor-Mods.exe");
        dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        using (var shortcut=new DesktopShortcut(f.Dir,f.State,desktop)) {
            shortcut.Prepare();
            Check(!File.Exists(link) && !File.Exists(exe) && !File.Exists(modsLink)
                && !File.Exists(modsExe),"Published before validation");
        }
        Check(Directory.GetFiles(desktop).Length==0 && Directory.GetFiles(f.State).Length==0,
              "Failed setup left temporary files");
        string oldLinkHash=null;
        for (int n=0; n<2; ++n) {
            if (n==1) {
                LegacyModsLink(f,desktop);
                oldLinkHash=Digest(File.ReadAllBytes(modsLink));
            }
            using (var shortcut=new DesktopShortcut(f.Dir,f.State,desktop)) {
                shortcut.Prepare();
                shortcut.Publish();
            }
            Check(File.Exists(exe) && File.Exists(link),"Missing shortcut or launcher");
            dynamic play=shell.CreateShortcut(link);
            Check(play.TargetPath==exe && play.WorkingDirectory==f.Dir && play.Arguments=="--home",
                "Wrong dashboard shortcut settings");
            Check(File.Exists(modsExe) && !File.Exists(modsLink) && Directory.GetFiles(desktop).Length==1,
                "Expected one dashboard link and an installed Mods Manager");
            Check(Digest(File.ReadAllBytes(modsExe))==Digest(File.ReadAllBytes(
                Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"ViceVisor-Mods.exe"))),"Wrong manager resource");
        }
        var backup=Directory.GetDirectories(Path.Combine(f.State,"backups"));
        Check(backup.Length==1 && Directory.GetFiles(backup[0]).Length==5 &&
              File.Exists(Path.Combine(backup[0],"ViceVisor-Mods.exe")) &&
              File.Exists(Path.Combine(backup[0],"Vice Visor Mods.lnk")),
              "Existing shortcut files were not backed up");
        Check(Digest(File.ReadAllBytes(Path.Combine(backup[0],"Vice Visor Mods.lnk")))==oldLinkHash,
            "Legacy manager link was not archived intact");
        // Reinstalling to refresh a stale desktop view must not recreate the
        // manager shortcut or disturb the one archived by the first upgrade.
        using (var shortcut=new DesktopShortcut(f.Dir,f.State,desktop)) {
            shortcut.Prepare();
            shortcut.Publish();
        }
        Check(Directory.GetFiles(desktop).Length==1 && File.Exists(link) && !File.Exists(modsLink)
              && Digest(File.ReadAllBytes(Path.Combine(backup[0],"Vice Visor Mods.lnk")))==oldLinkHash,
              "Repeat setup did not preserve a single desktop shortcut and its backup");
        dynamic old=shell.CreateShortcut(link);
        old.Arguments="";
        old.Save();
        using (new DesktopShortcut(f.Dir,f.State,desktop)) { } // Existing direct play
        old.Arguments="--update";
        old.Save();
        Reject<IOException>(()=>new DesktopShortcut(f.Dir,f.State,desktop));
        old.Arguments="";
        old.TargetPath=f.Game;
        old.Save();
        Reject<IOException>(()=>new DesktopShortcut(f.Dir,f.State,desktop));
        Check(shell.CreateShortcut(link).TargetPath==f.Game,"Overwrote unrelated shortcut");
    }

    private static void LegacyModsLink(Fixture f,string desktop)
    {
        string link=Path.Combine(desktop,"Vice Visor Mods.lnk");
        string target=Path.Combine(f.State,"ViceVisor-Mods.exe");
        dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        dynamic old=shell.CreateShortcut(link);
        old.TargetPath=target;
        old.Arguments="";
        old.WorkingDirectory=f.State;
        old.IconLocation=target+",0";
        old.Description="Manage Vice Visor story mods";
        old.Save();
    }

    private static void ProtectManagerLink()
    {
        dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        foreach (string field in new[]{"target","arguments","folder","icon","description","style","hotkey"}) {
            var f=new Fixture();
            string desktop=Directory.CreateDirectory(Path.Combine(f.Home,"test desktop")).FullName;
            string link=Path.Combine(desktop,"Vice Visor Mods.lnk");
            LegacyModsLink(f,desktop);
            using (var shortcut=new DesktopShortcut(f.Dir,f.State,desktop)) {
                shortcut.Prepare();
                dynamic changed=shell.CreateShortcut(link);
                switch (field) {
                    case "target": changed.TargetPath=f.Game; break;
                    case "arguments": changed.Arguments="--custom"; break;
                    case "folder": changed.WorkingDirectory=f.Home; break;
                    case "icon": changed.IconLocation=f.Game+",0"; break;
                    case "description": changed.Description="My copy"; break;
                    case "style": changed.WindowStyle=3; break;
                    case "hotkey": changed.Hotkey="CTRL+ALT+V"; break;
                }
                changed.Save();
                string before=Digest(File.ReadAllBytes(link));
                shortcut.Publish();
                Check(File.Exists(link) && before==Digest(File.ReadAllBytes(link)),
                    "Modified manager link was replaced or moved: "+field);
            }
        }
    }

    private static int Main()
    {
        try {
            using (signing=new RSACryptoServiceProvider(2048,new CspParameters(24) {
                Flags=CspProviderFlags.CreateEphemeralKey | CspProviderFlags.NoPrompt
            })) {
                signing.PersistKeyInCsp=false;
                Action[] tests={ Prerequisites,FirstInstallAndRepair,RejectBadRelease,RespectPauseAndSession,
                    ConcurrentChange,AutomaticRecovery,ProtectModifiedFiles,LegacyBackup,DesktopLink,ProtectManagerLink };
                foreach (var test in tests) {
                    test();
                    Console.WriteLine("PASS "+test.Method.Name);
                }
                Console.WriteLine("Vice Visor offline setup checks passed ({0} groups).",tests.Length);
            }
            return 0;
        } catch (Exception e) { Console.Error.WriteLine(e); return 1; }
    }
}
