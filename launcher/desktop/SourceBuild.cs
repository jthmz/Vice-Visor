using System;
using System.Diagnostics;
using System.IO;
using System.Security.Cryptography;
using System.Text;

namespace ViceVisorMods
{
    // Called on a worker after the user has explicitly approved a local tree.
    // Cargo and build scripts execute code. This isolates outputs, not code.
    internal static class SourceBuild
    {
        private const string PluginScript=@"scripts\build-vice-visor-plugin.ps1";
        private static readonly string[] Files={
            ".larp-root","Cargo.toml","Cargo.lock","rust-toolchain.toml",
            @".cargo\config.toml",PluginScript
        };
        private static readonly string[] Folders={
            "apps","crates","shaders","third-party",@"plugins\vice-visor"
        };

        private static string Local(string path)
        {
            if(String.IsNullOrWhiteSpace(path) || path.Length<3 || path[1]!=':' ||
               (path[2]!='\\' && path[2]!='/') || path.IndexOf(':',2)>=0)
                throw new IOException("Choose a local Windows folder with a drive letter.");
            string full=Path.GetFullPath(path);
            if(full.Length<=3 || new DriveInfo(full.Substring(0,3)).DriveType==DriveType.Network)
                throw new IOException("Choose a local folder, not a drive root or network location.");
            return full.TrimEnd('\\');
        }

        private static bool Within(string folder,string root)
        {
            return (folder+"\\").StartsWith(root+"\\",StringComparison.OrdinalIgnoreCase);
        }

        private static void Plain(string path)
        {
            if((File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0)
                throw new IOException("Choose a local copy without links or junctions: "+path);
        }

        private static void CheckPath(string path)
        {
            for(string p=path;p!=null;p=Path.GetDirectoryName(p))
                if(Directory.Exists(p) || File.Exists(p)) Plain(p);
        }

        private static void Require(string root,string name)
        {
            string file=Path.Combine(root,name);
            if(!File.Exists(file))
                throw new InvalidDataException("Choose the Vice Visor source folder. Missing "+name+".");
            CheckPath(file);
        }

        internal static void Validate(string source)
        {
            string root=Local(source);
            if(!Directory.Exists(root)) throw new DirectoryNotFoundException("Source folder not found.");
            foreach(string name in Files) Require(root,name);
            foreach(string name in new[]{@"apps\larp\src\main.rs",@"apps\larp\build.rs",
                @"crates\larp-hle\src\settings\visor.rs",@"plugins\vice-visor\plugin.cpp",
                @"shaders\replace\README.md",@"third-party\libdeflate-1.27\libdeflate.h"})
                Require(root,name);
        }

        private static string CacheId(string path)
        {
            using(var hash=SHA256.Create())
                return BitConverter.ToString(hash.ComputeHash(Encoding.UTF8.GetBytes(path.ToUpperInvariant())),0,8).Replace("-","");
        }

        private static void CopyInput(string source,string target)
        {
            Plain(source);
            File.Copy(source,target);
            File.SetAttributes(target,FileAttributes.Normal);
        }

        // Both apps/larp/build.rs and the plugin script write to target beside
        // their sources even with CARGO_TARGET_DIR and -OutputDir. Snapshot the
        // inputs into private scratch space. Never copy a checkout's toolchain,
        // build products, games, configs, mods or .git directory.
        private static void CopyTree(string source,string target)
        {
            Plain(source);
            Directory.CreateDirectory(target);
            foreach(string file in Directory.EnumerateFiles(source))
            {
                string name=Path.GetFileName(file);
                switch(Path.GetExtension(name).ToLowerInvariant())
                {
                    case ".rs": case ".toml": case ".c": case ".cpp": case ".h": case ".hpp":
                    case ".hlsl": case ".hlsli": case ".interface": case ".views": case ".rgba":
                    case ".bin": case ".mk": case ".md": case ".txt": case "":
                        CopyInput(file,Path.Combine(target,name));
                        break;
                }
            }
            foreach(string sub in Directory.EnumerateDirectories(source))
            {
                string name=Path.GetFileName(sub);
                if(name.StartsWith(".",StringComparison.Ordinal) ||
                   name.Equals("target",StringComparison.OrdinalIgnoreCase)) continue;
                CopyTree(sub,Path.Combine(target,name));
            }
        }

        private static string Cargo(string source,string builds)
        {
            var root=Environment.GetEnvironmentVariable("CARGO_HOME");
            if(String.IsNullOrEmpty(root))
                root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),".cargo");
            string cargo=Path.Combine(Local(root),@"bin\cargo.exe");
            if(!File.Exists(cargo) || Within(cargo,source) || Within(cargo,builds))
                throw new FileNotFoundException("Install Rust with rustup or set CARGO_HOME to a local Rust installation outside the source and builds folders.");
            return cargo;
        }

