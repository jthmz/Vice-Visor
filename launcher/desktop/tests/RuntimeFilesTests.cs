using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using Member=ViceVisorMods.RuntimeFiles.Member;
using Package=ViceVisorMods.RuntimeFiles.Package;
using Store=ViceVisorMods.RuntimeFiles.Store;

namespace ViceVisorMods
{
    // Everything here is inert fixture data. Never call the production transport,
    // touch the real launcher mutex or look up a player's installation.
    internal static class RuntimeFilesTests
    {
        private static int checks;
        private static readonly byte[] Lib=Encoding.UTF8.GetBytes("fixture library");
        private static readonly byte[] Notice=Encoding.UTF8.GetBytes("fixture notice");
        private static readonly string Site="https://github.com/fixture/runtime";

        private static void Assert(bool condition,string what)
        {
            if (!condition) throw new Exception(what);
            checks++;
        }

        private static void Reject(Action attempt,string what)
        {
            try { attempt(); }
            catch(IOException) { checks++; return; }
            catch(InvalidDataException) { checks++; return; }
            throw new Exception(what);
        }

        private static string Pin(byte[] data)
        {
            using(var sha=SHA256.Create()) return BitConverter.ToString(sha.ComputeHash(data)).Replace("-","");
        }

        private static byte[] Zip(byte[] lib, bool withNotice)
        {
            using(var data=new MemoryStream())
            {
                using(var zip=new ZipArchive(data,ZipArchiveMode.Create,true))
                {
                    using(var member=zip.CreateEntry("bin/entry.dll").Open()) member.Write(lib,0,lib.Length);
                    if (withNotice)
                        using(var member=zip.CreateEntry("notice.txt").Open()) member.Write(Notice,0,Notice.Length);
                    using(var member=zip.CreateEntry("../other.dll").Open()) member.Write(lib,0,lib.Length);
                }
                return data.ToArray();
            }
        }

        private sealed class Fixture
        {
            internal readonly string Home, Active, Stock, Marker;
            internal readonly string Lock=@"Local\VV-Fixture-"+Guid.NewGuid().ToString("N");
            internal readonly Package[] Packages;
            internal readonly List<string> Requests=new List<string>();
            internal readonly byte[] Archive;
            internal bool Playing;
            internal Action<string,Stream,long> Fetch;

            internal Fixture(string sandbox, byte[] archive=null)
            {
                string local=Path.Combine(sandbox,Guid.NewGuid().ToString("N"));
                Home=Path.Combine(local,"ViceVisor");
                Stock=Path.Combine(local,@"AmericasLauncher\sources\vodka\target\release");
                Active=Path.Combine(Home,"runtime");
                Marker=Path.Combine(Active,"vice-visor-local.txt");
                Put(Active,"vodka.exe",Lib);
                Put(Stock,"vodka.exe",Lib);
                Put(Active,"vice-visor-local.txt",Notice);
                Archive=archive??Zip(Lib,true);
                Packages=new[] {
                    new Package("Core","Direct",false,Site,null,
                        new Member("core/core.dll",Pin(Lib),"bin/core.dll"),
                        new Member("core/license.txt",Pin(Notice),"license.txt")),
                    new Package("ZIP","Archive",false,Site+"/pack.zip",Pin(Archive),
                        new Member("sdk/private.dll",Pin(Lib),"bin/entry.dll"),
                        new Member("sdk/notice.txt",Pin(Notice),"notice.txt")),
                    new Package("Addon","Optional",true,Site,null,
                        new Member("extra.dll",Pin(Lib),"bin/extra.dll"))
                };
                Fetch=delegate(string url,Stream output,long limit) {
                    byte[] data=url==Site+"/pack.zip" ? Archive :
                        url==Site+"/license.txt" ? Notice :
                        url==Site+"/bin/core.dll" || url==Site+"/bin/extra.dll" ? Lib : null;
                    if (data==null) throw new InvalidDataException("Unexpected fixture request.");
                    output.Write(data,0,data.Length);
                };
            }

