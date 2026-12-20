using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Security.Cryptography;
using System.Text.RegularExpressions;
using System.Threading;
using System.Web.Script.Serialization;

namespace ViceVisorMods
{
    internal enum Change { Install, Save, Update, Repair, Remove }

    internal sealed class Snapshot
    {
        internal SwapSettings Settings = new SwapSettings();
        internal string Problem, Binary, Ini;
        internal bool Compatible, Playing, WardrobeProtected;
        internal bool MandyInPlay, MandyPrepared;
        internal string SwitchReason, SwitchKey;
        internal bool CanSwitch { get { return WardrobeProtected && Problem==null && !Playing &&
            SwitchReason==null && SwitchKey!=null; } }
        internal bool Installed { get { return Binary != null; } }
        internal bool Current, Older;
        internal bool Ready { get { return Problem == null && !Playing && !WardrobeProtected; } }
        internal bool Active { get { return Problem == null && !WardrobeProtected && Current && Ini != null && Settings.Enabled; } }
        internal bool Can(Change action)
        {
            if (!Ready) return false;
            switch (action)
            {
                case Change.Install: return !Installed && Ini == null;
                case Change.Update: return Older;
                case Change.Repair: return Current || (!Installed && Ini != null);
                case Change.Remove: return Current && Ini != null && !Settings.ModOn;
                case Change.Save: return Current && Ini != null;
                default: return false;
            }
        }
    }

    // A fixed catalog. The launcher never loads a native library or accepts a URL
    // from the game, a download manifest, a shortcut argument or a mod directory.
    internal sealed class ModStore
    {
        internal const string Revision = "e72b195ef71d8f527fcd70b20117cdd44d3de22b";
        internal const string Digest = "3A9ED87FAF2335F580DACA17C58D6E64F51EA125722999C5A770AB65E7981FE3";
        internal const string Previous = "ED0164C52FC10518962826D80373EFECE5BB34EF9209C1FBCE1AA1353AAE3D1B";
        internal const string Source = "https://github.com/UnrisenWeaver/mandy-love-vodka/tree/" + Revision;
        private const string Url = "https://raw.githubusercontent.com/UnrisenWeaver/mandy-love-vodka/" + Revision + "/mod/mandy-love.asi";
        private const int Bytes = 7411013;
        private readonly string gameConfig, plugin, ini;
        internal readonly string Home, Runner, Mods, Saves, Backups, Gallery;
        private readonly Func<bool> playing;
        private readonly Func<byte[]> download;
        private readonly string expected, previous, mutex;
        private readonly MandyPlay profiles;
        internal readonly bool SeparateAmericas;

        internal ModStore(string localPath, Func<bool> active = null, Func<byte[]> fetch = null,
                          string pinned = Digest, string older = Previous,
                          string mutexName = @"Local\ViceVisor.OfflineLaunch", bool separateAmericas = false,
                          MandyPlay characterProfiles = null)
        {
            string local = localPath;
            Home = Path.Combine(local, "ViceVisor");
            string preview = Path.Combine(Home, "runtime");
            SeparateAmericas = separateAmericas;
            Runner = !SeparateAmericas && File.Exists(Path.Combine(preview, "vice-visor-local.txt")) ? preview :
                Path.Combine(local, @"AmericasLauncher\sources\vodka\target\release");
            gameConfig = GameConfigPath(local, Runner == preview);
            Mods = Path.Combine(Runner, "mods");
            Saves = Path.Combine(local, @"larp\data\7952987A\saves");
            Backups = Path.Combine(Home, @"backups\Mandy");
            Gallery = Path.Combine(Home, @"gallery\Mandy");
            plugin = Path.Combine(Mods, "mandy-love.asi");
            ini = Path.Combine(Mods, "protagonist-swap.ini");
            playing = active ?? IsPlaying;
            download = fetch ?? Fetch;
            expected = pinned;
            previous = older;
            mutex = mutexName;
            profiles = characterProfiles ?? MandyPlay.Installed;
        }