        private static ProcessStartInfo Command(string exe,string args,string work,string cache,string cargo,string source)
        {
            var info=new ProcessStartInfo(exe,args) {
                WorkingDirectory=work, CreateNoWindow=true, UseShellExecute=false,
                RedirectStandardOutput=true,RedirectStandardError=true,RedirectStandardInput=true
            };
            var env=info.EnvironmentVariables;
            // A dashboard launched from PowerShell 7 may inherit incompatible
            // modules. The plugin builds with Windows PowerShell's own cmdlets.
            if(String.Equals(Path.GetFileName(exe),"powershell.exe",StringComparison.OrdinalIgnoreCase))
                env["PSModulePath"]=Path.Combine(Path.GetDirectoryName(exe),"Modules");
            env["CARGO_TARGET_DIR"]=Path.Combine(cache,"cargo");
            env.Remove("CARGO_BUILD_TARGET");
            env.Remove("CARGO_BUILD_BUILD_DIR");
            env["NoDefaultCurrentDirectoryInExePath"]="1";
            string path=Environment.SystemDirectory+";"+Path.GetDirectoryName(cargo);
            foreach(string entry in (env["PATH"] ?? "").Split(';'))
            {
                string dir=entry.Trim().Trim('"');
                if(dir.Length<3 || dir[1]!=':' || dir[2]!='\\' || !Directory.Exists(dir)) continue;
                string full=Path.GetFullPath(dir).TrimEnd('\\');
                if(full.Length>2 && !Within(full,source) && !Within(full,cache)) path+=";"+full;
            }
            env["PATH"]=path;
            return info;
        }

        internal static void Run(ProcessStartInfo info,TextWriter log)
        {
            using(var process=new Process { StartInfo=info })
            {
                // Cargo writes progress to stderr. Drain both pipes even if the
                // log fills its volume. Never throw on a process event thread.
                Exception failed=null;
                DataReceivedEventHandler write=delegate(object sender,DataReceivedEventArgs e) {
                    if(e.Data==null) return;
                    lock(log)
                    {
                        if(failed!=null) return;
                        try { log.WriteLine(e.Data); }
                        catch(IOException error) { failed=error; }
                    }
                };
                process.OutputDataReceived+=write;
                process.ErrorDataReceived+=write;
                if(!process.Start()) throw new IOException("Could not start "+info.FileName);
                process.StandardInput.Close();
                process.BeginOutputReadLine();
                process.BeginErrorReadLine();
                process.WaitForExit();
                if(failed!=null) throw failed;
                if(process.ExitCode!=0)
                    throw new IOException(Path.GetFileName(info.FileName)+" failed with exit code "+process.ExitCode+".");
            }
        }

        private static void CheckBinary(string path,bool plugin)
        {
            Plain(path);
            using(var r=new BinaryReader(File.OpenRead(path)))
            {
                var s=r.BaseStream;
                if(s.Length>=64 && r.ReadUInt16()==0x5a4d)
                {
                    s.Position=60;
                    uint offset=r.ReadUInt32();
                    if(offset>=64 && offset<=s.Length-26)
                    {
                        s.Position=offset;
                        if(r.ReadUInt32()==0x4550 && r.ReadUInt16()==0x8664)
                        {
                            s.Position=offset+22;
                            if(((r.ReadUInt16()&0x2000)!=0)==plugin && r.ReadUInt16()==0x20b) return;
                        }
                    }
                }
            }
            throw new InvalidDataException("Expected a Windows x64 "+(plugin?"plugin":"runner")+" at "+path);
        }

