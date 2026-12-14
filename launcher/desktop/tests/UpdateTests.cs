// Run scripts/Test-ViceVisorUpdates.ps1. No launcher code, production signing
// key, executable game files, live processes or network requests are needed.
using System;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Text;
using System.Web.Script.Serialization;

internal static class UpdateTests
{
    private static readonly JavaScriptSerializer Json = new JavaScriptSerializer();
    private static readonly byte[] OldRunner = Encoding.UTF8.GetBytes("previous runner");
    private static readonly byte[] OldPlugin = Encoding.UTF8.GetBytes("previous plugin");
    private static RSACryptoServiceProvider key;

    private static void Check(bool ok, string message)
    {
        if (!ok) throw new Exception(message);
    }

    private static string Digest(byte[] bytes)
    {
        using (var sha = SHA256.Create())
            return BitConverter.ToString(sha.ComputeHash(bytes)).Replace("-", "").ToLowerInvariant();
    }

    private static void Same(string path, byte[] expected)
    {
        Check(File.ReadAllBytes(path).SequenceEqual(expected), "Unexpected contents of " + Path.GetFileName(path));
    }

    private sealed class Fixture
    {
        private readonly string runnerDir, runner, settings, otherMod, save;
        internal readonly string Home, Plugin, Pause;
        internal byte[] RunnerBytes, PluginBytes;
        private byte[] manifest;
        internal byte[] NewGameDescriptor() { return (byte[])manifest.Clone(); }
        internal bool Running, FailProbe;
        internal int Manifests, Runners, Plugins, Probes;
        internal bool SawNewPair;

        internal Fixture()
        {
            string root = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, Guid.NewGuid().ToString("N"));
            Home = Directory.CreateDirectory(Path.Combine(root, "home")).FullName;
            runnerDir = Directory.CreateDirectory(Path.Combine(root, "runner")).FullName;
            string mods = Directory.CreateDirectory(Path.Combine(runnerDir, "mods")).FullName;
            runner = Path.Combine(runnerDir, "vodka.exe");
            Plugin = Path.Combine(mods, "ViceVisor.asi");
            Pause = Path.Combine(Home, "updates-off");
            settings = Path.Combine(runnerDir, "settings.ini");
            otherMod = Path.Combine(mods, "other.asi");
            save = Path.Combine(Home, "save.dat");
            File.WriteAllBytes(runner, OldRunner);
            File.WriteAllBytes(Plugin, OldPlugin);
            File.WriteAllText(settings, "ram_assist = 16 GiB");
            File.WriteAllText(otherMod, "unrelated mod");
            File.WriteAllText(save, "unrelated save");
            Publish("1.2.3");
        }

        // Signature cases alter the outer envelope only. Download cases alter
        // one asset after signing, preserving its length.
        internal void Publish(string version, bool badSignature = false, bool malformed = false)
        {
            RunnerBytes = Encoding.UTF8.GetBytes("test runner " + version);
            PluginBytes = Encoding.UTF8.GetBytes("test plugin " + version);
            byte[] payload = Encoding.UTF8.GetBytes(Json.Serialize(new {
                schema = 1, version = version, commit = new string('a', 40),
                runnerSha256 = Digest(RunnerBytes), pluginSha256 = Digest(PluginBytes),
                runnerBytes = RunnerBytes.LongLength, pluginBytes = PluginBytes.LongLength
            }));
            byte[] sig = key.SignData(payload, CryptoConfig.MapNameToOID("SHA256"));
            if (badSignature) sig[0] ^= 1;
            manifest = Encoding.UTF8.GetBytes(Json.Serialize(new {
                payload = Convert.ToBase64String(payload),
                signature = malformed ? "invalid!" : Convert.ToBase64String(sig)
            }));
        }

        private byte[] Fetch(string url, long limit)
        {
            byte[] data;
            if (url.EndsWith("/vice-visor.json", StringComparison.Ordinal)) { ++Manifests; data = manifest; }
            else if (url.EndsWith("/vodka.exe", StringComparison.Ordinal)) { ++Runners; data = RunnerBytes; }
            else if (url.EndsWith("/ViceVisor.asi", StringComparison.Ordinal)) { ++Plugins; data = PluginBytes; }
            else throw new Exception("Unexpected fetch target " + url);
            Check(data.LongLength <= limit, "Bad size limit in download request");
            return (byte[])data.Clone();
        }

        private bool Probe()
        {
            ++Probes;
            SawNewPair |= File.ReadAllBytes(runner).SequenceEqual(RunnerBytes)
                && File.ReadAllBytes(Plugin).SequenceEqual(PluginBytes);
            return !FailProbe;
        }

