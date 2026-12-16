using System;
using System.Collections.Generic;
using System.IO;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

namespace ViceVisorMods
{
    // The optional Play choice never redirects through a path supplied by a marker.
    // This class is compiled into both the dashboard and the standalone manager.
    internal sealed class MandyPlay
    {
        internal const string MandyDigest = "3A9ED87FAF2335F580DACA17C58D6E64F51EA125722999C5A770AB65E7981FE3";
        private const string HookDigest = "09A195F4CA558CF93AC284F2EFB161A5BD6958C11A4FDE89C2E689F049151541";
        private const string Selection = "mandy-v1";
        private const string Registration = "vice-visor-mandy.txt";
        private const string Ini = @"mods\protagonist-swap.ini";
        private const string Binary = @"mods\mandy-love.asi";
        private const string Hook = @"mods\ViceHook.dll";
        private const string Core = @"plugins\modmee_core\modmee_core.dll";
        private const string Story = @"data\7952987A";
        private const long MiB = 1024 * 1024;
        private static readonly string[] Pair = { "vodka.exe", @"mods\ViceVisor.asi" };
        private static readonly string[] Bindings = { "bindings.ini", "RTX40MFG-UI-layout.ini", "RTX40MFG-UI.ini" };
        private static readonly Regex Shader = new Regex(@"\A[0-9a-f]{16}\.(compute|vertex|pixel|mesh)\.(dxil|views|interface|cbvs|srvs|tsrvs|tuavs)\z");
        internal static readonly MandyPlay Installed = new MandyPlay(MandyDigest, HookDigest, RuntimeFiles.Catalog,
            new Dictionary<string,string> {
                { "vise.ini", "ADC50389F75A8C5065051F8D81D16E1084F9DC2CDCD319033944FB181411CC47" },
                { "xinput1_4.dll", "90D377F525D0B66FB5006269F0745F90C5B578B306121F50FF13A250635D136F" },
                { "vise_core.dll", "AFBE35E73FEC3BADB83279EA427A3F238A8B8123BE813F873D29D0E2810A3A68" },
                { @"profiles\1.0.2.1.json", "4716AFF968E8541F5920D983673C901961A6A1DB96353110E928FF70D6BDFA22" },
                { @"profiles\natives.1.0.2.1.json", "2AE5631F14F1C71BA3309EC6371226841128AF288C10C6068C3819B2E24E15FD" },
                { @"plugins\modmee.asi", "8ECB06F14CA1766DFF1C7590B24906D3101221986D7E885D0BE1B85434C4C75D" }
            });
        private readonly string mandy, hook;
        private readonly RuntimeFiles.Package[] runtime;
        private readonly Dictionary<string,string> editor;

        // Synthetic fixtures provide tiny offline files. No file or command-line
        // parameter can supply the catalog, digests or the profile locations.
        internal MandyPlay(string mandyHash, string hookHash, RuntimeFiles.Package[] catalog, Dictionary<string,string> wardrobe)
        {
            mandy=mandyHash;
            hook=hookHash;
            runtime=catalog;
            editor=wardrobe;
        }

        internal static string Root(string home) { return Path.Combine(home, "mandy-play"); }
        internal static string Marker(string home) { return Path.Combine(home, "mandy-play.txt"); }
        internal static string Settings(string root) { return Path.Combine(root, Ini); }

        private static void Need(bool ok, string message)
        {
            if (!ok) throw new InvalidDataException(message);
        }

        private static void CheckMarker(string path)
        {
            Need(ModBackup.Exists(path,false) && new FileInfo(path).Length<=32 &&
                File.ReadAllText(path,Encoding.ASCII).TrimEnd('\r','\n')==Selection,
                "Check the Mandy Play registration. No profile files were replaced.");
        }

        internal static bool Selected(string home)
        {
            string path=Marker(home);
            if (!ModBackup.Exists(path,false)) return false;
            CheckMarker(path);
            return true;
        }

        private static void Required(string file, long max)
        {
            Need(ModBackup.Exists(file,false), "Missing required file: "+Path.GetFileName(file));
            long size=new FileInfo(file).Length;
            Need(size>0 && size<=max,"Unexpected file size: "+Path.GetFileName(file));
        }

        private static string Digest(string file,long max=192*MiB)
        {
            Required(file,max);
            using (var stream=File.OpenRead(file))
            using (var hash=SHA256.Create())
                return BitConverter.ToString(hash.ComputeHash(stream)).Replace("-","");
        }