        internal static string Build(string source,string home,Action<string> progress)
        {
            return Build(source,home,progress,Run);
        }

        // Injectable executor lets the offline tests exercise staging and failure
        // paths without compiling the runner, installing tools or using a network.
        internal static string Build(string source,string home,Action<string> progress,Action<ProcessStartInfo,TextWriter> run)
        {
            Validate(source);
            source=Local(source);
            string builds=Path.Combine(Local(home),"builds");
            if(Within(builds,source) || Within(source,builds))
                throw new IOException("Choose a checkout separate from the launcher builds folder.");
            string cargo=Cargo(source,builds);
            string ps=Path.Combine(Environment.SystemDirectory,@"WindowsPowerShell\v1.0\powershell.exe");
            if(!File.Exists(ps)) throw new FileNotFoundException("Windows PowerShell 5.1 is required.");
            string cache=Path.Combine(builds,"cache-"+CacheId(source));
            CheckPath(cache);
            Directory.CreateDirectory(cache);
            string id=DateTime.Now.ToString("yyyyMMdd-HHmmss")+"-"+Guid.NewGuid().ToString("N").Substring(0,10);
            string result=Path.Combine(builds,id),logPath=result+".log";
            string work=Path.Combine(cache,"work");
            // A forced shutdown can leave scratch files behind. Never reuse
            // or recursively remove a directory from an earlier invocation.
            if(Directory.Exists(work)) work+="-"+id;
            string pair=Path.Combine(work,"pair"),mods=Path.Combine(pair,"mods");
            string runner=Path.Combine(cache,@"cargo\release\vodka.exe");
            CheckPath(runner);
            using(var log=new StreamWriter(new FileStream(logPath,FileMode.CreateNew,FileAccess.Write,FileShare.Read)))
            {
                log.AutoFlush=true;
                log.WriteLine("Vice Visor local preview: "+source);
                try
                {
                    using(var guard=new FileStream(Path.Combine(cache,"building.lock"),FileMode.OpenOrCreate,FileAccess.Write,FileShare.None))
                    {
                        if(Directory.Exists(work)) throw new IOException("Build workspace already exists.");
                        Directory.CreateDirectory(work);
                        Plain(work);
                        try
                        {
                            if(progress!=null) progress("Copying build inputs to a private workspace...");
                            foreach(string file in Files)
                            {
                                string dest=Path.Combine(work,file);
                                Directory.CreateDirectory(Path.GetDirectoryName(dest));
                                CopyInput(Path.Combine(source,file),dest);
                            }
                            foreach(string folder in Folders)
                                CopyTree(Path.Combine(source,folder),Path.Combine(work,folder));
                            string args="build --locked --release -p larp --bin vodka";
                            if(progress!=null) progress("Building the Windows runner. See "+logPath);
                            log.WriteLine(cargo+" "+args);
                            // Cargo re-exports even a fresh cached executable.
                            // Never accept a prior result if a tool produces none.
                            CheckPath(runner);
                            if(File.Exists(runner)) File.Delete(runner);
                            run(Command(cargo,args,work,cache,cargo,source),log);
                            CheckPath(runner);
                            CheckBinary(runner,false);
                            Directory.CreateDirectory(mods);
                            File.Copy(runner,Path.Combine(pair,"vodka.exe"));
                            if(progress!=null) progress("Building the story plugin. See "+logPath);
                            args="-NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File \""+
                                 Path.Combine(work,PluginScript)+"\" -OutputDir \""+mods+"\"";
                            log.WriteLine(ps+" "+args);
                            run(Command(ps,args,work,cache,cargo,source),log);
                            CheckBinary(Path.Combine(mods,"ViceVisor.asi"),true);
                            Directory.Move(pair,result);
                            log.WriteLine("Built "+result);
                        }
                        finally
                        {
                            // Only this invocation's newly created private copy.
                            if(Directory.Exists(work))
                            {
                                CheckPath(work);
                                Directory.Delete(work,true);
                            }
                        }
                    }
                }
                catch(Exception ex)
                {
                    log.WriteLine(ex);
                    throw new IOException(ex.Message+Environment.NewLine+"Build log: "+logPath);
                }
            }
            File.Move(logPath,Path.Combine(result,"build.log"));
            return result;
        }
    }
}