        // Recreate the updater so version and rollback checks exercise the
        // on-disk state, just as a second launch would.
        internal Updates Open()
        {
            return new Updates(runnerDir, Home, Fetch, () => Running, Probe, key.ToXmlString(false));
        }

        internal void Verify(byte[] exe, byte[] plugin)
        {
            Same(runner, exe);
            Same(Plugin, plugin);
            Check(File.ReadAllText(settings) == "ram_assist = 16 GiB", "Local settings changed");
            Check(File.ReadAllText(otherMod) == "unrelated mod", "Another mod changed");
            Check(File.ReadAllText(save) == "unrelated save", "Save changed");
        }

        internal void Install()
        {
            Check(!String.IsNullOrWhiteSpace(Open().Refresh(true)), "No update result");
            Verify(RunnerBytes, PluginBytes);
            Check(Manifests == 1 && Runners == 1 && Plugins == 1, "Expected exactly one download of each asset");
            Check(SawNewPair, "Post-install probe did not see the matched pair");
        }

        internal void Stage()
        {
            string dir = Directory.CreateDirectory(Path.Combine(Home, "pending")).FullName;
            File.WriteAllBytes(Path.Combine(dir, "vice-visor.json"), manifest);
            File.WriteAllBytes(Path.Combine(dir, "vodka.exe"), RunnerBytes);
            File.WriteAllBytes(Path.Combine(dir, "ViceVisor.asi"), PluginBytes);
        }