        private static void Matches(string file,string expected)
        {
            Need(Digest(file)==expected, "File verification failed: "+Path.GetFileName(file));
        }

        private static bool Native(string name)
        {
            string ext=Path.GetExtension(name).ToLowerInvariant();
            return ext==".dll" || ext==".asi" || ext==".exe";
        }

        internal string CheckStory(string home,string runner)
        {
            Need(String.Equals(runner,Path.Combine(home,"runtime"),StringComparison.OrdinalIgnoreCase) &&
                ModBackup.Exists(Path.Combine(runner,"vice-visor-local.txt"),false),
                "This choice needs a separate, registered Play installation.");
            string marker=Path.Combine(runner,"vice-visor-wardrobe.txt");
            Required(marker,96);
            var lines=File.ReadAllLines(marker,Encoding.ASCII);
            Need(lines.Length==2 && lines[0]=="regular-v1" &&
                Regex.IsMatch(lines[1],@"\A[A-F0-9]{64}\z"),"Check the Play wardrobe registration.");
            Need(!ModBackup.Exists(Path.Combine(runner,"ViceHook.dll"),false),"Check the Play ViceHook location.");
            foreach (string dir in new[]{"mods","plugins"}) {
                string folder=Path.Combine(runner,dir);
                Need(ModBackup.Exists(folder,true),"Check the registered Play wardrobe folders.");
                foreach (string path in Directory.EnumerateFiles(folder)) {
                    string file=Path.GetFileName(path).ToLowerInvariant();
                    if (!Native(file)) continue;
                    Need(dir=="mods" ? (file=="vicevisor.asi" || file=="vicehook.dll") :
                        file=="modmee.asi", "Remove extra native mods from Play before switching characters.");
                }
            }
            Matches(Path.Combine(runner,Hook),hook);
            Matches(Path.Combine(runner,Core),lines[1]);
            foreach (var file in editor) Matches(Path.Combine(runner,file.Key),file.Value);
            foreach (string file in Pair) Required(Path.Combine(runner,file),128*MiB);
            return lines[1];
        }

        // Only the immutable inputs below can cross from story mode. Shader names
        // match the Studio importer. Never copy a plugins directory or root DLLs
        // by wildcard, including the editor's XInput proxy.
        private static IEnumerable<string> ShaderFiles(string runner)
        {
            int main=0;
            foreach (string dir in new[]{"shader-replace",@"shader-replace\nvidia-od"}) {
                string folder=Path.Combine(runner,dir);
                if (!ModBackup.Exists(folder,true)) continue;
                foreach (string file in Directory.EnumerateFiles(folder)) {
                    string name=Path.GetFileName(file);
                    if (!Shader.IsMatch(name)) continue;
                    if (dir=="shader-replace" && name.EndsWith(".dxil",StringComparison.Ordinal)) main++;
                    yield return Path.Combine(dir,name);
                }
            }
            Need(main>0,"The Play installation needs its replacement shaders.");
        }

        internal static string VerifyLayout(string home,string runner)
        {
            return Installed.Verify(home,runner,false);
        }

        internal static string Validate(string home,string runner)
        {
            return Installed.Verify(home,runner,true);
        }

        internal static void RequireTrusted(string state)
        {
            Need(state=="Local story build" || (state!=null &&
                state.StartsWith("Verified stable ",StringComparison.Ordinal)),
                "Check the signed Play update before using Mandy. Both stories are safe.");
        }

        // Under the ordinary Play lock, refresh only code. A failed second
        // replace leaves two complete files. Play rechecks both on every try,
        // so an interrupted update cannot start a mixed pair.
        internal void Sync(string home,string runner,Func<string> state,Func<bool> busy)
        {
            RequireTrusted(state());
            string root=Verify(home,runner,false);
            foreach(string file in Pair) {
                string from=Path.Combine(runner,file), to=Path.Combine(root,file);
                string pin=Digest(from,128*MiB);
                if(Digest(to,128*MiB)==pin) continue;
                string stage=to+"."+Guid.NewGuid().ToString("N")+".tmp";
                try {
                    Copy(from,stage,128*MiB,pin);
                    Need(!busy() && Selected(home),"Close VODKA and choose Mandy again.");
                    File.Replace(stage,to,null);
                } finally {
                    if(File.Exists(stage)) File.Delete(stage);
                }
            }
            RequireTrusted(state());
            Verify(home,runner,true);
        }

