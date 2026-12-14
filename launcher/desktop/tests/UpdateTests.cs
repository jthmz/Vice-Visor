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
                    RecoverInterruptedPair, DamagedRollback };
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
