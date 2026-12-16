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
        private const string PlayerSettings = "[picture]\r\nframe_generation = 2x\r\nframe_generator = default\r\n"+
            "neural_rendering = on\r\nupscaler_mode = quality\r\nram_assist = 16 GiB\r\n";
        internal readonly string Home, Plugin, Pause;
        internal byte[] RunnerBytes, PluginBytes;
        private byte[] manifest;
        internal byte[] NewGameDescriptor() { return (byte[])manifest.Clone(); }
        internal void SupplyDescriptor(byte[] bytes) { manifest = (byte[])bytes.Clone(); }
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
            File.WriteAllText(settings, PlayerSettings);
            File.WriteAllText(otherMod, "unrelated mod");
            File.WriteAllText(save, "unrelated save");
            Publish("1.2.3");
        }

        // Signature cases alter the outer envelope only. Download cases alter
        // one asset after signing, preserving its length.
        internal void Publish(string version, bool badSignature = false, bool malformed = false, string engine = null)
        {
            RunnerBytes = Encoding.UTF8.GetBytes("test runner " + version);
            PluginBytes = Encoding.UTF8.GetBytes("test plugin " + version);
            var body = new System.Collections.Generic.Dictionary<string,object> {
                {"schema",1}, {"version",version}, {"commit",new string('a',40)},
                {"runnerSha256",Digest(RunnerBytes)}, {"pluginSha256",Digest(PluginBytes)},
                {"runnerBytes",RunnerBytes.LongLength}, {"pluginBytes",PluginBytes.LongLength}
            };
            if (engine!=null) body["engine"]=engine;
            byte[] payload = Encoding.UTF8.GetBytes(Json.Serialize(body));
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
            Check(File.ReadAllText(settings) == PlayerSettings, "Local graphics or RAM settings changed");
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
        Version offered;
        Check(f.Open().Check(out offered)=="Available 1.2.3 from GitHub." && offered==null,
            "Original signed check has no engine information");
        Check(f.Manifests==1 && f.Runners+f.Plugins+f.Probes==0,"check ran an install");
        f.Verify(OldRunner,OldPlugin);
        f.Publish("1.2.4",true);
        try { f.Open().Check(); throw new Exception("invalid signature accepted"); }
        catch (InvalidDataException) { }
        f.Publish("1.2.5",engine:"0.7.6");
        f.Stage();
        Check(f.Open().Check(out offered)=="Available 1.2.5 (staged)." && offered==new Version(0,7,6),
            "The staged offer identifies its engine without installing");
        Check(f.Manifests==2 && f.Runners+f.Plugins+f.Probes==0,"staged check fetched binaries");
        File.WriteAllText(f.Pause,"");
        Check(f.Open().Check(out offered)=="Updates paused." && offered==null && f.Manifests==2,"paused check");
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

    // The schema 1 launcher shipped before signed engine metadata.
    private sealed class OldRelease
    {
        public int schema { get; set; }
        public string channel { get; set; }
        public string version { get; set; }
        public string commit { get; set; }
        public string runnerSha256 { get; set; }
        public string pluginSha256 { get; set; }
        public long runnerBytes { get; set; }
        public long pluginBytes { get; set; }
    }

    private static void SignedEngine()
    {
        var f = new Fixture();
        f.Publish("0.4.2");
        f.Install();
        Version engine;
        Check(f.Open().InstalledState(out engine)=="Verified stable 0.4.2" && engine==null,
            "Original signed receipts do not require an engine field");
        f.Publish("1.2.5",engine:"0.7.6");
        Check(f.Open().Check(out engine)=="Available 1.2.5 from GitHub." && engine==new Version(0,7,6),
            "Check identifies the offered engine before downloading any binaries");
        Check(f.Open().InstalledState(out engine)=="Verified stable 0.4.2" && engine==null &&
            f.Runners==1 && f.Plugins==1,"A newer offer does not relabel the installed game");
        var envelope=Json.Deserialize<System.Collections.Generic.Dictionary<string,string>>(
            Encoding.UTF8.GetString(f.NewGameDescriptor()));
        var old=Json.Deserialize<OldRelease>(Encoding.UTF8.GetString(Convert.FromBase64String(envelope["payload"])));
        Check(old.schema==1 && old.version=="1.2.5" && old.channel==null && old.commit==new string('a',40) &&
            old.runnerSha256==Digest(f.RunnerBytes) && old.runnerBytes==f.RunnerBytes.Length &&
            old.pluginSha256==Digest(f.PluginBytes) && old.pluginBytes==f.PluginBytes.Length,
            "Previous schema 1 parser still reads an extended descriptor");
        f.Open().RefreshOnPlay();
        Check(f.Open().InstalledState(out engine)=="Verified stable 1.2.5" && engine==new Version(0,7,6),
            "Play identifies a newly installed signed engine");
        File.WriteAllBytes(f.Plugin,OldPlugin);
        Check(f.Open().InstalledState(out engine)=="Local files differ from 1.2.5" && engine==null,
            "An edited pair cannot inherit the signed engine");
        File.WriteAllBytes(f.Plugin,f.PluginBytes);
        f.Open().Rollback();
        Check(f.Open().InstalledState(out engine)=="Verified stable 0.4.2" && engine==null,
            "Rollback restores the prior engine identity");
        foreach(string bad in new[]{"v0.7.6","0.7.6.0","0.7","00.7.6","0.7.6-rc",""}) {
            var invalid = new Fixture();
            invalid.Publish("1.2.5",engine:bad);
            Reject<InvalidDataException>(()=>invalid.Open().Check());
            Check(invalid.Runners+invalid.Plugins==0,"Invalid engine accepted for download");
        }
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

    private static void EnrollStory(Fixture f)
    {
        f.Install();
        var copy=Path.Combine(f.Home,"previous");
        var receipt=File.ReadAllBytes(Path.Combine(f.Home,"installed.json"));
        File.WriteAllBytes(Path.Combine(copy,"vodka.exe"),f.RunnerBytes);
        File.WriteAllBytes(Path.Combine(copy,"ViceVisor.asi"),f.PluginBytes);
        File.WriteAllBytes(Path.Combine(copy,"installed.json"),receipt);
        File.WriteAllText(Path.Combine(copy,"hashes.txt"),(Digest(f.RunnerBytes)+"\n"+
            Digest(f.PluginBytes)+"\n"+Digest(receipt)).ToUpperInvariant());
        File.WriteAllText(Path.Combine(f.Home,"story-local.txt"),(Digest(receipt)+"\n"+
            Digest(OldRunner)+"\n"+Digest(OldPlugin)).ToUpperInvariant(),Encoding.ASCII);
        File.WriteAllBytes(Path.Combine(Path.GetDirectoryName(Path.GetDirectoryName(f.Plugin)),"vodka.exe"),OldRunner);
        File.WriteAllBytes(f.Plugin,OldPlugin);
    }

    private static void LocalStoryUpgrade()
    {
        var f=new Fixture();
        EnrollStory(f);
        Check(f.Open().InstalledState()=="Local story build","local was not recognized");
        Check(f.Open().RefreshOnPlay().Contains("Local story build"),"signed floor mislabeled");
        f.Publish("1.2.2");
        Check(f.Open().Check().Contains("Local story build"),"offered downgrade");
        f.Open().RefreshOnPlay();
        f.Verify(OldRunner,OldPlugin);
        Check(f.Runners==1 && f.Plugins==1,"downgrade downloaded files");
        f.Publish("1.2.4",true);
        f.Reject<InvalidDataException>();
        f.Publish("1.2.4");
        f.FailProbe=true;
        f.Reject<InvalidDataException>();
        f.Verify(OldRunner,OldPlugin);
        Check(f.Open().InstalledState()=="Local story build","failed probe lost enrollment");
        f.FailProbe=false;
        Check(f.Open().RefreshOnPlay().Contains("Installed 1.2.4"),"automatic signed upgrade lost");
        f.Verify(f.RunnerBytes,f.PluginBytes);
        Check(f.Open().InstalledState()=="Verified stable 1.2.4","stale local pin");
        f.Open().Rollback();
        f.Verify(OldRunner,OldPlugin);
        Check(File.Exists(f.Pause) && f.Open().InstalledState()=="Local story build","rollback lost local pair");
    }

    private static void LocalStoryProtection()
    {
        var f=new Fixture();
        EnrollStory(f);
        f.Open().Rollback();
        f.Verify(f.RunnerBytes,f.PluginBytes);
        Check(f.Open().InstalledState()=="Verified stable 1.2.3","rollback to original signed release");
        f=new Fixture();
        EnrollStory(f);
        File.WriteAllBytes(f.Plugin,f.PluginBytes);
        File.WriteAllText(Path.Combine(f.Home,"update-in-progress"),"recover");
        f.Open().Recover();
        f.Verify(f.RunnerBytes,f.PluginBytes);
        f=new Fixture();
        EnrollStory(f);
        f.Publish("1.2.4");
        File.WriteAllText(f.Plugin,"other local changes");
        f.Reject<InvalidDataException>();
        Reject<InvalidDataException>(()=>f.Open().Rollback());
        Check(File.ReadAllText(f.Plugin)=="other local changes","rollback clobbered local edits");
        f=new Fixture();
        EnrollStory(f);
        f.Publish("1.2.4");
        File.WriteAllBytes(Path.Combine(f.Home,"installed.json"),f.NewGameDescriptor());
        f.Publish("1.2.5");
        f.Reject<InvalidDataException>();
        f.Verify(OldRunner,OldPlugin);
        Check(f.Runners==1 && f.Plugins==1,"wrong base accepted");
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

    // Each Studio has a real directory layout but its three "binaries" are
    // tiny strings. No production key, download function or process is used.
    private sealed class Studio
    {
        private const string Base = "https://github.com/jthmz/Vice-Visor/releases/";
        private static readonly string[] Names = {
            "studio-vodka.exe", "studio-ViceVisor.asi", "studio-modmee_core.dll"
        };
        internal readonly string Home, OptIn, Engine, Receipt, ParentPause, Pause;
        internal readonly string[] Paths;
        internal readonly byte[][] Initial = {
            OldRunner, OldPlugin, Encoding.ASCII.GetBytes("previous editor")
        };
        private readonly string[] guards;
        private string prefix;
        internal byte[][] Assets;
        internal byte[] Descriptor;
        internal int Checks, Downloads, Probes;
        internal bool Playing, FailProbe, StartDuringProbe;
        internal Action AfterDownload;

        internal Studio()
        {
            string root = Path.Combine(AppDomain.CurrentDomain.BaseDirectory,
                Guid.NewGuid().ToString("N"), "ViceVisor");
            Home = Path.Combine(root, "studio");
            Paths = new[] {
                Path.Combine(Home, "vodka.exe"),
                Path.Combine(Home, "mods", "ViceVisor.asi"),
                Path.Combine(Home, "plugins", "modmee_core", "modmee_core.dll")
            };
            for (int i = 0; i < Paths.Length; i++) {
                Directory.CreateDirectory(Path.GetDirectoryName(Paths[i]));
                File.WriteAllBytes(Paths[i], Initial[i]);
            }
            guards = new[] {
                Path.Combine(root, "vodka.exe"), Path.Combine(root, "mods", "ViceVisor.asi"),
                Path.Combine(root, "installed.json"), Path.Combine(root, Updates.LauncherFile),
                Path.Combine(Home, "settings.ini"), Path.Combine(Home, "mods", "other.asi"),
                Path.Combine(Home, "plugins", "modmee_core", "settings.ini")
            };
            foreach (string path in guards) {
                Directory.CreateDirectory(Path.GetDirectoryName(path));
                File.WriteAllText(path, "untouched " + path);
            }
            OptIn = Path.Combine(Home, "updates-on.txt");
            Engine = Path.Combine(Home, "engine-version.txt");
            Receipt = Path.Combine(Home, "studio-installed.json");
            Pause = Path.Combine(Home, "updates-off");
            ParentPause = Path.Combine(root, "updates-off");
            File.WriteAllLines(OptIn, new[] { "0.3.2", Digest(Initial[0]), Digest(Initial[1]),
                Digest(Initial[2]) }, Encoding.ASCII);
            File.WriteAllLines(Engine, new[] { "0.7.3", Digest(Initial[0]), Digest(Initial[1]) },
                Encoding.ASCII);
            Publish();
        }

        internal void Publish(string version = "0.3.3", string channel = "vice-life-studio",
            string engine = "0.7.3", bool badSignature = false, long? editorLength = null)
        {
            Assets = Names.Select(n => Encoding.ASCII.GetBytes(n + " " + version)).ToArray();
            prefix = Base + "download/vice-visor-v" + version + "/";
            byte[] body = Encoding.UTF8.GetBytes(Json.Serialize(new {
                schema = 1, channel = channel, version = version, commit = new string('e', 40),
                engine = engine, runnerBytes = Assets[0].LongLength, runnerSha256 = Digest(Assets[0]),
                pluginBytes = Assets[1].LongLength, pluginSha256 = Digest(Assets[1]),
                editorBytes = editorLength ?? Assets[2].LongLength, editorSha256 = Digest(Assets[2])
            }));
            byte[] sig = key.SignData(body, CryptoConfig.MapNameToOID("SHA256"));
            if (badSignature) sig[0] ^= 1;
            Descriptor = Encoding.UTF8.GetBytes(Json.Serialize(new {
                payload = Convert.ToBase64String(body), signature = Convert.ToBase64String(sig)
            }));
        }

        private byte[] Fetch(string url, long limit)
        {
            if (url == Base + "latest/download/studio.json") {
                Check(limit == 16384, "Unbounded Studio descriptor request");
                Checks++;
                return Descriptor == null ? null : (byte[])Descriptor.Clone();
            }
            for (int i = 0; i < Names.Length; i++) {
                if (url != prefix + Names[i]) continue;
                Check(limit == Assets[i].LongLength, "Wrong Studio asset size limit");
                Downloads++;
                if (AfterDownload != null && Downloads % 3 == 0) AfterDownload();
                return (byte[])Assets[i].Clone();
            }
            throw new Exception("Unexpected Studio request " + url);
        }

        private bool Probe()
        {
            Probes++;
            for (int i = 0; i < Paths.Length; i++) {
                Same(Paths[i], Assets[i]);
                // A valid trio must remain protected for the entire probe.
                Reject<IOException>(() => {
                    using (File.Open(Paths[i], FileMode.Open, FileAccess.Write, FileShare.ReadWrite)) { }
                });
            }
            if (StartDuringProbe) Playing = true;
            return !FailProbe;
        }

        internal Updates Open(string path = null)
        {
            return new Updates(path ?? Home, path ?? Home, Fetch, () => Playing, Probe, key.ToXmlString(false));
        }

        internal void Verify(byte[][] files, byte[] receipt)
        {
            for (int i = 0; i < Paths.Length; i++) Same(Paths[i], files[i]);
            foreach (string path in guards)
                Check(File.ReadAllText(path) == "untouched " + path, "Studio changed " + path);
            if (receipt == null) Check(!File.Exists(Receipt), "Unexpected Studio receipt");
            else Same(Receipt, receipt);
            string[] engine = File.ReadAllLines(Engine);
            Check(engine.Length == 3 && engine[0] == "0.7.3" &&
                engine[1].ToLowerInvariant() == Digest(files[0]) &&
                engine[2].ToLowerInvariant() == Digest(files[1]), "Mismatched Studio engine marker");
            Check(!Open().StudioInterrupted && !Open().Interrupted, "Unfinished Studio transaction");
            Check(!File.Exists(Path.Combine(Home, "installed.json")), "Studio wrote a stable receipt");
        }

        internal void Install()
        {
            int checks = Checks, downloads = Downloads, probes = Probes;
            Check(Open().RefreshStudio().Contains("Installed"), "Studio installation failed");
            Verify(Assets, Descriptor);
            Check(Checks == checks + 1 && Downloads == downloads + 3 && Probes == probes + 1,
                "Expected one Studio descriptor, three assets and a matched-set probe");
        }
    }

    private static void StudioUpgrade()
    {
        var s = new Studio();
        byte[] optIn = File.ReadAllBytes(s.OptIn);
        s.Descriptor = null;
        Check(s.Open().RefreshStudio().Contains("No Studio release"), "Missing Studio feed");
        foreach (string version in new[] { "0.3.1", "0.3.2" }) {
            s.Publish(version);
            s.Open().RefreshStudio();
        }
        Check(s.Checks == 3 && s.Downloads + s.Probes == 0, "Studio ignored the opt-in floor");
        s.Publish();
        string status = s.Open().CheckStudio();
        Check(status.Contains("Available") && status.Contains("0.3.3"), "Studio check missed upgrade");
        Check(s.Checks == 4 && s.Downloads + s.Probes == 0, "Studio check performed an install");
        s.Verify(s.Initial, null);
        s.Install();
        Same(s.OptIn, optIn);
        byte[][] files = s.Assets;
        byte[] receipt = s.Descriptor;
        Check(s.Open().RefreshStudio().Contains("Current"), "Studio ignored the signed receipt");
        s.Publish("0.3.2");
        s.Open().RefreshStudio();
        Check(s.Downloads == 3 && s.Probes == 1, "Studio reinstalled or downgraded");
        s.Verify(files, receipt);
        s.Publish("0.3.4");
        s.Install();
        Same(s.OptIn, optIn);
    }

    private static void StudioOptInAndPause()
    {
        var s = new Studio();
        byte[] baseline = File.ReadAllBytes(s.OptIn);
        File.Delete(s.OptIn);
        s.Open().CheckStudio();
        s.Open().RefreshStudio();
        Check(s.Checks + s.Downloads + s.Probes == 0, "Studio fetched without opt-in");
        File.WriteAllBytes(s.OptIn, baseline);
        foreach (string path in new[] { s.Pause, s.ParentPause }) {
            File.WriteAllText(path, "");
            Check(s.Open().CheckStudio().Contains("paused") && s.Open().RefreshStudio().Contains("paused"),
                "Studio ignored " + path);
            File.Delete(path);
        }
        s.Playing = true;
        Reject<InvalidOperationException>(() => s.Open().RefreshStudio());
        Check(s.Checks + s.Downloads + s.Probes == 0, "Studio fetched while paused or playing");
        s.Verify(s.Initial, null);
        s.Playing = false;
        s.Install();
        File.Delete(s.OptIn);
        s.Open().RefreshStudio();
        Check(s.Checks == 1, "Signed receipt overrode withdrawn opt-in");
        s.Verify(s.Assets, s.Descriptor);
    }

    private static void StudioEnrollment()
    {
        var s = new Studio();
        File.Delete(s.OptIn);
        s.Playing = true;
        Reject<InvalidOperationException>(() => s.Open().SetStudioUpdates(true));
        s.Playing = false;
        byte[] engine = File.ReadAllBytes(s.Engine);
        File.WriteAllText(s.Engine, "0.7.3\n"+Digest(OldPlugin)+"\n"+Digest(OldRunner));
        Reject<InvalidDataException>(() => s.Open().SetStudioUpdates(true));
        Check(!File.Exists(s.OptIn), "Enrolled an invalid Studio");
        File.WriteAllBytes(s.Engine, engine);
        s.Open().SetStudioUpdates(true);
        byte[] baseline = File.ReadAllBytes(s.OptIn);
        var lines = File.ReadAllLines(s.OptIn);
        Check(lines.Length == 4 && lines[0] == "0.3.1", "Wrong Studio enrollment floor");
        for(int i=0;i<3;i++)
            Check(lines[i+1].ToLowerInvariant() == Digest(s.Initial[i]), "Missing Studio enrollment hash");
        s.Open().SetStudioUpdates(false);
        Check(new FileInfo(s.Pause).Length == 0, "Studio pause marker");
        File.WriteAllText(s.Paths[2], "changed");
        Reject<InvalidDataException>(() => s.Open().SetStudioUpdates(true));
        Check(File.Exists(s.Pause), "Resumed an edited Studio");
        File.WriteAllBytes(s.Paths[2], s.Initial[2]);
        File.WriteAllText(s.Pause, "custom pause");
        s.Open().SetStudioUpdates(false);
        Reject<InvalidDataException>(() => s.Open().SetStudioUpdates(true));
        Check(File.ReadAllText(s.Pause) == "custom pause", "Deleted a custom pause file");
        File.WriteAllBytes(s.Pause, new byte[0]);
        File.WriteAllText(s.ParentPause, "dashboard");
        Check(s.Open().SetStudioUpdates(true).Contains("paused"), "Ignored launcher pause");
        Check(File.ReadAllText(s.ParentPause) == "dashboard", "Changed launcher pause");
        File.Delete(s.ParentPause);
        Check(!File.Exists(s.Pause), "Did not clear the local pause");
        Same(s.OptIn, baseline);
        s.Verify(s.Initial, null);
        Check(s.Checks+s.Downloads+s.Probes == 0, "Studio enrollment used the network or ran a probe");
        s.Install();
        s.Open().SetStudioUpdates(false);
        s.Open().SetStudioUpdates(true);
        Same(s.OptIn, baseline);
        File.Delete(s.OptIn);
        Reject<InvalidDataException>(() => s.Open().SetStudioUpdates(true));
        Check(!File.Exists(s.OptIn), "Rebased a signed Studio");
        s.Verify(s.Assets, s.Descriptor);
    }

    private static void StudioTrust()
    {
        var s = new Studio();
        var game = new Fixture();
        // Both descriptors have valid signatures from the same publisher.
        // A runner and plugin in a Studio descriptor must not authorize a
        // partial installation in the stable channel, or vice versa.
        Reject<InvalidDataException>(() => game.Open().RefreshStudio());
        Check(game.Manifests == 0, "Studio used the stable installation folder");
        Reject<InvalidDataException>(() => s.Open(Path.Combine(s.Home, "..", "studio")).RefreshStudio());
        Check(s.Checks == 0, "Studio accepted an aliased installation folder");
        game.SupplyDescriptor(s.Descriptor);
        game.Reject<InvalidDataException>();
        Check(game.Manifests == 1 && game.Runners + game.Plugins + game.Probes == 0,
            "Stable accepted a Studio descriptor");
        game.Verify(OldRunner, OldPlugin);
        game.Publish("0.3.3");
        s.Descriptor = game.NewGameDescriptor();
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        s.Publish(channel: "stable");
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        s.Publish(engine: "0.7.4");
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        s.Publish(editorLength: 33554433);
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        s.Publish(badSignature: true);
        Reject<InvalidDataException>(() => s.Open().CheckStudio());
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        Check(s.Checks == 6 && s.Downloads + s.Probes == 0, "Untrusted Studio feed reached assets");
        s.Verify(s.Initial, null);
        for (int i = 0; i < s.Assets.Length; i++) {
            s.Publish();
            s.Assets[i][0] ^= 1;
            int before = s.Downloads;
            Reject<InvalidDataException>(() => s.Open().RefreshStudio());
            Check(s.Downloads > before && s.Probes == 0, "No Studio asset verification");
            s.Verify(s.Initial, null);
        }
    }

    private static void StudioLocalChanges()
    {
        var s = new Studio();
        byte[] local = Encoding.ASCII.GetBytes("user-edited Studio file");
        byte[] engine = File.ReadAllBytes(s.Engine);
        File.WriteAllLines(s.Engine, new[] { "0.7.4", Digest(s.Initial[0]), Digest(s.Initial[1]) });
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        File.WriteAllBytes(s.Engine, engine);
        byte[] baseline = File.ReadAllBytes(s.OptIn);
        File.WriteAllLines(s.OptIn, new[] {
            "0.3.2", Digest(s.Initial[0]), Digest(s.Initial[1]), Digest(local)
        });
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        File.WriteAllBytes(s.OptIn, baseline);
        for (int pass = 0; pass < 2; pass++) {
            byte[][] installed = pass == 0 ? s.Initial : s.Assets;
            byte[] receipt = pass == 0 ? null : s.Descriptor;
            s.Publish(pass == 0 ? "0.3.3" : "0.3.4");
            for (int i = 0; i < s.Paths.Length; i++) {
                File.WriteAllBytes(s.Paths[i], local);
                Reject<InvalidDataException>(() => s.Open().RefreshStudio());
                Same(s.Paths[i], local);
                File.WriteAllBytes(s.Paths[i], installed[i]);
                s.Verify(installed, receipt);
            }
            Check(s.Downloads == 3 * pass && s.Probes == pass, "Studio downloaded over local edits");
            if (pass == 0) s.Install();
        }
        s.Publish(badSignature: true);
        File.WriteAllBytes(s.Receipt, s.Descriptor);
        s.Publish("0.3.4");
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        Check(s.Downloads == 3 && s.Probes == 1, "Studio trusted a damaged local receipt");
    }

    private static void StudioDuringDownload()
    {
        var s = new Studio();
        s.AfterDownload = () => s.Playing = true;
        Reject<InvalidOperationException>(() => s.Open().RefreshStudio());
        Check(s.Downloads == 3 && s.Probes == 0, "Studio ignored game starting during download");
        s.Verify(s.Initial, null);
        s.Playing = false;
        s.AfterDownload = () => File.WriteAllText(s.ParentPause, "");
        Check(s.Open().RefreshStudio().Contains("paused") && s.Downloads == 6 && s.Probes == 0,
            "Studio ignored a pause during download");
        s.Verify(s.Initial, null);
        File.Delete(s.ParentPause);
        byte[] edit = Encoding.ASCII.GetBytes("custom editor during download");
        s.AfterDownload = () => File.WriteAllBytes(s.Paths[2], edit);
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        Check(s.Downloads == 9 && s.Probes == 0, "Studio missed a concurrent editor change");
        s.Verify(new[] { s.Initial[0], s.Initial[1], edit }, null);
    }

    private static void StudioRollback()
    {
        var s = new Studio { FailProbe = true };
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        Check(s.Probes == 1, "Studio rollback did not reach the matched-set probe");
        s.Verify(s.Initial, null);
        s.FailProbe = false;
        s.Install();
        byte[][] first = s.Assets;
        byte[] receipt = s.Descriptor;
        s.Publish("0.3.4");
        using (File.Open(s.Paths[2], FileMode.Open, FileAccess.Read, FileShare.Read))
            Reject<IOException>(() => s.Open().RefreshStudio());
        Check(s.Probes == 2, "Studio probed a partial update");
        s.Verify(first, receipt);
        s.FailProbe = true;
        Reject<InvalidDataException>(() => s.Open().RefreshStudio());
        Check(s.Probes == 3, "Studio did not probe the second signed update");
        s.Verify(first, receipt);
        s.FailProbe = false;
        s.Install();
    }

    private static void StudioRecovery()
    {
        var s = new Studio();
        s.Install();
        byte[][] first = s.Assets;
        byte[] receipt = s.Descriptor;
        s.Publish("0.3.4");
        // Simulate losing the ability to roll back between the failed probe
        // and the first restore. A fresh process must recover before refresh.
        s.FailProbe = s.StartDuringProbe = true;
        Reject<InvalidOperationException>(() => s.Open().RefreshStudio());
        Check(s.Open().StudioInterrupted && !s.Open().Interrupted, "Missing Studio journal");
        Reject<InvalidOperationException>(() => s.Open().RecoverStudio());
        for (int i = 0; i < s.Paths.Length; i++) Same(s.Paths[i], s.Assets[i]);
        s.Playing = false;
        File.WriteAllText(s.ParentPause, "");
        Reject<InvalidOperationException>(() => s.Open().SetStudioUpdates(true));
        Reject<InvalidOperationException>(() => s.Open().SetStudioUpdates(false));
        s.Open().CheckStudio();
        Check(s.Open().StudioInterrupted, "Read-only check changed recovery state");
        // The editor reverted independently. Recovery must recognize either
        // version of each file and restore the old signed receipt.
        File.WriteAllBytes(s.Paths[2], first[2]);
        s.Open().RefreshStudio();
        s.Verify(first, receipt);
        Check(s.Checks == 2 && s.Downloads == 6 && s.Probes == 2, "Recovery needed the network");
        File.Delete(s.ParentPause);
        s.FailProbe = s.StartDuringProbe = false;
        s.Install();
    }

    private static void StudioRecoveryIntegrity()
    {
        var s = new Studio { FailProbe = true, StartDuringProbe = true };
        Reject<InvalidOperationException>(() => s.Open().RefreshStudio());
        s.Playing = false;
        string saved = Path.Combine(s.Home, "studio-previous", "modmee_core.dll");
        byte[] changed = Encoding.ASCII.GetBytes("not part of this update");
        foreach (string path in new[] { saved, s.Paths[2] }) {
            byte[] original = File.ReadAllBytes(path);
            File.WriteAllBytes(path, changed);
            Reject<InvalidDataException>(() => s.Open().RecoverStudio());
            Check(s.Open().StudioInterrupted, "Unsafe recovery cleared the Studio journal");
            Same(path, changed);
            // Validate the entire recovery set before replacing even the first file.
            Same(s.Paths[0], s.Assets[0]);
            Same(s.Paths[1], s.Assets[1]);
            File.WriteAllBytes(path, original);
        }
        s.Open().RecoverStudio();
        s.Verify(s.Initial, null);
        Check(s.Checks == 1 && s.Downloads == 3 && s.Probes == 1, "Recovery reached the network");
    }

    private static int Main()
    {
        try {
            var csp = new CspParameters(24) {
                Flags = CspProviderFlags.CreateEphemeralKey | CspProviderFlags.NoPrompt
            };
            using (key = new RSACryptoServiceProvider(3072, csp)) {
                key.PersistKeyInCsp = false;
                Action[] tests = { ReadOnlyCheck, InstallAndRollback, SignedEngine, SignatureChecks, DownloadChecks,
                    Downgrade, ProbeFailure, FileInUse, OfflineAndRunning, LocalChanges, StagedInstall,
                    LocalStoryUpgrade, LocalStoryProtection,
                    RecoverInterruptedPair, DamagedRollback, LauncherUpgrade, LauncherTrust,
                    LauncherVersions, LauncherCorruptStage, LauncherProbeFailure,
                    StudioUpgrade, StudioOptInAndPause, StudioEnrollment, StudioTrust, StudioLocalChanges,
                    StudioDuringDownload, StudioRollback, StudioRecovery, StudioRecoveryIntegrity };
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