            internal static void Put(string folder,string name,byte[] contents)
            {
                string path=Path.Combine(folder,name);
                Directory.CreateDirectory(Path.GetDirectoryName(path));
                File.WriteAllBytes(path,contents);
            }

            internal Store Open()
            {
                return new Store(Home,Packages,delegate { return Playing; },Lock,
                    delegate(string address,Stream output,long limit) {
                        Requests.Add(address);
                        Fetch(address,output,limit);
                    });
            }

            internal void Clean()
            {
                Assert(Directory.GetFiles(Home,"*.part",SearchOption.AllDirectories).Length==0,"Staging files left behind");
            }
        }

        private static void Manifest()
        {
            var catalog=RuntimeFiles.Catalog;
            Assert(catalog.Length==10,"Expected ten packages");
            var destinations=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            for(int i=0;i<catalog.Length;i++)
            {
                var p=catalog[i];
                Assert(p.Optional==(i==3 || i==4 || i==5),"Only RR, INT8 and Frame Warp are optional");
                Assert(RuntimeFiles.Allowed(new Uri(p.Url)),"Unsupported publisher URL");
                if (p.ArchiveSha!=null) Assert(p.ArchiveSha.Length==64,"Missing archive pin");
                foreach(var file in p.Files)
                {
                    Assert(destinations.Add(file.Name),"Duplicate destination");
                    Assert(file.Sha.Length==64 && file.Sha.Trim("0123456789ABCDEF".ToCharArray())=="","Invalid file pin");
                }
            }
            Assert(destinations.Count==37 && destinations.Contains("dlss-int8/dlssg_sm86.dll"),"Missing private files or licenses");
            Assert(catalog[5].Files.Length==1 && catalog[5].Files[0].Name=="dlss/nvngx_latewarp.dll",
                "The optional Frame Warp library belongs in the DLSS folder");
            foreach(string address in new[]{"http://github.com/x","https://github.com.evil.test/x","https://accounts@github.com/x",
                "https://api.nuget.org:444/x","file:///C:/x","https://notgithubusercontent.com/x"})
                Assert(!RuntimeFiles.Allowed(new Uri(address)),"Unsafe redirect");
            Assert(RuntimeFiles.Allowed(new Uri("https://release-assets.githubusercontent.com/file")),"Valid release host");
            foreach(string name in new[]{"/outside.dll","../bad.dll",@"a\..\bad.dll","file:stream","a//b","a./b"})
                Reject(delegate { new Member(name,Pin(Lib)); },"Unsafe destination");
            using(var input=new MemoryStream(Lib))
            using(var output=new MemoryStream())
                Reject(delegate { RuntimeFiles.Copy(input,output,Lib.Length-1); },"Bounded download");
        }

        private static void Happy(string root)
        {
            var f=new Fixture(root);
            var store=f.Open();
            Assert(RuntimeFiles.Runner(f.Home)==Path.Combine(f.Active,"vodka.exe"),"Private runtime");
            var rows=store.Scan();
            Assert(rows[0].CanInstall && rows[2].Optional && f.Requests.Count==0,"Read-only scan");
            Fixture.Put(f.Stock,"core/core.dll",Lib);
            Fixture.Put(f.Stock,"core/license.txt",Notice);
            rows=store.Install(0);
            Assert(rows[0].Ready && !rows[1].Ready && f.Requests.Count==0,"Offline stock import");
            Fixture.Put(f.Stock,"sdk/private.dll",Notice);
            rows=store.Install();
            Assert(rows[0].Ready && rows[1].Ready && !rows[2].Ready,"Bulk skips optional packages");
            Assert(f.Requests.Count==1 && f.Requests[0]==Site+"/pack.zip","One verified ZIP, discard wrong local bytes");
            Assert(!File.Exists(Path.Combine(f.Active,"other.dll")) && !File.Exists(Path.Combine(f.Home,"other.dll")),"Ignore unrelated entries");
            Assert(store.Install(2)[2].Ready && f.Requests.Count==2,"Optional direct download");
            Assert(store.Install()[2].Ready && f.Requests.Count==2,"No requests for installed packages");
            File.Delete(f.Marker);
            Assert(RuntimeFiles.Runner(f.Home)==Path.Combine(f.Stock,"vodka.exe"),"Stock selection");
            Reject(delegate { store.Install(); },"Do not retarget an existing operation");
            Assert(f.Open().Install(2)[2].Ready && f.Requests.Count==2,"Verified import into stock");
            f.Clean();
            var all=new Fixture(root);
            rows=all.Open().Install(-1,true);
            Assert(rows[0].Ready && rows[1].Ready && rows[2].Ready && all.Requests.Count==4,
                "Explicit opt-in covers optional packages in the same bulk operation");
            all.Clean();
        }

