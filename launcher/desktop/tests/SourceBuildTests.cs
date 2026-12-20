using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Text;
using ViceVisorMods;

internal static class SourceBuildTests
{
    private static int checks;
    private static readonly string[] Inputs={
        ".larp-root","Cargo.toml","Cargo.lock","rust-toolchain.toml",
        @".cargo\config.toml",@"scripts\build-vice-visor-plugin.ps1",@"plugins\vice-visor\plugin.cpp",
        @"apps\larp\src\main.rs",@"apps\larp\build.rs",@"crates\larp-hle\src\settings\visor.rs",
        @"shaders\replace\README.md",@"third-party\libdeflate-1.27\libdeflate.h"
    };
    private static readonly string[] Sidecars={"cbvs","srvs","tsrvs","tuavs","views","interface"};
    private const string Pack=@"crates\larp-gpu\src\emoto\pack.rs";
    private const string Embedded="include_bytes!(\"../../../../e-moto/models/light-bee-x.vvbike\")";
    private const string EmbeddedArctic="include_bytes!(\"../../../../e-moto/models/xe-pro-r.vvbike\")";
    private const string Arctic=@"e-moto\models\xe-pro-r.vvbike";
    private static readonly string[] Models={
        @"e-moto\models\light-bee-x.vvbike",@"e-moto\models\ultra-bee.vvbike",
        @"e-moto\models\volta-72.vvbike",@"e-moto\models\ember-mx.vvbike"
    };
    private static readonly string[] SharedHeaders={
        "jason.hpp","jason_items.hpp","jason_looks.hpp","story_cash.hpp","marina.hpp"
    };
    private const string Commit="a12f892391abcd12345678ab1234567890abcdef";
    private const string Prefix="Vice-Visor-"+Commit+"/";

    private static void Check(bool ok,string message)
    {
        if(!ok) throw new Exception(message);
        checks++;
    }

    private static string Fails(Action action)
    {
        try { action(); }
        catch(IOException ex) { checks++; return ex.Message; }
        catch(InvalidDataException ex) { checks++; return ex.Message; }
        throw new Exception("Expected validation or build failure.");
    }

    private static void Put(string root,string name)
    {
        string path=Path.Combine(root,name);
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        File.WriteAllText(path,"test");
    }

