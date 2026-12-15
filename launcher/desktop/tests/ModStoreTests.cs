// Offline end-to-end tests. No real runner, game, saves or native libraries.
using System;
using System.IO;
using System.Text;
using System.Web.Script.Serialization;

namespace ViceVisorMods
{
    internal static class ModStoreTests
    {
        private static readonly byte[] Current = Encoding.ASCII.GetBytes("synthetic current plugin");
        private static readonly byte[] Older = Encoding.ASCII.GetBytes("synthetic previous plugin");
        private const string Existing = "; Mandy Love\nmod=on\nlucia=mandy\nlucia_look=6\nlucia_was_swapped=yes\n";
        private const string Slot = @"saves\profile\slot";
        private static int checks;

        private static void Check(bool value, string message)
        {
            checks++;
            if (!value) throw new Exception("ModStore test failed: " + message);
        }

        private static void Refused(Action operation, string reason)
        {
            checks++;
            try { operation(); }
            catch (IOException) { return; }
            catch (InvalidDataException) { return; }
            catch (UnauthorizedAccessException) { return; }
            throw new Exception("Expected refusal: " + reason);
        }

        internal sealed class Fixture
        {
            internal readonly ModStore Store;
            internal readonly string Local;
            internal readonly string Config, Game, Plugin, Ini, Save, Marker;
            internal readonly string MutexName = @"Local\ViceVisor.Tests." + Guid.NewGuid().ToString("N");
            internal bool Playing;
            internal int Requests;
            internal Func<byte[]> Fetch = () => Current;

            internal Fixture(string root, bool preview = true)
            {
                string dir = Local = Path.Combine(root, Guid.NewGuid().ToString("N").Substring(0, 10));
                Config = Path.Combine(dir, @"AmericasLauncher\config.json");
                Directory.CreateDirectory(Path.GetDirectoryName(Config));
                Game = Path.Combine(dir, "game_scarlett_master.exe");
                Marker = Path.Combine(dir, @"ViceVisor\runtime\vice-visor-local.txt");
                if (preview)
                {
                    Directory.CreateDirectory(Path.GetDirectoryName(Marker));
                    File.WriteAllText(Marker, "");
                }
                File.WriteAllText(Config, new JavaScriptSerializer().Serialize(new {
                    GameFolder = dir, GameExe = preview ? Path.GetFileName(Game) : Game
                }));
                File.WriteAllBytes(Game, Header());
                Store = new ModStore(dir, () => Playing, () => { Requests++; return Fetch(); },
                    ModStore.Hash(Current), ModStore.Hash(Older), MutexName);
                Check(Store.Runner == (preview ? Path.GetDirectoryName(Marker) :
                    Path.Combine(dir, @"AmericasLauncher\sources\vodka\target\release")), "runner selection");
                Directory.CreateDirectory(Store.Mods);
                File.WriteAllText(Path.Combine(Store.Runner, "vodka.exe"), "");
                File.WriteAllText(Path.Combine(Store.Mods, "ViceHook.dll"), "");
                File.WriteAllText(Path.Combine(Store.Mods, "ViceVisor.asi"), "");
                Plugin = Path.Combine(Store.Mods, "mandy-love.asi");
                Ini = Path.Combine(Store.Mods, "protagonist-swap.ini");
                Save = Path.Combine(Store.Saves, @"profile\slot");
            }

            // Minimal synthetic PE header with just the build identifiers Mandy checks.
            internal static byte[] Header()
            {
                byte[] data = new byte[256];
                using (var writer = new BinaryWriter(new MemoryStream(data)))
                {
                    writer.Write((ushort)0x5A4D);
                    writer.BaseStream.Position = 0x3C;
                    writer.Write(128);
                    writer.BaseStream.Position = 128;
                    writer.Write(0x4550);
                    writer.Write((ushort)0x8664);
                    writer.BaseStream.Position = 136;
                    writer.Write(0x6AF783D4);
                    writer.BaseStream.Position = 208;
                    writer.Write(0x0B06D000);
                }
                return data;
            }

            internal void AddSave()
            {
                Directory.CreateDirectory(Path.GetDirectoryName(Save));
                File.WriteAllText(Save, "original save");
            }