        internal static void Configure(System.Diagnostics.ProcessStartInfo plan)
        {
            var env=plan.EnvironmentVariables;
            foreach(string key in new List<string>(System.Linq.Enumerable.Cast<string>(env.Keys))) {
                if(key.StartsWith("VISE_",StringComparison.OrdinalIgnoreCase) ||
                   key.StartsWith("VICE_VISOR_",StringComparison.OrdinalIgnoreCase) ||
                   key.StartsWith("LARP_CAPTURE",StringComparison.OrdinalIgnoreCase))
                    env.Remove(key);
            }
            env.Remove("LARP_MODS_DIR");
            env.Remove("LARP_NO_MODS");
            env["LARP_DATA_DIR"]=Path.Combine(plan.WorkingDirectory,"data");
            env["LARP_MNK_BINDINGS"]=Path.Combine(plan.WorkingDirectory,"bindings.ini");
            env["LARP_CACHE_DIR"]=Path.Combine(plan.WorkingDirectory,"cache");
            // After the wardrobe and inherited test flags have been stripped,
            // inspect only this profile's own copy of the optional riding pack.
            RuntimeFiles.EMoto.Configure(plan,Registration);
        }

        internal static bool Available(string home,string runner)
        {
            try { Validate(home,runner); return true; }
            catch (InvalidDataException) { return false; }
            catch (IOException) { return false; }
            catch (UnauthorizedAccessException) { return false; }
            catch (ArgumentException) { return false; }
        }

        internal string Verify(string home,string runner,bool exact)
        {
            Need(Selected(home),"Mandy is not selected for Play.");
            CheckStory(home,runner);
            string root=Root(home);
            CheckProfile(root,runner,exact);
            return root;
        }

        private static bool InspectTree(string root,string folder,HashSet<string> allowed)
        {
            bool seeded=false;
            string saves=Path.Combine(root,Story,"saves")+Path.DirectorySeparatorChar;
            foreach (string path in Directory.EnumerateFileSystemEntries(folder)) {
                var attr=File.GetAttributes(path);
                Need((attr & FileAttributes.ReparsePoint)==0,"Linked files are unsupported in Mandy Play.");
                if ((attr & FileAttributes.Directory)!=0) {
                    // The cache holds no plugins or user data. Avoid walking
                    // thousands of generated shader cache files on every open.
                    if (!String.Equals(path,Path.Combine(root,"cache"),StringComparison.OrdinalIgnoreCase))
                        seeded |= InspectTree(root,path,allowed);
                } else if (Native(path)) {
                    Need(allowed.Contains(path),"Unexpected native file in Mandy Play: "+Path.GetFileName(path));
                } else if (path.StartsWith(saves,StringComparison.OrdinalIgnoreCase)) {
                    seeded |= new FileInfo(path).Length>0;
                }
            }
            return seeded;
        }

        internal void CheckProfile(string root,string runner,bool exact,bool allowInactive=false)
        {
            CheckMarker(Path.Combine(root,Registration));
            Need(!ModBackup.Exists(Path.Combine(root,"plugins"),true) &&
                 !ModBackup.Exists(Path.Combine(root,"vice-visor-wardrobe.txt"),false) &&
                 !ModBackup.Exists(Path.Combine(root,"vise.ini"),false),
                 "Mandy Play cannot share a folder with the wardrobe.");
            var allowed=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            foreach (string name in Pair) {
                string path=Path.Combine(root,name);
                allowed.Add(path);
                Required(path,128*MiB);
                if (exact) Need(Digest(path)==Digest(Path.Combine(runner,name),128*MiB),
                    "Mandy's "+Path.GetFileName(path)+" differs from regular Play. Choose Play to recheck and sync the verified pair. Saves stay separate.");
            }
            allowed.Add(Path.Combine(root,Hook));
            allowed.Add(Path.Combine(root,Binary));
            Matches(Path.Combine(root,Hook),hook);
            Matches(Path.Combine(root,Binary),mandy);
            string settings=Settings(root);
            Required(settings,65536);
            Need(SwapSettings.Read(settings).Enabled || allowInactive,
                 "Mandy is off in her separate settings. In Mods, select Lucia and then Mandy to resume.");
            Required(Path.Combine(root,Story,"settings.ini"),8*MiB);
            foreach (var package in runtime)
            foreach (var item in package.Files) {
                string path=Path.Combine(root,item.Name.Replace('/','\\'));
                if (package.Optional && !ModBackup.Exists(path,false)) continue;
                Required(path,192*MiB);
                if (Native(path)) {
                    allowed.Add(path);
                    if (exact) Matches(path,item.Sha);
                }
            }
            foreach (string shader in ShaderFiles(root))
                Required(Path.Combine(root,shader),32*MiB);
            Need(InspectTree(root,root,allowed),"No usable saves in Mandy Play. Check its separate data folder.");
        }