        private static void Preserve(string root)
        {
            var f=new Fixture(root);
            Fixture.Put(f.Active,"core/core.dll",Notice);
            Fixture.Put(f.Active,"mods/personal.dll",Notice);
            var rows=f.Open().Install(0);
            Assert(rows[0].Status=="Custom" && !rows[0].CanInstall && f.Requests.Count==0,"Custom library protected");
            Assert(Pin(File.ReadAllBytes(Path.Combine(f.Active,"core/core.dll")))==Pin(Notice)
                && !File.Exists(Path.Combine(f.Active,"core/license.txt")),"Skip the whole custom package");
            Fixture.Put(f.Active,"core/core.dll",Lib);
            Assert(f.Open().Scan()[0].Status=="Incomplete","Missing notice");
            Assert(f.Open().Install(0)[0].Ready && f.Requests.Count==1 && f.Requests[0]==Site+"/license.txt","Only fetch missing notice");
            Assert(Pin(File.ReadAllBytes(Path.Combine(f.Active,"mods/personal.dll")))==Pin(Notice),"Unrelated mod preserved");
            Fixture.Put(f.Active,"sdk",Notice);
            Assert(f.Open().Install(1)[1].Status=="Blocked" && f.Requests.Count==1,"File in place of package folder");
            File.Delete(Path.Combine(f.Active,"vodka.exe"));
            Assert(f.Open().Scan()[0].Status=="Blocked","Missing runner blocks the scan");
            Reject(delegate { f.Open().Install(); },"Missing runner must not be synthesized");
            f.Clean();
        }

        private static void Integrity(string root)
        {
            foreach(var bad in new[]{ Zip(Notice,true), Zip(Lib,false), null })
            {
                var f=new Fixture(root,bad);
                if (bad==null)
                    f.Fetch=delegate(string url,Stream output,long cap) { output.Write(Notice,0,Notice.Length); };
                var row=f.Open().Install(1)[1];
                Assert(!row.Ready && row.Status=="Failed" && row.CanInstall,"Archive hash, missing or bad member");
                Assert(!Directory.Exists(Path.Combine(f.Active,"sdk")),"No partial ZIP install");
                f.Clean();
            }
            var direct=new Fixture(root);
            direct.Fetch=delegate(string url,Stream output,long cap) { output.Write(Lib,0,Lib.Length); };
            var failed=direct.Open().Install(0)[0];
            Assert(failed.Status=="Failed" && direct.Requests.Count==2,"Reject incorrect second file");
            Assert(!Directory.Exists(Path.Combine(direct.Active,"core")),"No partial direct install");
            direct.Clean();
        }