        // Only surface the fixed, existing installation. Never redirect the
        // normal install button or accept an arbitrary runtime path.
        internal ModStore ExistingAmericas()
        {
            if (Runner != Path.Combine(Home, "runtime")) return null;
            var other = new ModStore(Path.GetDirectoryName(Home), playing, download, expected, previous, mutex, true);
            return File.Exists(other.plugin) ? other : null;
        }

        private static bool IsPlaying()
        {
            foreach(string name in new[]{"vodka","larp"}) {
                Process[] running=Process.GetProcessesByName(name);
                foreach(var process in running) process.Dispose();
                if(running.Length!=0) return true;
            }
            return false;
        }

        private static byte[] Fetch()
        {
            // Older .NET Framework defaults can predate TLS 1.2. Leave
            // Windows in charge when the runtime uses its system default.
            if ((int)ServicePointManager.SecurityProtocol != 0)
                ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12;
            var request = (HttpWebRequest)WebRequest.Create(Url);
            request.AllowAutoRedirect = false;
            request.Timeout = 45000;
            request.ReadWriteTimeout = 30000;
            request.UserAgent = "ViceVisor-Mods/1";
            using (var response = (HttpWebResponse)request.GetResponse())
            {
                if (response.StatusCode != HttpStatusCode.OK ||
                    (response.ContentLength >= 0 && response.ContentLength != Bytes))
                    throw new InvalidDataException("Unexpected download. Check the Mandy Love source.");
                using (var stream = response.GetResponseStream())
                {
                    byte[] data = new byte[Bytes];
                    int n = 0;
                    while (n < Bytes)
                    {
                        int count = stream.Read(data, n, Bytes - n);
                        if (count == 0) throw new EndOfStreamException("The Mandy Love download was incomplete.");
                        n += count;
                    }
                    if (stream.ReadByte() != -1) throw new InvalidDataException("Download too large.");
                    return data;
                }
            }
        }

        internal static string Hash(byte[] data)
        {
            using (var sha = SHA256.Create())
                return BitConverter.ToString(sha.ComputeHash(data)).Replace("-", "");
        }

        internal static void CheckPath(string path)
        {
            for (string p = Path.GetFullPath(path); p != null; p = Path.GetDirectoryName(p))
            {
                try
                {
                    if ((File.GetAttributes(p) & FileAttributes.ReparsePoint) != 0)
                        throw new IOException("Linked paths are unsupported. Check " + p);
                }
                catch (FileNotFoundException) { }
                catch (DirectoryNotFoundException) { }
            }
        }

        public sealed class Config
        {
            public string GameExe { get; set; }
            public string GameFolder { get; set; }
        }

        // Both front ends select the config once, alongside the marked runtime.
        // A broken or subsequently removed private config must fail in place.
        internal static string GameConfigPath(string local, bool privateRuntime)
        {
            string own = Path.Combine(local, @"ViceVisor\game.json");
            return privateRuntime && File.Exists(own) ? own : Path.Combine(local, @"AmericasLauncher\config.json");
        }

