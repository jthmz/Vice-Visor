// Offline end-to-end tests. No real runner, game, saves or native libraries.
using System;
using System.Collections.Generic;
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
            internal ModStore Store;
            internal MandyPlay Profiles;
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

            internal void AddWardrobe()
            {
                AddSave();
                string runtime=Store.Runner;
                byte[] sample=Encoding.ASCII.GetBytes("fixture editor");
                string pin=ModStore.Hash(sample);
                var editor=new Dictionary<string,string> {
                    { "xinput1_4.dll",pin }, { "vise_core.dll",pin },
                    { "vise.ini",pin }, { @"plugins\modmee.asi",pin }
                };
                var catalog=new[] {
                    new RuntimeFiles.Package("Test","fixture",false,null,null,
                        new RuntimeFiles.Member("SDL3.dll",pin),new RuntimeFiles.Member("dlss/a.dll",pin)),
                    new RuntimeFiles.Package("Optional","fixture",true,null,null,
                        new RuntimeFiles.Member("optional/b.dll",pin))
                };
                Profiles=new MandyPlay(ModStore.Hash(Current),pin,catalog,editor);
                foreach (string file in new[]{"vodka.exe",@"mods\ViceVisor.asi",@"mods\ViceHook.dll","bindings.ini",
                    "xinput1_4.dll","vise_core.dll","vise.ini",@"plugins\modmee.asi",@"plugins\modmee_core\modmee_core.dll",
                    "SDL3.dll",@"dlss\a.dll",@"shader-replace\123456789abcdeff.compute.dxil"}) {
                    string path=Path.Combine(runtime,file);
                    Directory.CreateDirectory(Path.GetDirectoryName(path));
                    File.WriteAllBytes(path,sample);
                }
                File.WriteAllLines(Path.Combine(runtime,"vice-visor-wardrobe.txt"),new[]{"regular-v1",pin});
                File.WriteAllText(Path.Combine(Path.GetDirectoryName(Store.Saves),"settings.ini"),"player settings");
                Store=new ModStore(Local,()=>Playing,()=>{ Requests++; return Fetch(); },
                    ModStore.Hash(Current),ModStore.Hash(Older),MutexName,false,Profiles);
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

        private static void PrivateGameConfig(string root)
        {
            var f = new Fixture(root);
            var json = new JavaScriptSerializer();
            string americas = File.ReadAllText(f.Config);
            string own = Path.Combine(f.Store.Home, "game.json");
            string folder = Directory.CreateDirectory(Path.Combine(f.Local, "Game files")).FullName;
            string game = Path.Combine(folder, Path.GetFileName(f.Game));
            File.WriteAllBytes(game, Fixture.Header());
            string settings = json.Serialize(new { GameExe = game });
            Check(ModStore.GameConfigPath(f.Local, true) == f.Config && f.Store.Scan().Ready,
                "marked runtime without game.json still accepts relative Americas paths");
            File.WriteAllText(own, settings);
            File.Delete(f.Config);
            f.Store = new ModStore(f.Local, () => false, () => { f.Requests++; return Current; },
                ModStore.Hash(Current), ModStore.Hash(Older), f.MutexName);
            Check(ModStore.GameConfigPath(f.Local, true) == own && ModStore.GamePath(own) == game &&
                f.Store.Scan().Ready && !File.Exists(f.Config), "private setup works without Americas config");
            Check(f.Store.Saves == Path.Combine(f.Local, @"larp\data\7952987A\saves"), "game path never redirects saves");
            File.WriteAllText(f.Config, americas);
            f.AddAmericasMod();
            File.WriteAllBytes(f.Game, new byte[8]);
            Check(f.Store.Scan().Ready && !f.Store.ExistingAmericas().Scan().Compatible,
                "private title takes precedence and separate Americas checks its own title");
            File.WriteAllBytes(f.Game, Fixture.Header());
            foreach (string bad in new[] {
                "{", "{}", json.Serialize(new { GameFolder = f.Local, GameExe = Path.GetFileName(f.Game) }),
                json.Serialize(new { GameExe = f.Game.Substring(2) }),
                json.Serialize(new { GameExe = Path.GetPathRoot(f.Game).Substring(0, 2) + Path.GetFileName(f.Game) }),
                json.Serialize(new { GameExe = Path.Combine(folder, "other.exe") }),
                json.Serialize(new { GameExe = Path.Combine(folder, "missing", Path.GetFileName(f.Game)) })
            }) {
                File.WriteAllText(own, bad);
                f.Blocked("invalid private path cannot fall back to valid Americas settings");
                Check(File.ReadAllText(own) == bad, "invalid private config is read-only");
            }
            Check(f.Store.ExistingAmericas().Scan().Active, "separate Americas ignores invalid private config");
            File.Delete(own);
            f.Blocked("removing a selected private config cannot redirect an open manager");
            Check(File.ReadAllText(f.Config) == americas && f.Requests == 0, "no external writes or downloads");

            var legacy = new Fixture(root, false);
            Directory.CreateDirectory(legacy.Store.Home);
            File.WriteAllText(Path.Combine(legacy.Store.Home, "game.json"), "{");
            Check(new ModStore(legacy.Local, () => false).Scan().Ready,
                "game.json without the private runtime marker is ignored");
        }

        private static void Conflicts(string root)
        {
            var f = new Fixture(root);
            string wardrobe=Path.Combine(f.Store.Runner,"vice-visor-wardrobe.txt");
            File.WriteAllText(wardrobe,"regular-v1");
            Snapshot reserved=f.Store.Scan();
            Check(reserved.WardrobeProtected && !reserved.CanSwitch && !reserved.Ready &&
                !String.IsNullOrEmpty(reserved.SwitchReason),"unregistered wardrobe remains read-only");
            foreach(Change action in Enum.GetValues(typeof(Change)))
                Check(!reserved.Can(action),"editor reservation must block "+action);
            File.WriteAllBytes(f.Plugin,Current);
            f.Blocked("Mandy Love alongside the full story wardrobe");
            File.Delete(f.Plugin);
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

        private static void PlayChoice(string root)
        {
            var f=new Fixture(root);
            f.AddWardrobe();
            string source=f.AddAmericasMod();
            string home=f.Store.Home, target=MandyPlay.Root(home), runner=f.Store.Runner;
            string profile=Path.Combine(target,@"data\7952987A");
            string saved=Path.Combine(profile,Slot);
            string mod=Path.Combine(target,@"mods\mandy-love.asi");
            string settings=Path.Combine(profile,"settings.ini");
            string editor=Path.Combine(runner,@"plugins\modmee_core\modmee_core.dll");
            File.WriteAllText(Path.Combine(runner,"local-only.ini"),"private");
            Snapshot first=f.Store.Scan();
            Check(first.CanSwitch && first.WardrobeProtected && !first.Ready && !first.MandyPrepared &&
                !first.MandyInPlay && !Directory.Exists(target),"no effects from a wardrobe scan");
            using(new System.Threading.Mutex(false,f.MutexName))
                Refused(()=>f.Store.SwitchPlay(first,true,s=>{}),"launch lock prevents switch");
            f.Playing=true;
            Refused(()=>f.Store.SwitchPlay(first,true,s=>{}),"game open during switch");
            f.Playing=false;
            Check(f.Requests==0 && !Directory.Exists(target),"no work while playing");
            f.Store.SwitchPlay(first,true,s=>{});
            Check(f.Requests==0 && MandyPlay.Selected(home) && f.Profiles.Verify(home,runner,true)==target,
                "verified local ASI reused with fresh independent settings");
            string separateIni=MandyPlay.Settings(target);
            SwapSettings defaults=SwapSettings.Read(separateIni);
            Check(defaults.Enabled && defaults.Look==0 && !defaults.Wardrobe && !defaults.LuciaClothes &&
                defaults.SwapPlaces && !defaults.WasSwapped,
                "new private Mandy starts with a full preset even when copied outfits have no body");
            Check(File.ReadAllText(separateIni).Contains("wardrobe = off") &&
                File.ReadAllText(Path.Combine(source,"protagonist-swap.ini"))==Existing,
                "never copy or edit a different installation's selection");
            Check(File.ReadAllText(saved)=="original save" && File.ReadAllText(settings)=="player settings" &&
                !File.Exists(Path.Combine(target,"local-only.ini")) && !File.Exists(Path.Combine(target,"xinput1_4.dll")) &&
                !Directory.Exists(Path.Combine(target,"plugins")) && !File.Exists(f.Plugin) && !File.Exists(f.Ini),
                "Mandy copy contains the approved set only");
            string[] backups=Directory.GetDirectories(f.Store.Backups,"before-mandy-*");
            Check(backups.Length==1 && File.ReadAllText(Path.Combine(backups[0],Slot))=="original save" &&
                File.ReadAllText(Path.Combine(backups[0],"settings.ini"))=="player settings",
                "first selection has a verified independent backup");
            Refused(()=>f.Store.SwitchPlay(first,true,s=>{}),"stale selection");
            File.WriteAllText(saved,"Mandy progress");
            File.WriteAllText(settings,"Mandy settings");
            File.WriteAllText(f.Save,"Lucia progress");
            string update=Path.Combine(runner,"vodka.exe");
            string updated=Path.Combine(target,"vodka.exe");
            string localBike=Path.Combine(Directory.CreateDirectory(Path.Combine(target,"e-moto")).FullName,"light-bee-x.vvbike");
            File.WriteAllText(localBike,"local riding pack");
            string old=File.ReadAllText(updated);
            File.WriteAllText(update,"new verified runner");
            File.WriteAllText(Path.Combine(runner,@"mods\ViceVisor.asi"),"new verified plugin");
            // A manual update changes regular Play first. The read-only check
            // must refuse stale code, leave the profile alone and explain why.
            try {
                f.Profiles.Verify(home,runner,true);
                throw new Exception("A stale Mandy runner passed verification");
            } catch (InvalidDataException e) {
                Check(e.Message.Contains("vodka.exe") && e.Message.Contains("Choose Play"),
                    "pre-sync check explains the next step");
            }
            Check(File.ReadAllText(updated)==old && File.ReadAllText(saved)=="Mandy progress",
                "read-only pre-sync check does not change code or saves");
            Refused(()=>f.Profiles.Sync(home,runner,()=>"No signed receipt",()=>false),"untrusted update");
            Refused(()=>f.Profiles.Sync(home,runner,()=>"Verified stable 1.0.0",()=>true),"busy game");
            Check(File.ReadAllText(updated)==old,"blocked update leaves both files alone");
            int busyCalls=0;
            Refused(()=>f.Profiles.Sync(home,runner,()=>"Verified stable 1.0.0",()=>++busyCalls>1),"interrupted update");
            Refused(()=>f.Profiles.Verify(home,runner,true),"no launch with mismatched pair");
            f.Profiles.Sync(home,runner,()=>"Verified stable 1.0.0",()=>false);
            Check(f.Profiles.Verify(home,runner,true)==target &&
                File.ReadAllText(updated)=="new verified runner" &&
                File.ReadAllText(Path.Combine(target,@"mods\ViceVisor.asi"))=="new verified plugin" &&
                File.ReadAllText(localBike)=="local riding pack" &&
                File.ReadAllText(f.Save)=="Lucia progress" && File.ReadAllText(saved)=="Mandy progress",
                "resume replaces code only and keeps optional bike files");
            var plan=new System.Diagnostics.ProcessStartInfo {WorkingDirectory=target,UseShellExecute=false};
            string[] inherited={"VICE_VISOR_STUDIO","VICE_VISOR_STORY_EDITOR","VICE_VISOR_BIKE_LAB",
                "VISE_XINPUT_NO_BOOTSTRAP","LARP_MODS_DIR","LARP_NO_MODS","LARP_CAPTURE"};
            foreach(string key in inherited) plan.EnvironmentVariables[key]="1";
            MandyPlay.Configure(plan);
            foreach(string key in inherited) Check(plan.EnvironmentVariables[key]==null,"isolated "+key);
            Check(plan.EnvironmentVariables["LARP_DATA_DIR"]==Path.Combine(target,"data") &&
                plan.EnvironmentVariables["LARP_MNK_BINDINGS"]==Path.Combine(target,"bindings.ini") &&
                plan.EnvironmentVariables["LARP_CACHE_DIR"]==Path.Combine(target,"cache"),"Mandy saves and cache");
            Snapshot on=f.Store.Scan();
            Check(on.CanSwitch && on.MandyInPlay && on.MandyPrepared && !on.Active && !on.Ready,
                "separate Mandy is never reported as a primary mod");
            byte[] custom=defaults.Render(true,4,true,false,true);
            File.WriteAllBytes(separateIni,custom);
            f.Store.SwitchPlay(f.Store.Scan(),false,s=>{});
            Check(!MandyPlay.Selected(home) && f.Store.Scan().MandyPrepared &&
                File.ReadAllText(f.Save)=="Lucia progress" && File.ReadAllText(editor)=="fixture editor",
                "Lucia selection changes only the active marker");
            File.Delete(Path.Combine(source,"mandy-love.asi"));
            f.Store.SwitchPlay(f.Store.Scan(),true,s=>{});
            Check(f.Requests==0 && File.ReadAllText(saved)=="Mandy progress" &&
                File.ReadAllText(settings)=="Mandy settings" &&
                Directory.GetDirectories(f.Store.Backups,"before-mandy-*").Length==1,
                "second selection resumes without a download, backup or save reset");
            Check(Convert.ToBase64String(File.ReadAllBytes(separateIni))==Convert.ToBase64String(custom) &&
                SwapSettings.Read(separateIni).Wardrobe,
                "a returning player keeps their existing choice of wardrobe and outfit");
            string swap=Path.Combine(target,@"mods\protagonist-swap.ini");
            string paused="; private note\nmod=off\nlucia=lucia\nlucia_look=7\nwardrobe=off\n"+
                "lucia_clothes=on\nswap_places=off\nlucia_was_swapped=yes\n";
            File.WriteAllText(swap,paused);
            Refused(()=>f.Profiles.Verify(home,runner,false),"F10 off is never silently overridden by Play");
            f.Store.SwitchPlay(f.Store.Scan(),false,s=>{});
            Snapshot ready=f.Store.Scan();
            Check(ready.CanSwitch && ready.MandyPrepared && File.ReadAllText(swap)==paused,
                "a paused F10 swap can be resumed explicitly");
            File.AppendAllText(swap,"; changed elsewhere\n");
            Refused(()=>f.Store.SwitchPlay(ready,true,s=>{}),"reject stale F10 settings");
            File.WriteAllText(swap,paused);
            f.Store.SwitchPlay(f.Store.Scan(),true,s=>{});
            SwapSettings selected=SwapSettings.Read(swap);
            Check(selected.Enabled && selected.Look==7 && !selected.Wardrobe && selected.LuciaClothes &&
                !selected.SwapPlaces && selected.WasSwapped && File.ReadAllText(swap).Contains("; private note") &&
                File.ReadAllText(saved)=="Mandy progress" && File.ReadAllText(f.Save)=="Lucia progress",
                "explicit Mandy selection resumes the current outfit and leaves both saves alone");
            string[] previous=Directory.GetFiles(f.Store.Backups,"settings-*.ini");
            Check(previous.Length==1 && File.ReadAllText(previous[0])==paused &&
                f.Profiles.Verify(home,runner,true)==target,"F10 selection change has an exact backup");
            string extra=Path.Combine(target,"xinput1_4.dll");
            File.WriteAllText(extra,"unexpected");
            Refused(()=>f.Profiles.Verify(home,runner,false),"reject an editor proxy before updating");
            File.Delete(extra);
            string pair=Path.Combine(runner,"vodka.exe");
            File.WriteAllText(pair,"a later runner");
            Check(f.Profiles.Verify(home,runner,false)==target,"layout permits pair refresh");
            Refused(()=>f.Profiles.Verify(home,runner,true),"changed primary pair blocks launch");
            File.Copy(pair,Path.Combine(target,"vodka.exe"),true);
            Check(f.Profiles.Verify(home,runner,true)==target,"both pairs agree after refresh");
            File.WriteAllText(mod,"unrecognized");
            Refused(()=>f.Profiles.Verify(home,runner,false),"tampered mod rejected");
            f.Store.SwitchPlay(f.Store.Scan(),false,s=>{});
            Snapshot damaged=f.Store.Scan();
            Check(!damaged.CanSwitch && !MandyPlay.Selected(home) && !String.IsNullOrEmpty(damaged.SwitchReason),
                "damaged Mandy copy can return to Lucia but cannot be silently replaced");
            Refused(()=>f.Store.SwitchPlay(damaged,true,s=>{}),"never overwrite a damaged profile");
            Check(File.ReadAllText(mod)=="unrecognized" && File.ReadAllText(saved)=="Mandy progress",
                "unknown mod and existing saves left intact");
        }

        private static void PlayChoiceFailures(string root)
        {
            var f=new Fixture(root);
            f.AddWardrobe();
            string home=f.Store.Home, runner=f.Store.Runner, target=MandyPlay.Root(home);
            string other=f.AddAmericasMod();
            string local=Path.Combine(other,"mandy-love.asi");
            File.WriteAllBytes(local,Older);
            f.Fetch=()=>Older;
            Refused(()=>f.Store.SwitchPlay(f.Store.Scan(),true,s=>{}),"unverified download");
            Check(f.Requests==1 && !Directory.Exists(target) && !MandyPlay.Selected(home),
                "neither an old installation nor an unverified download is trusted");
            f.Fetch=()=>{ f.Playing=true; return Current; };
            Refused(()=>f.Store.SwitchPlay(f.Store.Scan(),true,s=>{}),"game opened while downloading");
            f.Playing=false;
            f.Fetch=()=>Current;
            string runtime=Path.Combine(runner,@"dlss\a.dll");
            File.WriteAllText(runtime,"local override");
            Refused(()=>f.Store.SwitchPlay(f.Store.Scan(),true,s=>{}),"catalog pin mismatch");
            Check(!Directory.Exists(target) && !MandyPlay.Selected(home) &&
                File.ReadAllText(f.Save)=="original save","incomplete copy is never launchable");
            File.WriteAllText(runtime,"fixture editor");
            Refused(()=>f.Store.SwitchPlay(f.Store.Scan(),true,s=>{
                if(s.StartsWith("Checking the separate",StringComparison.Ordinal)) f.Playing=true;
            }),"game opened before publish");
            f.Playing=false;
            Check(!Directory.Exists(target) && !MandyPlay.Selected(home),"late conflict does not switch Play");
            Directory.CreateDirectory(target);
            File.WriteAllText(Path.Combine(target,"player.txt"),"retain");
            Check(!f.Store.Scan().CanSwitch && !MandyPlay.Selected(home),
                "never adopt an existing unregistered folder");
            File.WriteAllText(MandyPlay.Marker(home),@"..\other");
            Refused(()=>MandyPlay.Selected(home),"marker cannot supply a target path");
            Check(!f.Store.Scan().CanSwitch && File.ReadAllText(Path.Combine(target,"player.txt"))=="retain",
                "unrecognized selection does not redirect writes");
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
                PlayChoice(root);
                PlayChoiceFailures(root);
                Compatibility(root);
                PrivateGameConfig(root);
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