        private static void Guards(string root)
        {
            var f=new Fixture(root);
            using(var claim=new Mutex(true,f.Lock))
                Reject(delegate { f.Open().Install(); },"Shared launch lock");
            f.Playing=true;
            Assert(!f.Open().Scan()[0].CanInstall,"Disable actions while playing");
            Reject(delegate { f.Open().Install(); },"Game is running");
            Assert(f.Requests.Count==0,"No writes or downloads while blocked");
            f.Playing=false;
            var fetch=f.Fetch;
            f.Fetch=delegate(string address,Stream output,long cap) {
                fetch(address,output,cap);
                f.Playing=true;
            };
            Reject(delegate { f.Open().Install(2); },"Game launched during download");
            Assert(!File.Exists(Path.Combine(f.Active,"extra.dll")),"No write during play");
            f.Playing=false;
            f.Fetch=delegate(string address,Stream output,long cap) {
                fetch(address,output,cap);
                Fixture.Put(f.Active,"extra.dll",Notice);
            };
            Assert(f.Open().Install(2)[2].Status=="Custom","Detect a file created after the scan");
            Assert(Pin(File.ReadAllBytes(Path.Combine(f.Active,"extra.dll")))==Pin(Notice),"No overwrite during race");
            f.Fetch=delegate(string address,Stream output,long cap) {
                fetch(address,output,cap);
                File.Delete(f.Marker);
            };
            Reject(delegate { f.Open().Install(1); },"Marker changed during download");
            Assert(!Directory.Exists(Path.Combine(f.Active,"sdk")),"No retargeting during a download");
            f.Clean();
        }

        private static void Graphics(string root)
        {
            string dir=Directory.CreateDirectory(Path.Combine(root,"game runtime")).FullName;
            string dlss=Directory.CreateDirectory(Path.Combine(dir,"dlss")).FullName;
            string fsr=Directory.CreateDirectory(Path.Combine(dir,"fsr")).FullName;
            var packages=new[] {
                new Package("DLSS","",false,Site,null,new Member("dlss/nvngx_dlss.dll",Pin(Lib))),
                new Package("RR","",true,Site,null,new Member("dlss/nvngx_dlssd.dll",Pin(Lib))),
                new Package("FSR","",false,Site,null,new Member("fsr/loader.dll",Pin(Lib)),
                    new Member("fsr/upscaler.dll",Pin(Lib)))
            };
            var plan=new System.Diagnostics.ProcessStartInfo { WorkingDirectory=dir, UseShellExecute=false };
            var env=plan.EnvironmentVariables;
            env.Clear();
            RuntimeFiles.ConfigureGraphics(plan,packages);
            Assert(env.Count==0,"Empty folders must not change launch");
            File.WriteAllBytes(Path.Combine(dlss,"nvngx_dlss.dll"),Lib);
            File.WriteAllBytes(Path.Combine(fsr,"loader.dll"),Lib);
            RuntimeFiles.ConfigureGraphics(plan,packages);
            Assert(env.Count==1 && env["LARP_DLSS_PATH"]==dlss,"DLSS needs no RR. Skip incomplete FSR.");
            env.Clear();
            File.WriteAllBytes(Path.Combine(dlss,"nvngx_dlssd.dll"),Notice);
            File.WriteAllBytes(Path.Combine(fsr,"upscaler.dll"),Lib);
            RuntimeFiles.ConfigureGraphics(plan,packages);
            Assert(env.Count==1 && env["LARP_FSR_PATH"]==fsr,"Skip altered DLSS without blocking FSR");
            File.WriteAllBytes(Path.Combine(dlss,"nvngx_dlssd.dll"),Lib);
            env.Clear();
            RuntimeFiles.ConfigureGraphics(plan,packages);
            Assert(env.Count==2 && env["LARP_DLSS_PATH"]==dlss && env["LARP_FSR_PATH"]==fsr,
                "Verified runtime paths only, no FPS or frame generation locks");
            env["LARP_DLSS_PATH"]="override";
            RuntimeFiles.ConfigureGraphics(plan,packages);
            Assert(env.Count==2 && env["LARP_DLSS_PATH"]=="override","Preserve explicit overrides");
        }

        public static void Main()
        {
            string root=Directory.CreateDirectory(Path.Combine(Path.GetTempPath(),"vv-runtime-"+Guid.NewGuid().ToString("N"))).FullName;
            try
            {
                Manifest();
                Graphics(root);
                Happy(root);
                Preserve(root);
                Integrity(root);
                Guards(root);
                Console.WriteLine("Runtime files passed "+checks+" offline checks.");
            }
            finally { Directory.Delete(root,true); }
        }
    }
}