            internal string AddAmericasMod()
            {
                string path = Path.Combine(Local, @"AmericasLauncher\sources\vodka\target\release");
                string mods = Directory.CreateDirectory(Path.Combine(path, "mods")).FullName;
                File.WriteAllText(Path.Combine(path, "vodka.exe"), "");
                File.WriteAllText(Path.Combine(mods, "ViceHook.dll"), "");
                File.WriteAllText(Path.Combine(mods, "ViceVisor.asi"), "");
                File.WriteAllBytes(Path.Combine(mods, "mandy-love.asi"), Current);
                File.WriteAllText(Path.Combine(mods, "protagonist-swap.ini"), Existing);
                return mods;
            }

            internal string Apply(Change action, SwapSettings draft = null)
            {
                Snapshot before = Store.Scan();
                Check(before.Can(action), "cannot " + action + " " + before.Problem);
                string backup = Store.Apply(before, action, draft ?? before.Settings, message => { });
                Check(Directory.Exists(backup) && Path.GetDirectoryName(backup) == Store.Backups,
                    "missing completed backup after " + action);
                NoStagingFiles();
                return backup;
            }

            internal void NoStagingFiles()
            {
                Check(Directory.GetFiles(Store.Mods, ".vv-*").Length == 0, "staging debris in mods");
            }

            internal void Blocked(string why)
            {
                Snapshot scan = Store.Scan();
                Check(scan.Problem != null && !scan.Ready, why);
                foreach (Change action in Enum.GetValues(typeof(Change)))
                    Check(!scan.Can(action), why + " must block " + action);
            }
        }

        private static void Lifecycle(string root)
        {
            var f = new Fixture(root);
            f.AddSave();
            Snapshot first = f.Store.Scan();
            Check(first.Compatible && first.Can(Change.Install) && !first.Installed && !first.Active &&
                !first.Can(Change.Update) && !first.Can(Change.Remove) && f.Requests == 0, "local scan");
            string installed = f.Apply(Change.Install);
            Check(File.ReadAllText(Path.Combine(installed, Slot)) == "original save", "pre-install save");
            Check(Directory.GetFiles(Path.Combine(installed, "mods")).Length == 0, "invented prior mod files");
            Snapshot current = f.Store.Scan();
            Check(current.Current && current.Active && current.Settings.ModOn && current.Settings.Wardrobe &&
                !current.Can(Change.Install) && !current.Can(Change.Update) && !current.Can(Change.Remove),
                "one click installs and enables Mandy");
            Refused(() => f.Store.Apply(current, Change.Remove, current.Settings, s => { }), "active removal");
            string original = File.ReadAllText(f.Ini);
            string edited = f.Apply(Change.Save, new SwapSettings {
                Enabled = true, Look = 8, Wardrobe = false, LuciaClothes = false, SwapPlaces = false
            });
            Check(edited != installed && File.ReadAllText(Path.Combine(edited, @"mods\protagonist-swap.ini"))
                == original, "save preserves old INI in a distinct backup");
            var after = f.Store.Scan();
            Check(after.Active && after.Settings.Look == 8 && !after.Settings.Wardrobe &&
                !after.Settings.SwapPlaces, "outfit and toggles saved");
            f.Apply(Change.Save, new SwapSettings { Enabled = false, Look = 8 });
            var off = f.Store.Scan();
            Check(!off.Active && !off.Settings.ModOn && off.Can(Change.Remove), "restore Lucia");
            string disabled = File.ReadAllText(f.Ini);
            string removed = f.Apply(Change.Remove);
            Check(File.ReadAllText(Path.Combine(removed, @"mods\protagonist-swap.ini")) == disabled &&
                ModStore.Hash(File.ReadAllBytes(Path.Combine(removed, @"mods\mandy-love.asi"))) ==
                ModStore.Hash(Current), "pre-removal backup");
            Check(!File.Exists(f.Plugin) && !File.Exists(f.Ini) && f.Store.Scan().Can(Change.Install) &&
                File.ReadAllText(f.Save) == "original save" && f.Requests == 1, "clean removal, saves intact");
        }