    private static void Binary(string path,bool plugin)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        using(var writer=new BinaryWriter(File.Create(path)))
        {
            writer.Write((ushort)0x5a4d);
            writer.BaseStream.Position=60;
            writer.Write(64);
            writer.Write(0x4550);
            writer.Write((ushort)0x8664);
            writer.BaseStream.Position=86;
            writer.Write((ushort)(plugin ? 0x2002 : 2));
            writer.Write((ushort)0x20b);
        }
    }

    private static byte[] Archive(Action<ZipArchive> extra=null,bool complete=true)
    {
        using(var stream=new MemoryStream())
        {
            using(var zip=new ZipArchive(stream,ZipArchiveMode.Create,true))
            {
                zip.CreateEntry(Prefix);
                zip.CreateEntry(Prefix+".cargo/");
                if(complete)
                    foreach(string file in Inputs)
                        using(var writer=new StreamWriter(zip.CreateEntry(Prefix+file.Replace('\\','/')).Open()))
                            writer.Write("source");
                if(extra!=null) extra(zip);
            }
            return stream.ToArray();
        }
    }

    private static void FetchChecks(string home)
    {
        const string stable="{\"tag_name\":\"v0.7.5\",\"prerelease\":false,\"draft\":false,"+
            "\"html_url\":\"https://github.com/skuza-oss/vodka/releases/tag/v0.7.5\","+
            "\"assets\":[{\"browser_download_url\":\"https://example.invalid/ignored.exe\"}]}";
        int requests=0;
        Version upstream=VodkaRelease.Latest(delegate(string url,int max) {
            requests++;
            Check(url=="https://api.github.com/repos/skuza-oss/vodka/releases/latest" && max<=262144,
                "Official stable VODKA endpoint only");
            return Encoding.UTF8.GetBytes(stable);
        });
        Check(upstream==new Version(0,7,5) && requests==1 &&
            VodkaRelease.Notes(upstream)=="https://github.com/skuza-oss/vodka/releases/tag/v0.7.5",
            "Resolve VODKA release metadata only, never a package or installer");
        Check(VodkaRelease.Latest(delegate { return Encoding.UTF8.GetBytes(stable.Replace("0.7.5","0.7.6")); })
            ==new Version(0,7,6),"A newer stable is detected independently of the active engine");
        foreach(string bad in new[]{"{}",stable.Replace("skuza-oss","other"),
            stable.Replace("\"draft\":false","\"draft\":true"),
            stable.Replace("\"prerelease\":false","\"prerelease\":true"),
            stable.Replace("\"prerelease\":false","\"prerelease\":\"false\""),
            stable.Replace("\"prerelease\":false,",""),stable.Replace("v0.7.5","0.7.5"),
            stable.Replace("v0.7.5","v0.7.5-rc1"),stable.Replace("v0.7.5","v00.7.5"),
            stable.Replace("v0.7.5","v0.7.5.1"),stable.Replace("v0.7.5","v0.7"),
            stable.Replace("v0.7.5","v0.7.5/other"),stable.Replace("tag/v0.7.5","tag/v0.7.4")})
            Fails(delegate { VodkaRelease.Latest(delegate { return Encoding.UTF8.GetBytes(bad); }); });
        Fails(delegate { VodkaRelease.Latest(delegate { return new byte[262145]; }); });
        Fails(delegate { VodkaRelease.Latest(delegate { throw new IOException("offline"); }); });
        Check(VodkaRelease.Latest(delegate { return Encoding.UTF8.GetBytes(stable.Replace("0.7.5","0.7.10")); })
            >upstream,"VODKA version comparisons are numeric");

        string json="{\"ref\":\"refs/heads/main\",\"object\":{\"type\":\"commit\",\"sha\":\""+Commit+"\"}}";
        string head=SourceFetch.Latest(delegate(string url,int max) {
            Check(url=="https://api.github.com/repos/jthmz/Vice-Visor/git/ref/heads/main" && max<=65536,
                "Fixed main endpoint");
            return Encoding.UTF8.GetBytes(json);
        });
        Check(head==Commit,"Resolve full commit");
        foreach(string bad in new[]{"{}",json.Replace("main","other"),json.Replace("commit","tag"),
            json.Replace(Commit,"abcd"),json.Replace(Commit,Commit+"/../")})
            Fails(delegate { SourceFetch.Latest(delegate { return Encoding.UTF8.GetBytes(bad); }); });
        Fails(delegate { SourceFetch.Download(home,"main",null,delegate { throw new Exception("invalid request"); }); });
        string sources=Path.Combine(home,"sources");
        Check(!Directory.Exists(sources),"No worktree on invalid reference");
        Func<string,int,byte[]> fetch=delegate(string url,int max) {
            Check(url=="https://codeload.github.com/jthmz/Vice-Visor/zip/"+Commit && max<=67108864,
                "Exact commit archive endpoint");
            return Archive();
        };
        string log="";
        string first=SourceFetch.Download(home,head,delegate(string s){log+=s;},fetch);
        Check(log.Contains(head) && log.Contains(first) && Path.GetDirectoryName(first)==sources,"Report downloaded source");
        SourceBuild.Validate(first);
        File.WriteAllText(Path.Combine(first,"Cargo.toml"),"user changes");
        string second=SourceFetch.Download(home,head,null,fetch);
        Check(first!=second && File.ReadAllText(Path.Combine(first,"Cargo.toml"))=="user changes" &&
            File.ReadAllText(Path.Combine(second,"Cargo.toml"))=="source","Do not overwrite another download");
        foreach(string name in new[]{"some-other-root/file",Prefix+"../escape",Prefix+"a/../../escape",
            Prefix+"a\\..\\escape",Prefix+"/absolute",Prefix+"C:/file",Prefix+".git/config",Prefix+"nul.txt",
            Prefix+"file:stream",Prefix+"name. /item",Prefix+"file//nested",Prefix+"CARGO.TOML"})
            Fails(delegate { SourceFetch.Download(home,head,null,delegate {
                return Archive(delegate(ZipArchive z){ z.CreateEntry(name); });
            }); });
        foreach(int flags in new[]{unchecked((int)0xa1ff0000),(int)FileAttributes.ReparsePoint})
            Fails(delegate { SourceFetch.Download(home,head,null,delegate {
                return Archive(delegate(ZipArchive z){ z.CreateEntry(Prefix+"link").ExternalAttributes=flags; });
            }); });
        Fails(delegate { SourceFetch.Download(home,head,null,delegate { return Archive(null,false); }); });
        // An archive for the newer renderer needs the entire bundled lineup.
        Fails(delegate { SourceFetch.Download(home,head,null,delegate {
            return Archive(delegate(ZipArchive z) {
                using(var writer=new StreamWriter(z.CreateEntry(Prefix+Pack.Replace('\\','/')).Open()))
                    writer.Write(Embedded);
            });
        }); });
        Fails(delegate { SourceFetch.Download(home,head,null,delegate { return new byte[10]; }); });
        Fails(delegate { SourceFetch.Download(home,head,null,delegate {
            return Archive(delegate(ZipArchive z) {
                for(int i=0;i<8192;i++) z.CreateEntry(Prefix+"extra"+i);
            });
        }); });
        Fails(delegate { SourceFetch.Download(home,head,null,delegate {
            return Archive(delegate(ZipArchive z) {
                using(var oversize=z.CreateEntry(Prefix+"oversize").Open())
                {
                    byte[] page=new byte[65536];
                    for(int i=0;i<513;i++) oversize.Write(page,0,page.Length);
                }
            });
        }); });
        Check(!File.Exists(Path.Combine(sources,"escape")) && Directory.GetFileSystemEntries(sources).Length==2,
            "No escaped or failed download left behind");
    }

    public static int Main(string[] args)
    {
        string dir=Path.Combine(Path.GetTempPath(),"vv-src-"+Guid.NewGuid().ToString("N").Substring(0,12));
        string home=Path.Combine(dir,"Home & User's (1)"), source=Path.Combine(dir,"Source & (test)");
        string builds=Path.Combine(home,"builds"), cargoHome=Path.Combine(dir,"Rust");
        string oldHome=Environment.GetEnvironmentVariable("CARGO_HOME");
        string oldPath=Environment.GetEnvironmentVariable("PATH");
        string oldJobs=Environment.GetEnvironmentVariable("CARGO_BUILD_JOBS");
        try
        {
            Directory.CreateDirectory(dir);
            Put(cargoHome,@"bin\cargo.exe");
            Environment.SetEnvironmentVariable("CARGO_HOME",cargoHome);
            Environment.SetEnvironmentVariable("PATH",source+";.;"+oldPath);
            Environment.SetEnvironmentVariable("CARGO_BUILD_JOBS",null);
            FetchChecks(home);
            Put(home,@"runtime\vodka.exe");
            Put(home,@"runtime\mods\ViceVisor.asi");
            Put(source,@"cargo.exe");
            Put(source,@"powershell.exe");
            Put(source,@"apps\larp\build.exe");
            Put(source,@"target\readme.txt");
            Fails(delegate { SourceBuild.Validate(@"..\source"); });
            Fails(delegate { SourceBuild.Validate(@"\\server\share\checkout"); });
            Fails(delegate { SourceBuild.Validate(@"\\?\C:\drive"); });
            Fails(delegate { SourceBuild.Build(source,home,null); });
            Check(!Directory.Exists(builds),"Invalid selection must not write to home");
            foreach(string file in Inputs) Put(source,file);
            string manifest=Path.Combine(source,@"apps\larp\Cargo.toml");
            File.WriteAllText(manifest,"[package]\nversion = \"0.7.3\"\n[dependencies]\nversion = \"0.0.1\"\n");
            foreach(string suffix in Sidecars) Put(source,@"shaders\replace\fixture."+suffix);
            SourceBuild.Validate(source);
            Put(source,Pack);
            File.WriteAllText(Path.Combine(source,Pack),"read(dir.join(\"light-bee-x.vvbike\"))");
            SourceBuild.Validate(source); // Legacy pack reader, no embedded models.
            foreach(string header in SharedHeaders) Put(source,@"plugins\vice-visor\"+header);
            Put(source,@"e-moto\models\private.vvbike");
            Fails(delegate { SourceBuild.Build(source,source,null); });
            Check(!Directory.Exists(Path.Combine(source,"builds")),"Refuse overlapping paths");
            Environment.SetEnvironmentVariable("CARGO_HOME",source);
            Put(source,@"bin\cargo.exe");
            Fails(delegate { SourceBuild.Build(source,home,null); });
            Environment.SetEnvironmentVariable("CARGO_HOME",cargoHome);

            string target=null;
            int calls=0;
            Action<ProcessStartInfo,TextWriter> fake=delegate(ProcessStartInfo p,TextWriter log)
            {
                string work=p.WorkingDirectory;
                Check(work.StartsWith(builds+"\\",StringComparison.OrdinalIgnoreCase),"Scratch location");
                Check(!p.UseShellExecute && p.CreateNoWindow,"Start tool directly");
                Check(!File.Exists(Path.Combine(work,"cargo.exe")) &&
                    !File.Exists(Path.Combine(work,@"apps\larp\build.exe")) &&
                    !File.Exists(Path.Combine(work,"powershell.exe")),"Omit checkout executables");
                Check(!Directory.Exists(Path.Combine(work,".git")),"Omit VCS");
                Check(!p.EnvironmentVariables["PATH"].Contains(source),"Omit source from PATH");
                Check(p.EnvironmentVariables["NoDefaultCurrentDirectoryInExePath"]=="1","Never search the scratch directory for tools");
                Check(p.EnvironmentVariables["CARGO_BUILD_JOBS"]==(Environment.GetEnvironmentVariable("CARGO_BUILD_JOBS") ?? "2"),
                    "Limit parallelism unless specified");
                string cache=p.EnvironmentVariables["CARGO_TARGET_DIR"];
                Check(target==null || target==cache,"Reuse this checkout's Cargo cache");
                target=cache;
                Check(cache.StartsWith(builds+"\\"),"Output location");
                if((calls++%2)==0)
                {
                    Check(p.FileName==Path.Combine(cargoHome,@"bin\cargo.exe"),"Absolute rustup proxy");
                    Check(p.EnvironmentVariables["PATH"].StartsWith(Environment.SystemDirectory+";"+Path.Combine(cargoHome,"bin"),
                        StringComparison.OrdinalIgnoreCase),"Keep the Cargo search order unchanged");
                    Check(p.Arguments=="build --locked --release -p larp --bin vodka","Locked release command");
                    Check(!Directory.Exists(Path.Combine(work,"target")),"No old build products");
                    Check(File.Exists(Path.Combine(work,@"apps\larp\src\main.rs")),"Runner source");
                    Check(File.Exists(Path.Combine(work,Pack))==File.Exists(Path.Combine(source,Pack)),"Stage the model reader");
                    bool bundled=File.Exists(Path.Combine(source,Pack)) &&
                        File.ReadAllText(Path.Combine(source,Pack)).Contains("e-moto/models/");
                    foreach(string model in Models)
                    {
                        string staged=Path.Combine(work,model);
                        Check(File.Exists(staged)==bundled,"Stage bundled models only: "+model);
                        if(bundled)
                            Check(System.Linq.Enumerable.SequenceEqual(File.ReadAllBytes(staged),
                                File.ReadAllBytes(Path.Combine(source,model))),"Unchanged "+model);
                    }
                    bool arctic=bundled && File.ReadAllText(Path.Combine(source,Pack)).Contains(EmbeddedArctic);
                    Check(File.Exists(Path.Combine(work,Arctic))==arctic,"Stage Arctic only when embedded");
                    if(arctic)
                        Check(System.Linq.Enumerable.SequenceEqual(File.ReadAllBytes(Path.Combine(work,Arctic)),
                            File.ReadAllBytes(Path.Combine(source,Arctic))),"Unchanged Arctic model");
                    Check(!File.Exists(Path.Combine(work,@"e-moto\models\private.vvbike")),"No private models in build");
                    foreach(string header in SharedHeaders)
                    {
                        string path=@"plugins\vice-visor\"+header;
                        Check(File.Exists(Path.Combine(work,path))==File.Exists(Path.Combine(source,path)),"Staged "+header);
                    }
                    foreach(string suffix in Sidecars)
                    {
                        string name=@"shaders\replace\fixture."+suffix;
                        Check(File.Exists(Path.Combine(work,name))==File.Exists(Path.Combine(source,name)),"Staged "+suffix);
                        Put(work,@"target\shader-replace\fixture."+suffix);
                    }
                    Put(work,@"target\shader-replace\fixture.dxil");
                    Put(work,@"target\shader-replace\nvidia-od\alternate.dxil");
                    Put(work,@"target\shader-replace\ignored.exe");
                    Binary(Path.Combine(cache,@"release\vodka.exe"),false);
                    log.WriteLine("fixture runner");
                }
                else
                {
                    string mods=Path.Combine(work,@"pair\mods");
                    Check(p.FileName==Path.Combine(Environment.SystemDirectory,@"WindowsPowerShell\v1.0\powershell.exe"),"System PowerShell");
                    Check(p.Arguments.Contains("-NoProfile") && p.Arguments.EndsWith("-File \""+
                        Path.Combine(work,@"scripts\build-vice-visor-plugin.ps1")+"\" -OutputDir \""+mods+"\""),"Literal script arguments");
                    Check(File.Exists(Path.Combine(work,@"plugins\vice-visor\plugin.cpp")),"Plugin source");
                    string root=Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);
                    string installer=Path.Combine(root,@"Microsoft Visual Studio\Installer");
                    if(!String.IsNullOrEmpty(root) && File.Exists(Path.Combine(installer,"vswhere.exe")))
                        Check(p.EnvironmentVariables["PATH"].StartsWith(Environment.SystemDirectory+";"+installer+";",
                            StringComparison.OrdinalIgnoreCase),"Resolve VS2019's version probe from its installed location");
                    Binary(Path.Combine(mods,"ViceVisor.asi"),true);
                    log.WriteLine("fixture plugin");
                }
            };
            int progress=0;
            var live=new StringBuilder();
            Action<string> report=delegate(string s){progress++; live.AppendLine(s);};
            string a=SourceBuild.Build(source,home,report,fake);
            File.WriteAllText(Path.Combine(source,Pack),Embedded);
            foreach(string model in Models)
            {
                Check(Fails(delegate { SourceBuild.Validate(source); }).Contains(model),"Report missing "+model);
                Put(source,model);
                File.WriteAllBytes(Path.Combine(source,model),new byte[0]);
                string empty=Fails(delegate { SourceBuild.Build(source,home,null,fake); });
                Check(empty.Contains(model) && empty.Contains("Update source"),"Actionable empty model warning");
                File.WriteAllBytes(Path.Combine(source,model),new byte[]{0,255,(byte)model.Length,13,10});
            }
            File.WriteAllText(manifest,"[package]\nversion = \"0.7.5\"\n");
            Environment.SetEnvironmentVariable("CARGO_BUILD_JOBS","1");
            string b=SourceBuild.Build(source,home,null,fake);
            Check(File.ReadAllText(Path.Combine(b,"build.log")).Contains("All four E-Moto models") &&
                !File.ReadAllText(Path.Combine(a,"build.log")).Contains("All four E-Moto models"),
                "Only report bundled bikes after checking the staged copy");
            string[] stamp=File.ReadAllLines(Path.Combine(a,SourceBuild.BuildStamp));
            Check(stamp.Length==3 && stamp[0]=="0.7.3" && stamp[1].Length==64 && stamp[2].Length==64 &&
                File.ReadAllLines(Path.Combine(b,SourceBuild.BuildStamp))[0]=="0.7.5" &&
                !File.Exists(Path.Combine(a,"engine-version.txt")),"Separate labeled test builds preserve their own engine versions");
            Check(a!=b && calls==4 && progress>=2,"Unique outputs and progress");
            File.WriteAllText(Path.Combine(source,Pack),Embedded+"\n"+EmbeddedArctic);
            Check(Fails(delegate { SourceBuild.Validate(source); }).Contains(Arctic),"Report missing Arctic");
            File.WriteAllBytes(Path.Combine(source,Arctic),new byte[0]);
            Check(Fails(delegate { SourceBuild.Validate(source); }).Contains(Arctic),"Reject empty Arctic");
            File.WriteAllBytes(Path.Combine(source,Arctic),new byte[]{5,255,0,13,10});
            string five=SourceBuild.Build(source,home,null,fake);
            Check(File.ReadAllText(Path.Combine(five,"build.log")).Contains("All five E-Moto models"),
                "Report the current five-bike source snapshot");
            // A loose fifth file in a four-bike source tree must never enter the snapshot.
            File.WriteAllText(Path.Combine(source,Pack),Embedded);
            SourceBuild.Build(source,home,null,fake);
            Check(live.ToString().Contains("fixture runner") && live.ToString().Contains("fixture plugin"),"Live build output");
            foreach(string suffix in Sidecars)
                Check(File.Exists(Path.Combine(a,@"shader-replace\fixture."+suffix)),"Staged output "+suffix);
            Check(File.Exists(Path.Combine(a,@"shader-replace\fixture.dxil")) &&
                  File.Exists(Path.Combine(a,@"shader-replace\nvidia-od\alternate.dxil")) &&
                  !File.Exists(Path.Combine(a,@"shader-replace\ignored.exe")),"Only fresh shader files beside runner");
            Check(File.Exists(Path.Combine(a,"vodka.exe")) &&
                  File.Exists(Path.Combine(a,@"mods\ViceVisor.asi")),"Paired artifacts");
            Check(File.ReadAllText(Path.Combine(b,"build.log")).Contains("fixture plugin"),"Build log");
            Check(Directory.GetFiles(Path.Combine(source,"target"),"*",SearchOption.AllDirectories).Length==1,"No mutation of source target");
            Check(File.ReadAllText(Path.Combine(home,@"runtime\vodka.exe"))=="test" &&
                  File.ReadAllText(Path.Combine(home,@"runtime\mods\ViceVisor.asi"))=="test","No auto-install");
            int before=Directory.GetDirectories(builds).Length;
            string error=Fails(delegate { SourceBuild.Build(source,home,null,delegate { }); });
            Check(error.Contains("Build log:") && Directory.GetFiles(builds,"*.log").Length==1,"Stale runner rejected with log");
            Fails(delegate {
                SourceBuild.Build(source,home,null,delegate(ProcessStartInfo p,TextWriter log) {
                    Binary(Path.Combine(p.EnvironmentVariables["CARGO_TARGET_DIR"],@"release\vodka.exe"),false);
                    Put(p.WorkingDirectory,@"target\shader-replace\fixture.views");
                });
            });
            Fails(delegate {
                SourceBuild.Build(source,home,null,delegate(ProcessStartInfo p,TextWriter log) {
                    if(p.FileName.EndsWith("cargo.exe")) fake(p,log);
                    else Binary(Path.Combine(p.WorkingDirectory,@"pair\mods\ViceVisor.asi"),false);
                });
            });
            Check(Directory.GetDirectories(builds).Length==before,"No published partial pair");
            // Execute only this synthetic script to verify argument quoting,
            // pipe draining and nonzero exits under Windows PowerShell 5.1.
            string script=Path.Combine(source,@"scripts\build-vice-visor-plugin.ps1");
            File.WriteAllText(script,"param([string]$OutputDir)\r\n"+
                  "$ErrorActionPreference='Stop'\r\n$null=Get-FileHash -LiteralPath $PSCommandPath -Algorithm SHA256\r\n"+
                "Write-Output ('received '+$OutputDir)\r\n[Console]::Error.WriteLine('fixture error')\r\nexit 23\r\n");
            calls=0;
            string received=null;
            error=Fails(delegate {
                SourceBuild.Build(source,home,report,delegate(ProcessStartInfo p,TextWriter log) {
                    if(p.FileName.EndsWith("cargo.exe")) fake(p,log);
                    else
                    {
                        received="received "+Path.Combine(p.WorkingDirectory,@"pair\mods");
                        SourceBuild.Run(p,log);
                    }
                });
            });
            Check(received!=null && error.Contains("exit code 23"),"PowerShell failure propagated");
            string captured=File.ReadAllText(error.Substring(error.LastIndexOf("Build log: ",StringComparison.Ordinal)+11));
            Check(captured.Contains(received) && captured.Contains("fixture error"),"Both redirected pipes and exact path");
            Check(live.ToString().Contains(received) && live.ToString().Contains("fixture error"),"Both pipes reach progress on failure");
            if(args.Length>0)
            {
                target=null;
                calls=0;
                source=Path.GetFullPath(args[0]);
                Environment.SetEnvironmentVariable("PATH",source+";.;"+oldPath);
                string real=SourceBuild.Build(source,home,null,fake);
                Check(calls==2 && File.Exists(Path.Combine(real,"build.log")),"Real source snapshot with fake tools");
            }
            Console.WriteLine("Source build tests passed ({0} checks, simulated compilers).",checks);
            return 0;
        }
        finally
        {
            Environment.SetEnvironmentVariable("CARGO_HOME",oldHome);
            Environment.SetEnvironmentVariable("PATH",oldPath);
            Environment.SetEnvironmentVariable("CARGO_BUILD_JOBS",oldJobs);
            if(Directory.Exists(dir)) Directory.Delete(dir,true);
        }
    }
}