        internal static string GamePath(string config)
        {
            bool own = Path.GetFileName(config) == "game.json";
            if (own) CheckPath(config);
            var cfg = new JavaScriptSerializer().Deserialize<Config>(File.ReadAllText(config));
            string game = cfg == null ? null : cfg.GameExe;
            // Path.IsPathRooted also accepts drive-relative C:file and \file.
            if (own && (String.IsNullOrWhiteSpace(game) || !Regex.IsMatch(game, @"\A[A-Za-z]:[\\/]")))
                throw new InvalidDataException("Set GameExe to the full local path of game_scarlett_master.exe in " + config);
            if (String.IsNullOrWhiteSpace(game))
                throw new IOException("Set the game path in Americas Launcher.");
            if (!Path.IsPathRooted(game)) game = Path.Combine(cfg.GameFolder, game);
            game = Path.GetFullPath(game);
            if (!String.Equals(Path.GetFileName(game), "game_scarlett_master.exe", StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("Please check the game path in " + (own ? config : "Americas Launcher") + ".");
            return game;
        }

        // Match the header fields tested by the pinned plugin. Xbox builds can
        // have empty FileVersion and ProductVersion resources on Windows.
        internal static bool MatchesGame(string path)
        {
            if (!String.Equals(Path.GetFileName(path), "game_scarlett_master.exe", StringComparison.OrdinalIgnoreCase))
                return false;
            using (var f = new BinaryReader(File.OpenRead(path)))
            {
                if (f.BaseStream.Length < 64 || f.ReadUInt16() != 0x5a4d) return false;
                f.BaseStream.Position = 0x3c;
                long pe = f.ReadUInt32();
                if (pe < 64 || pe > f.BaseStream.Length - 84) return false;
                f.BaseStream.Position = pe;
                if (f.ReadUInt32() != 0x4550 || f.ReadUInt16() != 0x8664) return false;
                f.BaseStream.Position = pe + 8;
                if (f.ReadUInt32() != 0x6AF783D4) return false;
                f.BaseStream.Position = pe + 80;
                return f.ReadUInt32() == 0x0B06D000;
            }
        }

        private void CheckConfiguration()
        {
            if (!MatchesGame(GamePath(gameConfig)))
                throw new InvalidDataException("Mandy Love needs Xbox build 1.0.2.1. Check the game in " + gameConfig + ".");
        }

        private void CheckFolder(string folder, bool primary)
        {
            CheckPath(folder);
            if (!Directory.Exists(folder))
                throw new DirectoryNotFoundException("Check the mods folder at " + folder);
            foreach (string file in Directory.GetFileSystemEntries(folder))
            {
                string name = Path.GetFileName(file).ToLowerInvariant();
                if (!Regex.IsMatch(name, @"^(mandy[-_ ]?love|protagonist[-_ ]?swap|(?:the[-_ ]?)?vicky)")) continue;
                CheckPath(file);
                if (primary && File.Exists(file) && (name == "mandy-love.asi" ||
                    name == "protagonist-swap.ini" || name == "protagonist-swap.log")) continue;
                throw new IOException("Check for a conflicting character mod or disabled copy at " + file);
            }
        }

        private static string Fingerprint(string path, int limit)
        {
            if (!File.Exists(path)) return null;
            if (new FileInfo(path).Length > limit) throw new IOException("Unexpected file size. Check " + path);
            return Hash(File.ReadAllBytes(path));
        }

        internal Snapshot Scan()
        {
            var s = new Snapshot();
            try
            {
                s.Playing = playing();
                CheckConfiguration();
                s.Compatible = true;
                string preview = Path.Combine(Home, "runtime");
                if (File.Exists(Path.Combine(preview, "vice-visor-local.txt")) != (SeparateAmericas || Runner == preview))
                    throw new IOException("The selected runtime changed. Reopen Vice Visor Mods.");
                if (!SeparateAmericas) s.MandyInPlay=MandyPlay.Selected(Home);
                if (ModBackup.Exists(Path.Combine(Runner,"vice-visor-wardrobe.txt"),false) ||
                    ModBackup.Exists(Path.Combine(Runner,@"plugins\modmee.asi"),false))
                {
                    // An intentional editor reservation is read-only, not a failed
                    // install. Never claim Mandy is off if the actual ASI is present.
                    if (SeparateAmericas || File.Exists(plugin) ||
                        File.Exists(Path.Combine(Runner,@"plugins\mandy-love.asi")))
                        throw new IOException("Mandy Love and the full clothes editor are in the same game folder. Keep them separate to protect your outfits.");
                    s.WardrobeProtected = true;
                    s.Settings.Enabled = s.Settings.ModOn = false;
                    CheckPlayChoice(s);
                    return s;
                }
                if (s.MandyInPlay)
                    throw new IOException("Restore the registered Play wardrobe before changing character profiles.");
                foreach (string name in new[] { "vodka.exe", @"mods\ViceVisor.asi", @"mods\ViceHook.dll" })
                {
                    string file = Path.Combine(Runner, name);
                    CheckPath(file);
                    if (!File.Exists(file)) throw new IOException("Complete Vice Visor setup. Missing " + name);
                }
                if ((Environment.GetEnvironmentVariable("LARP_NO_MODS") ?? "").Trim() == "1")
                    throw new IOException("Native mods are disabled by LARP_NO_MODS.");
                string extra = Environment.GetEnvironmentVariable("LARP_MODS_DIR");
                if (!String.IsNullOrWhiteSpace(extra))
                {
                    if (!Path.IsPathRooted(extra)) extra = Path.Combine(Runner, extra);
                    extra = Path.GetFullPath(extra).TrimEnd('\\');
                    if (!String.Equals(extra, Mods, StringComparison.OrdinalIgnoreCase)) CheckFolder(extra, false);
                }
                CheckFolder(Mods, true);
                s.Binary = Fingerprint(plugin, 32 * 1024 * 1024);
                s.Current = s.Binary == expected;
                s.Older = s.Binary == previous;
                s.Ini = Fingerprint(ini, 65536);
                if (SeparateAmericas && (!s.Installed || s.Ini == null))
                    throw new IOException("The Americas Launcher character mod or its settings are missing. Check its mods folder.");
                s.Settings = SwapSettings.Read(ini);
                if (s.Installed && s.Binary != expected && s.Binary != previous)
                    throw new IOException("Unknown mandy-love.asi. Review it in the mods folder before making changes.");
                if (!s.Installed && s.Ini != null && !Regex.IsMatch(File.ReadAllText(ini),
                    @"(?im)^[ \t]*(?:lucia[ \t]*=[ \t]*mandy[ \t]*(?:;|\r?$)|;[^\r\n]*\bMandy(?: Love|[- ]only build)\b)"))
                    throw new IOException("Review the existing protagonist-swap.ini before installing.");
            }
            catch (Exception ex) { s.Problem = ex.Message; }
            return s;
        }

        private void CheckPlayChoice(Snapshot s)
        {
            try
            {
                if (s.Playing) { s.SwitchReason="Close the game and refresh to switch characters."; return; }
                string core=profiles.CheckStory(Home,Runner);
                string root=MandyPlay.Root(Home);
                // Always allow a return to a verified Lucia. A damaged Mandy
                // copy must never strand the player or be silently reseeded.
                if (s.MandyInPlay) s.MandyPrepared=true;
                else if (ModBackup.Exists(root,true)) {
                    // F10 can turn the swap off while playing this copy. Only
                    // an explicit return to Mandy can turn it back on.
                    profiles.CheckProfile(root,Runner,false,true);
                    core+="|"+Fingerprint(MandyPlay.Settings(root),65536);
                    s.MandyPrepared=true;
                }
                else if (!ModBackup.Exists(Saves,true) ||
                         !ModBackup.Exists(Path.Combine(Path.GetDirectoryName(Saves),"settings.ini"),false))
                    throw new IOException("Save once in regular Play before switching to Mandy.");
                s.SwitchKey=Runner+"|"+core;
            }
            catch (Exception ex)
            {
                s.SwitchReason=ex.Message.Length<=122 ? ex.Message :
                    "Check the registered Play wardrobe and Mandy folder. Both sets of saves are protected.";
            }
        }

        private void RecheckChoice(Snapshot before)
        {
            Snapshot now=Scan();
            if (now.Playing) throw new IOException("Close the game and refresh before switching.");
            if (!now.CanSwitch || now.SwitchKey!=before.SwitchKey || now.MandyInPlay!=before.MandyInPlay ||
                now.MandyPrepared!=before.MandyPrepared)
                throw new IOException(now.Problem ?? now.SwitchReason ?? "Play changed. Refresh before switching.");
        }

        private byte[] MandyBinary(Action<string> report)
        {
            // Reuse only identical bytes. Neither the other installation's
            // settings nor any of its executable companions cross into Play.
            var other=ExistingAmericas();
            if (other!=null) {
                try {
                    CheckPath(other.plugin);
                    if (new FileInfo(other.plugin).Length<=32*1024*1024) {
                        byte[] local=File.ReadAllBytes(other.plugin);
                        if (Hash(local)==expected) return local;
                    }
                } catch (IOException) { }
                  catch (UnauthorizedAccessException) { }
            }
            report("Downloading the verified Mandy Love release…");
            byte[] data=download();
            if (data==null || Hash(data)!=expected) throw new InvalidDataException("Mandy Love verification failed.");
            return data;
        }

        // The switch is a single atomic rename. A prepared copy stays dormant
        // if publication fails, and can be selected later without a new seed.
        internal string SwitchPlay(Snapshot before,bool mandy,Action<string> report)
        {
            bool acquired;
            using (var guard=new Mutex(true,mutex,out acquired))
            {
                if (!acquired) throw new IOException("Play is busy. Close the game and try again.");
                if (SeparateAmericas || before==null || !before.CanSwitch || before.MandyInPlay==mandy)
                    throw new IOException("Refresh Play before switching characters.");
                RecheckChoice(before);
                string marker=MandyPlay.Marker(Home), root=MandyPlay.Root(Home);
                string id=Guid.NewGuid().ToString("N");
                if (!mandy) {
                    report("Returning to regular Play and keeping your Mandy saves…");
                    if (!ModBackup.Exists(Backups,true)) Directory.CreateDirectory(Backups);
                    RecheckChoice(before);
                    File.Move(marker,Path.Combine(Backups,"selection-"+id+".txt"));
                    return "Lucia selected. Your regular saves and full clothes editor are ready.";
                }
                string stage=null;
                if (!before.MandyPrepared) {
                    byte[] pluginBytes=MandyBinary(report);
                    report("Backing up your story saves and settings…");
                    RecheckChoice(before);
                    string backup=ModBackup.Create(Saves,Backups,Mods);
                    report("Preparing a separate Mandy game and a one-time copy of your saves…");
                    RecheckChoice(before);
                    // Interrupted work is never in a launch location. Leave it
                    // beside the verified backup rather than deleting a tree.
                    stage=Path.Combine(Backups,".mandy-"+id+".partial");
                    if (ModBackup.Exists(stage,true)) throw new IOException("Mandy staging collision.");
                    profiles.Prepare(stage,Runner,backup,Path.Combine(Path.GetDirectoryName(Saves),"settings.ini"),pluginBytes);
                }
                report("Checking the separate Mandy profile…");
                string pending=Path.Combine(Home,".mandy-"+id+".pending");
                string settings=MandyPlay.Settings(root), draft=pending+".settings";
                string previous=Path.Combine(Backups,"settings-"+id+".ini");
                string resumed=null;
                try {
                    MandyPlay.WriteSelection(pending);
                    RecheckChoice(before);
                    if (stage==null) {
                        var current=SwapSettings.Read(settings);
                        if (!current.Enabled) {
                            byte[] enabled=current.Render(true,current.Look,current.Wardrobe,
                                current.LuciaClothes,current.SwapPlaces);
                            Stage(draft,enabled);
                            if (!ModBackup.Exists(Backups,true)) Directory.CreateDirectory(Backups);
                            RecheckChoice(before);
                            File.Replace(draft,settings,previous);
                            resumed=Hash(enabled);
                        }
                    }
                    profiles.CheckProfile(stage ?? root,Runner,stage!=null);
                    if (playing()) throw new IOException("Close the game and refresh before switching.");
                    if (stage!=null) Directory.Move(stage,root);
                    File.Move(pending,marker);
                }
                catch {
                    // A rejected marker must not leave a changed F10 selection.
                    // Keep the original backup if another writer took over.
                    if (resumed!=null && !playing() && ModBackup.Exists(settings,false) &&
                        Fingerprint(settings,65536)==resumed)
                        File.Replace(previous,settings,null);
                    throw;
                }
                finally { DeleteTemp(pending); DeleteTemp(draft); }
                return "Mandy selected. Play uses her separate saves. Switch back for Lucia’s full editor.";
            }
        }

        private void Recheck(Snapshot before, Change action)
        {
            Snapshot now = Scan();
            if (now.Problem != null) throw new IOException(now.Problem);
            if (now.Playing) throw new IOException("Close VODKA before changing mods.");
            if (now.Binary != before.Binary || now.Ini != before.Ini || !now.Can(action))
                throw new IOException("The mod or its settings changed. Refresh and try again.");
        }

        // Serialize with both desktop Launch and other copies of this manager.
        internal string Apply(Snapshot before, Change action, SwapSettings draft, Action<string> report)
        {
            bool acquired;
            using (var guard = new Mutex(true, mutex, out acquired))
            {
                if (!acquired) throw new IOException("The launcher is busy. Close VODKA and try again.");
                if (!before.Can(action)) throw new IOException("Refresh the manager before making changes.");
                Recheck(before, action);
                byte[] binary = null, config = null;
                if (action == Change.Install || action == Change.Repair || action == Change.Update)
                {
                    report("Downloading Mandy Love from the pinned author revision…");
                    binary = download();
                    if (Hash(binary) != expected)
                        throw new InvalidDataException("SHA-256 mismatch. The download was rejected.");
                }
                if (action == Change.Save || action == Change.Install || (action != Change.Remove && before.Ini == null))
                    config = before.Settings.Render(draft.Enabled, draft.Look, draft.Wardrobe, draft.LuciaClothes, draft.SwapPlaces);
                Recheck(before, action);
                report("Backing up saves and existing mod files…");
                string backup = ModBackup.Create(Saves, Backups, Mods);
                report("Verifying the files and applying changes…");
                string token = ".vv-" + Guid.NewGuid().ToString("N");
                string tmpIni = Path.Combine(Mods, token + ".settings"), tmpAsi = Path.Combine(Mods, token + ".download");
                string oldIni = tmpIni + ".prev", oldAsi = tmpAsi + ".prev";
                bool done = false, wroteIni = false;
                try
                {
                    if (binary != null) Stage(tmpAsi, binary);
                    if (config != null) Stage(tmpIni, config);
                    Recheck(before, action);
                    if (action == Change.Remove)
                    {
                        File.Move(ini, oldIni);
                        wroteIni = true;
                        File.Move(plugin, oldAsi);
                    }
                    else
                    {
                        if (config != null)
                        {
                            if (before.Ini == null) File.Move(tmpIni, ini);
                            else File.Replace(tmpIni, ini, oldIni);
                            wroteIni = true;
                        }
                        if (binary != null)
                        {
                            if (before.Installed) File.Replace(tmpAsi, plugin, oldAsi);
                            else File.Move(tmpAsi, plugin);
                        }
                    }
                    done = true;
                    return backup;
                }
                catch
                {
                    if (wroteIni)
                    {
                        if (before.Ini == null) File.Delete(ini);
                        else if (action == Change.Remove) File.Move(oldIni, ini);
                        else File.Replace(oldIni, ini, null);
                    }
                    throw;
                }
                finally
                {
                    DeleteTemp(tmpAsi);
                    DeleteTemp(tmpIni);
                    if (done) { DeleteTemp(oldAsi); DeleteTemp(oldIni); }
                }
            }
        }

        private static void Stage(string path, byte[] data)
        {
            using (var stream = new FileStream(path, FileMode.CreateNew, FileAccess.Write, FileShare.None))
            {
                stream.Write(data, 0, data.Length);
                stream.Flush(true);
            }
            if (Hash(File.ReadAllBytes(path)) != Hash(data)) throw new IOException("Staged file verification failed.");
        }

        private static void DeleteTemp(string path)
        {
            try { File.Delete(path); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
    }
}