        private static void Maintenance(string root)
        {
            var f = new Fixture(root, false);
            File.WriteAllBytes(f.Plugin, Older);
            File.WriteAllText(f.Ini, Existing);
            Snapshot old = f.Store.Scan();
            Check(old.Older && old.Can(Change.Update) && !old.Can(Change.Install), "known prior build");
            string backup = f.Apply(Change.Update);
            Check(ModStore.Hash(File.ReadAllBytes(Path.Combine(backup, @"mods\mandy-love.asi"))) ==
                ModStore.Hash(Older), "previous version backed up");
            Check(f.Store.Scan().Current && File.ReadAllText(f.Ini) == Existing, "update preserved settings");
            f.Apply(Change.Repair);
            Check(File.ReadAllText(f.Ini) == Existing, "repair changed existing settings");
            File.Delete(f.Plugin);
            Check(!f.Store.Scan().Can(Change.Install), "orphaned Mandy settings need repair");
            f.Apply(Change.Repair);
            Check(f.Store.Scan().Active && f.Store.Scan().Settings.WasSwapped &&
                File.ReadAllText(f.Ini) == Existing, "repair missing plugin preserved recovery flags");
            File.Delete(f.Ini);
            Check(!f.Store.Scan().Active && !f.Store.Scan().Can(Change.Save), "missing settings");
            f.Apply(Change.Repair);
            Check(f.Store.Scan().Active && f.Requests == 4, "repair missing INI on stock runner");
        }

        private static void Compatibility(string root)
        {
            var f = new Fixture(root);
            foreach (int offset in new[] { 0, 60, 128, 132, 136, 208 })
            {
                byte[] header = Fixture.Header();
                header[offset] ^= 1;
                File.WriteAllBytes(f.Game, header);
                Check(!f.Store.Scan().Compatible, "wrong PE field " + offset);
                f.Blocked("unsupported game build");
            }
            File.WriteAllBytes(f.Game, new byte[8]);
            f.Blocked("truncated executable");
            File.Delete(f.Game);
            f.Blocked("missing game");
            File.WriteAllBytes(f.Game, Fixture.Header());
            File.Delete(f.Marker);
            f.Blocked("runtime changed after manager opened");
            File.WriteAllText(f.Marker, "");
            File.Delete(Path.Combine(f.Store.Mods, "ViceHook.dll"));
            f.Blocked("incomplete Vice Visor setup");
            var missing = new Fixture(root);
            File.Delete(missing.Config);
            missing.Blocked("missing launcher configuration");
            Check(f.Requests == 0 && missing.Requests == 0, "incompatible scans must stay offline");
        }

        private static void Conflicts(string root)
        {
            var f = new Fixture(root);
            string wardrobe=Path.Combine(f.Store.Runner,"vice-visor-wardrobe.txt");
            File.WriteAllText(wardrobe,"regular-v1");
            f.Blocked("Mandy Love alongside the full story wardrobe");
            File.Delete(wardrobe);
            Environment.SetEnvironmentVariable("LARP_NO_MODS", " 1 ");
            f.Blocked("native mods disabled");
            Environment.SetEnvironmentVariable("LARP_NO_MODS", null);
            Environment.SetEnvironmentVariable("LARP_MODS_DIR", f.Store.Mods + "\\");
            Check(f.Store.Scan().Can(Change.Install), "extra folder aliases primary");
            Environment.SetEnvironmentVariable("LARP_MODS_DIR", "extra");
            f.Blocked("missing extra mods folder");
            string extra = Directory.CreateDirectory(Path.Combine(f.Store.Runner, "extra")).FullName;
            File.WriteAllBytes(Path.Combine(extra, "mandy-love.asi"), Current);
            f.Blocked("duplicate in relative extra mods folder");
            Environment.SetEnvironmentVariable("LARP_MODS_DIR", null);
            foreach (string name in new[] { "mandy-love.asi.disabled", "Protagonist_Swap.asi", "The Vicky Mod.dll" })
            {
                string path = Path.Combine(f.Store.Mods, name);
                File.WriteAllText(path, "custom");
                f.Blocked(name);
                File.Delete(path);
            }
            File.WriteAllText(f.Ini, "lucia=lucia\n");
            f.Blocked("unrelated swap config");
            File.WriteAllText(f.Ini, "; Mandy is not in use\nlucia=lucia\n");
            f.Blocked("unrelated swap config mentioning Mandy");
            File.WriteAllText(f.Plugin, "unrecognized");
            File.WriteAllText(f.Ini, Existing);
            f.Blocked("unknown plugin");
            Refused(() => f.Store.Apply(f.Store.Scan(), Change.Repair, new SwapSettings(), s => { }),
                "unknown plugin replacement");
            Check(File.ReadAllText(f.Plugin) == "unrecognized" && f.Requests == 0, "unrecognized file preserved");
            File.WriteAllBytes(f.Plugin, Current);
            File.WriteAllText(f.Ini, "lucia=other\n");
            f.Blocked("incompatible settings");
            Check(!f.Store.Scan().Active, "invalid settings cannot claim Mandy is active");
        }