        private static void Copy(string source,string dest,long limit,string pin=null)
        {
            Required(source,limit);
            Directory.CreateDirectory(Path.GetDirectoryName(dest));
            using (var file=File.OpenRead(source)) {
                string hash;
                using (var sha=SHA256.Create()) hash=BitConverter.ToString(sha.ComputeHash(file)).Replace("-","");
                Need(pin==null || pin==hash,"Check Runtime before switching: "+Path.GetFileName(source));
                file.Position=0;
                using (var output=new FileStream(dest,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {
                    file.CopyTo(output);
                    output.Flush(true);
                }
                Need(Digest(dest,limit)==hash,"Mandy Play copy verification failed.");
            }
        }

        private static bool CopySaves(string from,string to)
        {
            Need(ModBackup.Exists(from,true),"Play a little and save your story before switching.");
            Directory.CreateDirectory(to);
            bool any=false;
            foreach (string item in Directory.EnumerateFileSystemEntries(from)) {
                var attr=File.GetAttributes(item);
                Need((attr & FileAttributes.ReparsePoint)==0,"Linked saves cannot be copied.");
                string dest=Path.Combine(to,Path.GetFileName(item));
                if ((attr & FileAttributes.Directory)!=0) any |= CopySaves(item,dest);
                else if (new FileInfo(item).Length!=0) {
                    Copy(item,dest,256*MiB);
                    any=true;
                } else WriteNew(dest,new byte[0]);
            }
            return any;
        }

        internal static void WriteNew(string dest,byte[] bytes)
        {
            using (var file=new FileStream(dest,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {
                file.Write(bytes,0,bytes.Length);
                file.Flush(true);
            }
        }

        internal static void WriteSelection(string dest)
        {
            WriteNew(dest,Encoding.ASCII.GetBytes(Selection+"\r\n"));
            CheckMarker(dest);
        }

        // This runs once into an unpublished directory. Existing progress is
        // never merged back, overwritten, recopied or used to seed a new game.
        internal void Prepare(string stage,string runner,string backup,string settings,byte[] plugin)
        {
            string data=Path.Combine(stage,Story);
            Need(CopySaves(Path.Combine(backup,"saves"),Path.Combine(data,"saves")),
                 "Save your story once before switching to Mandy.");
            string preserved=Path.Combine(backup,"settings.ini");
            Copy(settings,preserved,8*MiB);
            Copy(preserved,Path.Combine(data,"settings.ini"),8*MiB);
            foreach (var package in runtime)
            foreach (var item in package.Files) {
                string source=Path.Combine(runner,item.Name);
                if (package.Optional && !ModBackup.Exists(source,false)) continue;
                Copy(source,Path.Combine(stage,item.Name),192*MiB,item.Sha);
            }
            foreach (string name in Bindings) {
                string source=Path.Combine(runner,name);
                if (ModBackup.Exists(source,false)) Copy(source,Path.Combine(stage,name),8*MiB);
            }
            foreach (string name in ShaderFiles(runner))
                Copy(Path.Combine(runner,name),Path.Combine(stage,name),32*MiB);
            foreach (string name in Pair)
                Copy(Path.Combine(runner,name),Path.Combine(stage,name),128*MiB);
            Copy(Path.Combine(runner,Hook),Path.Combine(stage,Hook),32*MiB,hook);
            // Only the first launch of a new private profile. A saved wardrobe can
            // supply clothing without a head or body. Start with Mandy's full preset.
            WriteNew(Path.Combine(stage,Ini),new SwapSettings().Render(
                enabled:true, look:0, wardrobe:false, luciaClothes:false, swapPlaces:true));
            WriteNew(Path.Combine(stage,Binary),plugin);
            WriteSelection(Path.Combine(stage,Registration));
        }
    }
}