        internal void Reject<T>() where T : Exception
        {
            try { Open().Refresh(true); }
            catch (T) { return; }
            throw new Exception("Unsafe update was accepted");
        }
    }

    private static void ReadOnlyCheck()
    {
        var f=new Fixture();
        Check(f.Open().Check()=="Available 1.2.3 from GitHub.","signed check");
        Check(f.Manifests==1 && f.Runners+f.Plugins+f.Probes==0,"check ran an install");
        f.Verify(OldRunner,OldPlugin);
        f.Publish("1.2.4",true);
        try { f.Open().Check(); throw new Exception("invalid signature accepted"); }
        catch (InvalidDataException) { }
        f.Publish("1.2.5");
        f.Stage();
        Check(f.Open().Check()=="Available 1.2.5 (staged).","local release");
        Check(f.Manifests==2 && f.Runners+f.Plugins+f.Probes==0,"staged check fetched binaries");
        File.WriteAllText(f.Pause,"");
        Check(f.Open().Check()=="Updates paused." && f.Manifests==2,"paused check");
        f.Verify(OldRunner,OldPlugin);
    }

    private static void InstallAndRollback()
    {
        var f = new Fixture();
        Check(f.Open().InstalledState()=="No signed receipt", "Unsigned pair mislabeled");
        Check(f.Open().RefreshOnPlay().Contains("unchanged") && f.Manifests+f.Runners+f.Plugins+f.Probes==0,
            "Play must not silently replace an unsigned local build");
        f.Verify(OldRunner,OldPlugin);
        f.Install();
        Check(f.Open().InstalledState()=="Verified stable 1.2.3", "Signed pair not identified");
        File.WriteAllBytes(f.Plugin,OldPlugin);
        Check(f.Open().InstalledState()=="Local files differ from 1.2.3", "Preview labeled as signed");
        File.WriteAllBytes(f.Plugin,f.PluginBytes);
        Check(f.Manifests==1 && f.Probes==1, "Local receipt check touched network or ran the game");
        Check(f.Open().RefreshOnPlay().Contains("1.2.3") && f.Manifests==2, "Play did not check the signed feed");
        f.Verify(f.RunnerBytes, f.PluginBytes);
        Check(f.Runners == 1 && f.Plugins == 1, "Current version downloaded again");
        f.Open().Rollback();
        f.Verify(OldRunner, OldPlugin);
        Check(File.Exists(f.Pause), "Rollback failed to pause automatic updates");
        int count = f.Manifests;
        Check(!String.IsNullOrWhiteSpace(f.Open().Refresh(true)), "No paused result");
        Check(f.Manifests == count && f.Runners == 1 && f.Plugins == 1, "Paused updater tried to download");
        f.Verify(OldRunner, OldPlugin);
    }

    private static void SignatureChecks()
    {
        foreach (bool malformed in new[] { true, false }) {
            var f = new Fixture();
            f.Publish("1.2.3", !malformed, malformed);
            if (malformed) f.Reject<FormatException>();
            else f.Reject<InvalidDataException>();
            Check(f.Manifests == 1 && f.Runners + f.Plugins == 0, "Signature failed after asset download");
            f.Verify(OldRunner, OldPlugin);
        }
    }

    private static void DownloadChecks()
    {
        foreach (bool runner in new[] { true, false }) {
            var f = new Fixture();
            byte[] bytes = runner ? f.RunnerBytes : f.PluginBytes;
            bytes[0] ^= 1;
            f.Reject<InvalidDataException>();
            Check((runner ? f.Runners : f.Plugins) == 1, "Tampered asset was never tested");
            Check(f.Probes == 0, "Untrusted download reached the probe");
            f.Verify(OldRunner, OldPlugin);
        }
    }

    private static void Downgrade()
    {
        var f = new Fixture();
        f.Install();
        byte[] runner = f.RunnerBytes, plugin = f.PluginBytes;
        f.Publish("1.2.2");
        Check(f.Open().Refresh(true).Contains("1.2.3"), "Older signed version was not skipped");
        Check(f.Runners == 1 && f.Plugins == 1, "Downgrade downloaded assets");
        f.Verify(runner, plugin);
    }

    private static void ProbeFailure()
    {
        var f = new Fixture { FailProbe = true };
        f.Reject<InvalidDataException>();
        Check(f.SawNewPair, "Probe failure path never reached the new files");
        Check(!f.Open().Interrupted, "Probe failure left an incomplete update");
        f.Verify(OldRunner, OldPlugin);
    }

    private static void FileInUse()
    {
        var f = new Fixture();
        using (File.Open(f.Plugin, FileMode.Open, FileAccess.Read, FileShare.Read))
            f.Reject<IOException>();
        Check(!f.Open().Interrupted, "File lock left an incomplete update");
        f.Verify(OldRunner, OldPlugin);
    }

    private static void OfflineAndRunning()
    {
        var f = new Fixture();
        f.Open().Refresh(false);
        Check(f.Manifests + f.Runners + f.Plugins == 0, "Offline refresh tried a download");
        f.Verify(OldRunner, OldPlugin);
        f.Running = true;
        f.Reject<InvalidOperationException>();
        Check(f.Manifests == 0, "Updater tried to fetch while the game was running");
        f.Verify(OldRunner, OldPlugin);
    }

    private static void LocalChanges()
    {
        var f = new Fixture();
        f.Install();
        byte[] installed = f.RunnerBytes;
        byte[] local = Encoding.UTF8.GetBytes("local plugin build");
        File.WriteAllBytes(f.Plugin, local);
        f.Publish("1.2.4");
        f.Reject<InvalidDataException>();
        Check(f.Runners == 1 && f.Plugins == 1, "Updater downloaded over a local change");
        f.Verify(installed, local);
    }

    private static void StagedInstall()
    {
        var f = new Fixture();
        f.Stage();
        Check(f.Open().Refresh(false).Contains("1.2.3"), "Staged update was not installed");
        Check(f.Manifests + f.Runners + f.Plugins == 0, "Staged update contacted the feed");
        f.Verify(f.RunnerBytes, f.PluginBytes);
    }

    private static void RecoverInterruptedPair()
    {
        var f = new Fixture();
        f.Install();
        byte[] firstRunner = f.RunnerBytes, firstPlugin = f.PluginBytes;
        f.Publish("1.2.4");
        f.Open().Refresh(true);
        f.Verify(f.RunnerBytes, f.PluginBytes);
        // Model an interrupted replacement with only the new runner present.
        File.WriteAllBytes(f.Plugin, firstPlugin);
        File.WriteAllText(Path.Combine(f.Home, "update-in-progress"), "recover");
        Check(f.Open().Interrupted, "Missing recovery marker");
        f.Open().Refresh(false);
        f.Verify(firstRunner, firstPlugin);
        Check(!f.Open().Interrupted && f.Manifests == 2, "Offline recovery did not finish cleanly");
        // A retry must also see the restored version metadata, not 1.2.4.
        f.Open().Refresh(true);
        f.Verify(f.RunnerBytes, f.PluginBytes);
    }

    private static void DamagedRollback()
    {
        var f = new Fixture();
        f.Install();
        File.WriteAllText(Path.Combine(f.Home, "previous", "ViceVisor.asi"), "changed backup");
        try {
            f.Open().Rollback();
            throw new Exception("Damaged backup was accepted");
        } catch (InvalidDataException) {
            f.Verify(f.RunnerBytes, f.PluginBytes);
        }
    }

    private sealed class Dashboard
    {
        private const string Base="https://github.com/jthmz/Vice-Visor/releases/";
        internal readonly Fixture Game=new Fixture();
        internal readonly string FileName;
        internal readonly byte[] Previous=Encoding.UTF8.GetBytes("old launch");
        internal readonly Version Installed=new Version(1,1,0,0);
        internal byte[] Descriptor,Image;
        internal int Checks,Downloads,Probes;
        internal bool Playing,Offline;
        internal string Applied;
        internal Dashboard()
        {
            FileName=Path.Combine(Game.Home,Updates.LauncherFile);
            File.WriteAllBytes(FileName,Previous);
            Publish("1.1.1");
        }
        internal void Publish(string version,string tag="vice-visor-v0.3.2",int? length=null)
        {
            Image=Encoding.UTF8.GetBytes("launcher "+version);
            var body=Encoding.UTF8.GetBytes(Json.Serialize(new {
                schema=1,version=version,tag=tag,commit=new string('d',40),
                launcherSha256=Digest(Image),launcherBytes=length??Image.Length
            }));
            Descriptor=Encoding.UTF8.GetBytes(Json.Serialize(new {
                payload=Convert.ToBase64String(body),
                signature=Convert.ToBase64String(key.SignData(body,CryptoConfig.MapNameToOID("SHA256")))
            }));
        }
        private byte[] Fetch(string url,long cap)
        {
            if (Offline) throw new IOException("offline");
            if (url==Base+"latest/download/launcher.json") {
                Checks++;
                Check(cap==16384,"launcher descriptor size bound");
                return Descriptor;
            }
            Check(url==Base+"download/vice-visor-v0.3.2/ViceVisor-Launch.exe",
                "unexpected launcher fetch target "+url);
            Check(cap==Image.Length,"launcher download size bound");
            Downloads++;
            return Image;
        }
        internal Updates Open()
        {
            return new Updates(Game.Home,Game.Home,Fetch,()=>Playing,
                delegate { throw new Exception("Dashboard update touched the game"); },key.ToXmlString(false));
        }
        internal void Stage()
        {
            Check(Open().RefreshLauncher(Installed,true).Contains("staged"),"launcher not staged");
            Same(FileName,Previous);
            Check(Open().PrepareHelper(Installed),"no launcher handoff");
            Same(Path.Combine(Game.Home,Updates.HelperFile),Previous);
        }
        internal void Apply(int fail=0)
        {
            Open().ApplyLauncher(Installed,delegate(string file,Version version) {
                Check(version==new Version(1,1,1,0),"launcher version confused with game tag");
                Same(file,Image);
                Check((++Probes==2)==(file==FileName),"wrong launcher probe order");
                return Probes!=fail;
            },out Applied);
        }
    }

    private static void Reject<T>(Action work) where T:Exception
    {
        try { work(); }
        catch(T) { return; }
        throw new Exception("Expected "+typeof(T).Name);
    }

    private static void LauncherUpgrade()
    {
        var d=new Dashboard();
        Check(d.Open().RefreshLauncher(d.Installed,false).Contains("Available 1.1.1") &&
            d.Checks==1 && d.Downloads==0,"read-only launcher check");
        d.Stage();
        d.Offline=true;
        Check(d.Open().RefreshLauncher(d.Installed,true).Contains("staged"),"cannot resume offline");
        d.Apply();
        Same(d.FileName,d.Image);
        Same(Path.Combine(d.Game.Home,"launcher-previous.bin"),d.Previous);
        d.Open().CheckRestart(d.Applied);
        Check(d.Applied==Digest(d.Image) && d.Checks==2 && d.Downloads==1 && d.Probes==2,
            "launcher did not verify the exact published file");
        Check(!d.Open().PrepareHelper(new Version(1,1,1,0)),"repeated successful handoff");
        d.Open().RestoreLauncher(d.Applied);
        d.Open().CheckRestart(null);
        Same(d.FileName,d.Previous);
        d.Game.Verify(OldRunner,OldPlugin);
    }

    private static void LauncherTrust()
    {
        var d=new Dashboard();
        d.Descriptor=d.Game.NewGameDescriptor();
        Reject<InvalidDataException>(()=>d.Open().RefreshLauncher(d.Installed,true));
        d.Publish("1.1.2","vice-visor-v1.0.0/../../other");
        Reject<InvalidDataException>(()=>d.Open().RefreshLauncher(d.Installed,true));
        d.Publish("1.1.1",length:16777217);
        Reject<InvalidDataException>(()=>d.Open().RefreshLauncher(d.Installed,true));
        d.Publish("1.1.1");
        string descriptor=Encoding.UTF8.GetString(d.Descriptor);
        int index=descriptor.IndexOf("\"signature\":\"",StringComparison.Ordinal)+13;
        d.Descriptor[index]=(byte)(d.Descriptor[index]=='A' ? 'B' : 'A');
        Reject<InvalidDataException>(()=>d.Open().RefreshLauncher(d.Installed,true));
        Check(d.Downloads==0,"download before authenticating the launcher manifest");
        d.Publish("1.1.1");
        d.Image[0]^=1;
        Reject<InvalidDataException>(()=>d.Open().RefreshLauncher(d.Installed,true));
        Check(!d.Open().PrepareHelper(d.Installed),"tampered installer staged");
        Same(d.FileName,d.Previous);
    }

    private static void LauncherVersions()
    {
        var d=new Dashboard();
        File.WriteAllText(d.Game.Pause,"");
        Check(d.Open().RefreshLauncher(d.Installed,true).Contains("paused") && d.Checks==0,"ignored pause");
        File.Delete(d.Game.Pause);
        d.Playing=true;
        Reject<InvalidOperationException>(()=>d.Open().RefreshLauncher(d.Installed,true));
        Check(d.Checks==0,"launcher checked during gameplay");
        d.Playing=false;
        d.Descriptor=null;
        Check(d.Open().RefreshLauncher(d.Installed,true).Contains("No launcher"),"legacy release must remain usable");
        foreach(string old in new[]{"1.0.9","1.1.0"}) {
            d.Publish(old);
            Check(d.Open().RefreshLauncher(d.Installed,true).Contains("Up to date"),"launcher downgrade");
        }
        Check(d.Downloads==0,"unnecessary downloads");
        d.Offline=true;
        Reject<IOException>(()=>d.Open().RefreshLauncher(d.Installed,true));
        Same(d.FileName,d.Previous);
    }

    private static void LauncherCorruptStage()
    {
        var d=new Dashboard();
        d.Stage();
        byte[] userBuild=Encoding.ASCII.GetBytes("local application");
        File.WriteAllBytes(d.FileName,userBuild);
        Reject<InvalidDataException>(()=>d.Open().PrepareHelper(d.Installed));
        Reject<InvalidDataException>(()=>d.Apply());
        Same(d.FileName,userBuild);
        File.WriteAllBytes(d.FileName,d.Previous);
        File.WriteAllBytes(Path.Combine(d.Game.Home,"launcher-pending.bin"),userBuild);
        Reject<InvalidDataException>(()=>d.Apply());
        d.Stage();
        d.Playing=true;
        Check(!d.Open().PrepareHelper(d.Installed),"helper launched while playing");
        Reject<InvalidOperationException>(()=>d.Apply());
        d.Playing=false;
        File.WriteAllText(d.Game.Pause,"");
        d.Apply();
        Check(!d.Open().PrepareHelper(d.Installed) && d.Probes==0,"probe despite pause");
        Same(d.FileName,d.Previous);
    }

    private static void LauncherProbeFailure()
    {
        foreach(int failed in new[]{1,2}) {
            var d=new Dashboard();
            d.Stage();
            Reject<InvalidDataException>(()=>d.Apply(failed));
            Check(d.Applied==null && d.Probes==failed,"failed probe was accepted");
            d.Open().CheckRestart(null);
            Same(d.FileName,d.Previous);
            Check(!d.Open().PrepareHelper(d.Installed) &&
                d.Open().RefreshLauncher(d.Installed,true).Contains("Skipped"),"infinite launcher retry");
            d.Publish("1.1.2");
            d.Stage();
            d.Game.Verify(OldRunner,OldPlugin);
        }
    }

    private static int Main()
    {
        try {
            var csp = new CspParameters(24) {
                Flags = CspProviderFlags.CreateEphemeralKey | CspProviderFlags.NoPrompt
            };
            using (key = new RSACryptoServiceProvider(3072, csp)) {
                key.PersistKeyInCsp = false;
                Action[] tests = { ReadOnlyCheck, InstallAndRollback, SignatureChecks, DownloadChecks,
                    Downgrade, ProbeFailure, FileInUse, OfflineAndRunning, LocalChanges, StagedInstall,
                    RecoverInterruptedPair, DamagedRollback, LauncherUpgrade, LauncherTrust,
                    LauncherVersions, LauncherCorruptStage, LauncherProbeFailure };
                foreach (Action test in tests) {
                    test();
                    Console.WriteLine("PASS " + test.Method.Name);
                }
                Console.WriteLine("Vice Visor offline updater tests passed ({0} groups).", tests.Length);
            }
            return 0;
        } catch (Exception error) {
            Console.Error.WriteLine(error);
            return 1;
        }
    }
}