        private static void FailureCases(string root)
        {
            var f = new Fixture(root);
            f.Fetch = () => Older;
            Snapshot first = f.Store.Scan();
            Refused(() => f.Store.Apply(first, Change.Install, first.Settings, s => { }), "wrong digest");
            Check(!File.Exists(f.Plugin) && !File.Exists(f.Ini) && !Directory.Exists(f.Store.Backups),
                "rejected download changed files");
            f.Fetch = () => { throw new IOException("fixture transfer interrupted"); };
            Refused(() => f.Store.Apply(first, Change.Install, first.Settings, s => { }), "interrupted download");
            f.Fetch = () => Current;
            f.AddSave();
            using (File.Open(f.Save, FileMode.Open, FileAccess.ReadWrite, FileShare.None))
                Refused(() => f.Store.Apply(first, Change.Install, first.Settings, s => { }), "backup blocked");
            Check(!File.Exists(f.Plugin) && !File.Exists(f.Ini), "changes applied despite failed backup");
            f.Apply(Change.Install);
            f.Apply(Change.Save, new SwapSettings { Enabled = false });
            Snapshot off = f.Store.Scan();
            string original = File.ReadAllText(f.Ini);
            // The ASI is readable for backup but cannot be moved. The preceding INI move must roll back.
            using (File.OpenRead(f.Plugin))
                Refused(() => f.Store.Apply(off, Change.Remove, off.Settings, s => { }), "locked plugin");
            Check(File.ReadAllText(f.Ini) == original && f.Store.Scan().Can(Change.Remove), "partial uninstall");
            f.NoStagingFiles();

            // Updating an older plugin without an INI writes a new INI first.
            // If the plugin cannot be replaced, remove only that newly created INI.
            var old = new Fixture(root);
            File.WriteAllBytes(old.Plugin, Older);
            Snapshot prior = old.Store.Scan();
            using (File.OpenRead(old.Plugin))
                Refused(() => old.Store.Apply(prior, Change.Update, prior.Settings, s => { }), "locked old plugin");
            Check(!File.Exists(old.Ini) && old.Store.Scan().Older, "partial update");
            old.NoStagingFiles();
        }

        private static void Races(string root)
        {
            var f = new Fixture(root);
            Snapshot first = f.Store.Scan();
            using (new System.Threading.Mutex(false, f.MutexName))
                Refused(() => f.Store.Apply(first, Change.Install, first.Settings, s => { }), "launcher lock");
            f.Playing = true;
            Check(!f.Store.Scan().Can(Change.Install), "busy game");
            Refused(() => f.Store.Apply(first, Change.Install, first.Settings, s => { }), "game opened");
            Check(f.Requests == 0, "started download during gameplay");
            f.Playing = false;
            f.Fetch = () => { f.Playing = true; return Current; };
            Refused(() => f.Store.Apply(first, Change.Install, first.Settings, s => { }), "game opened during download");
            Check(!File.Exists(f.Plugin) && !File.Exists(f.Ini), "changed files while playing");
            f.Playing = false;
            f.Fetch = () => { File.WriteAllBytes(f.Plugin, Older); return Current; };
            Refused(() => f.Store.Apply(first, Change.Install, first.Settings, s => { }), "concurrent installer");
            Check(f.Store.Scan().Older && !File.Exists(f.Ini), "overwrote concurrent install");
            File.WriteAllBytes(f.Plugin, Current);
            File.WriteAllText(f.Ini, Existing);
            Snapshot ready = f.Store.Scan();
            File.AppendAllText(f.Ini, "; external edit\n");
            Refused(() => f.Store.Apply(ready, Change.Save, ready.Settings, s => { }), "stale draft");
            Snapshot fresh = f.Store.Scan();
            f.Fetch = () => Current;
            Refused(() => f.Store.Apply(fresh, Change.Repair, fresh.Settings, message => {
                if (Directory.Exists(f.Store.Backups)) File.WriteAllBytes(f.Plugin, Older);
            }), "concurrent change after backup");
            Check(f.Store.Scan().Older && File.ReadAllText(f.Ini) == Existing + "; external edit\n",
                "lost external changes");
            f.NoStagingFiles();
        }

