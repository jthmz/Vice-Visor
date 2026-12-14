using System;
using System.Diagnostics;
using System.IO;
using ViceVisorMods;

internal static class SourceBuildTests
{
    private static int checks;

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

    public static int Main(string[] args)
    {
        string dir=Path.Combine(Path.GetTempPath(),"vv-src-"+Guid.NewGuid().ToString("N").Substring(0,12));
        string home=Path.Combine(dir,"Home & User's (1)"), source=Path.Combine(dir,"Source & (test)");
        string builds=Path.Combine(home,"builds"), cargoHome=Path.Combine(dir,"Rust");
        string oldHome=Environment.GetEnvironmentVariable("CARGO_HOME");
        string oldPath=Environment.GetEnvironmentVariable("PATH");
        try
        {
            Directory.CreateDirectory(dir);
            Put(cargoHome,@"bin\cargo.exe");
            Environment.SetEnvironmentVariable("CARGO_HOME",cargoHome);
            Environment.SetEnvironmentVariable("PATH",source+";.;"+oldPath);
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
            foreach(string file in new[]{".larp-root","Cargo.toml","Cargo.lock","rust-toolchain.toml",
                @".cargo\config.toml",@"scripts\build-vice-visor-plugin.ps1",@"plugins\vice-visor\plugin.cpp",
                @"apps\larp\src\main.rs",@"apps\larp\build.rs",@"crates\larp-hle\src\settings\visor.rs",
                @"shaders\replace\README.md",@"third-party\libdeflate-1.27\libdeflate.h"})
                Put(source,file);
            SourceBuild.Validate(source);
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
                string cache=p.EnvironmentVariables["CARGO_TARGET_DIR"];
                Check(target==null || target==cache,"Reuse this checkout's Cargo cache");
                target=cache;
                Check(cache.StartsWith(builds+"\\"),"Output location");
                if((calls++%2)==0)
                {
                    Check(p.FileName==Path.Combine(cargoHome,@"bin\cargo.exe"),"Absolute rustup proxy");
                    Check(p.Arguments=="build --locked --release -p larp --bin vodka","Locked release command");
                    Check(!Directory.Exists(Path.Combine(work,"target")),"No old build products");
                    Check(File.Exists(Path.Combine(work,@"apps\larp\src\main.rs")),"Runner source");
                    Put(work,@"target\shader-replace\fixture.dxil");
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
                    Binary(Path.Combine(mods,"ViceVisor.asi"),true);
                    log.WriteLine("fixture plugin");
                }
            };
            int progress=0;
            string a=SourceBuild.Build(source,home,delegate(string s){progress++;},fake);
            string b=SourceBuild.Build(source,home,null,fake);
            Check(a!=b && calls==4 && progress>=2,"Unique outputs and progress");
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
                SourceBuild.Build(source,home,null,delegate(ProcessStartInfo p,TextWriter log) {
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
            if(Directory.Exists(dir)) Directory.Delete(dir,true);
        }
    }
}