        private static void SeparateAmericas(string root)
        {
            var f = new Fixture(root);
            f.AddSave();
            string wardrobe = Path.Combine(f.Store.Runner,"vice-visor-wardrobe.txt");
            File.WriteAllText(wardrobe,"regular-v1");
            Check(f.Store.ExistingAmericas()==null,"no second install offered for an empty path");
            string mods = f.AddAmericasMod();
            string plugin = Path.Combine(mods,"mandy-love.asi");
            string ini = Path.Combine(mods,"protagonist-swap.ini");
            ModStore other = f.Store.ExistingAmericas();
            Check(other!=null && other.SeparateAmericas && other.Mods==mods && other.ExistingAmericas()==null,
                "separate fixed target");
            Check(!f.Store.Scan().Ready && other.Scan().Active && f.Requests==0,"private wardrobe remains isolated");
            Snapshot on = other.Scan();
            f.Playing=true;
            Refused(()=>other.Apply(on,Change.Save,new SwapSettings { Enabled=false },s=>{}),"running game");
            f.Playing=false;
            File.WriteAllBytes(plugin,new byte[]{0,1,2});
            Check(!other.Scan().Ready,"unknown secondary binary");
            File.WriteAllBytes(plugin,Current);
            File.Delete(ini);
            Check(!other.Scan().Ready,"missing secondary settings cannot enable the mod");
            File.WriteAllText(ini,Existing);
            File.Delete(f.Marker);
            Refused(()=>other.Apply(on,Change.Save,new SwapSettings { Enabled=false },s=>{}),"changed install selection");
            File.WriteAllText(f.Marker,"");
            Refused(()=>other.Apply(on,Change.Remove,on.Settings,s=>{}),"active secondary mod");
            other.Apply(on,Change.Save,new SwapSettings { Enabled=false },s=>{});
            Snapshot off=other.Scan();
            Check(off.Can(Change.Remove) && !off.Active,"secondary deactivation");
            string backup=other.Apply(off,Change.Remove,off.Settings,s=>{});
            Check(f.Store.ExistingAmericas()==null && !other.Scan().Can(Change.Install) &&
                !File.Exists(ini) && !File.Exists(plugin) && File.Exists(Path.Combine(backup,@"mods\mandy-love.asi")),
                "secondary removal preserves backup and never turns into install");
            Check(f.Requests==0 && File.ReadAllText(f.Save)=="original save" && File.ReadAllText(wardrobe)=="regular-v1" &&
                !File.Exists(f.Ini) && !File.Exists(f.Plugin),"no changes to private runtime or saves");
        }

        internal static void Run()
        {
            checks = 0;
            string root = Directory.CreateDirectory(Path.Combine(Path.GetTempPath(), "vv-" + Guid.NewGuid().ToString("N"))).FullName;
            string disabled = Environment.GetEnvironmentVariable("LARP_NO_MODS");
            string extra = Environment.GetEnvironmentVariable("LARP_MODS_DIR");
            try
            {
                Environment.SetEnvironmentVariable("LARP_NO_MODS", null);
                Environment.SetEnvironmentVariable("LARP_MODS_DIR", null);
                Lifecycle(root);
                Maintenance(root);
                SeparateAmericas(root);
                Compatibility(root);
                Conflicts(root);
                FailureCases(root);
                Races(root);
                Console.WriteLine("ModStore passed {0} offline checks.", checks);
            }
            finally
            {
                Environment.SetEnvironmentVariable("LARP_NO_MODS", disabled);
                Environment.SetEnvironmentVariable("LARP_MODS_DIR", extra);
                Directory.Delete(root, true);
            }
        }

    }
}
