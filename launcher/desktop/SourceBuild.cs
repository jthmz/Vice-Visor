using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Net.Http;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;

namespace ViceVisorMods
{
    // The VODKA project and Vice Visor publish on independent schedules.
    // This is advisory metadata only. No asset URLs or executable paths
    // from this feed can enter the signed updater or the source builder.
    internal static class VodkaRelease
    {
        private const string Api="https://api.github.com/repos/skuza-oss/vodka/releases/latest";
        private const string Tags="https://github.com/skuza-oss/vodka/releases/tag/v";
        private const int Limit=256*1024;

        internal static string Notes(Version version)
        {
            if(version==null || version.Build<0 || version.Revision>=0) throw new ArgumentException("Invalid VODKA version.");
            return Tags+version;
        }

        // Use the designated stable release, never a development branch,
        // the highest tag or a prerelease. Only accept canonical vX.Y.Z.
        internal static Version Latest(Func<string,int,byte[]> fetch=null)
        {
            if(fetch==null) fetch=SourceFetch.Fetch;
            byte[] bytes=fetch(Api,Limit);
            if(bytes==null || bytes.Length==0 || bytes.Length>Limit)
                throw new InvalidDataException("Invalid VODKA release response.");
            var json=new JavaScriptSerializer { MaxJsonLength=Limit,RecursionLimit=12 };
            try
            {
                var release=json.DeserializeObject(new UTF8Encoding(false,true).GetString(bytes)) as Dictionary<string,object>;
                object draft,preview,tag,url;
                if(release!=null && release.TryGetValue("draft",out draft) && Object.Equals(draft,false) &&
                    release.TryGetValue("prerelease",out preview) && Object.Equals(preview,false) &&
                    release.TryGetValue("tag_name",out tag) && release.TryGetValue("html_url",out url))
                {
                    string name=tag as string;
                    Version v;
                    if(name!=null && name.Length<=17 && name.StartsWith("v",StringComparison.Ordinal) &&
                        Version.TryParse(name.Substring(1),out v) && v.Build>=0 && v.Revision<0 &&
                        "v"+v==name && url as string==Notes(v)) return v;
                }
            }
            catch(ArgumentException ex) { throw new InvalidDataException("Invalid VODKA release response.",ex); }
            catch(InvalidOperationException ex) { throw new InvalidDataException("Invalid VODKA release response.",ex); }
            throw new InvalidDataException("GitHub did not return a stable VODKA release.");
        }
    }

    // A source snapshot is not a signed install. Resolve main once, then pin
    // the ZIP and its root to that exact commit. Download never runs any code.
    internal static class SourceFetch
    {
        private const string Ref="https://api.github.com/repos/jthmz/Vice-Visor/git/ref/heads/main";
        private const string Archive="https://codeload.github.com/jthmz/Vice-Visor/zip/";
        private const int MaxRef=16384, MaxZip=64*1024*1024, MaxFiles=8192;
        private const long MaxFile=32*1024*1024, MaxTotal=384*1024*1024;

        internal static byte[] Fetch(string url,int limit)
        {
            ServicePointManager.SecurityProtocol|=SecurityProtocolType.Tls12;
            using(var client=new HttpClient(new HttpClientHandler { AllowAutoRedirect=false,UseCookies=false }))
            {
                client.DefaultRequestHeaders.UserAgent.ParseAdd("ViceVisor-Desktop/1.0");
                client.MaxResponseContentBufferSize=limit;
                client.Timeout=TimeSpan.FromSeconds(limit==MaxZip ? 150 : 15);
                if(limit!=MaxZip)
                    client.DefaultRequestHeaders.CacheControl=new System.Net.Http.Headers.CacheControlHeaderValue { NoCache=true };
                using(var response=client.GetAsync(url).GetAwaiter().GetResult())
                {
                    if(response.StatusCode!=HttpStatusCode.OK)
                        throw new IOException("GitHub did not return the requested data (HTTP "+(int)response.StatusCode+"). Try again later.");
                    return response.Content.ReadAsByteArrayAsync().GetAwaiter().GetResult();
                }
            }
        }

        private static string Commit(string sha)
        {
            if(!Regex.IsMatch(sha ?? "",@"\A[0-9a-f]{40}\z"))
                throw new InvalidDataException("GitHub returned an invalid commit for Vice Visor.");
            return sha;
        }

        internal static string Latest() { return Latest(Fetch); }
        internal static string Latest(Func<string,int,byte[]> fetch)
        {
            byte[] bytes=fetch(Ref,MaxRef);
            if(bytes==null || bytes.Length>MaxRef) throw new InvalidDataException("Invalid GitHub response.");
            var json=new JavaScriptSerializer { MaxJsonLength=MaxRef,RecursionLimit=6 };
            try
            {
                var value=json.DeserializeObject(Encoding.UTF8.GetString(bytes)) as Dictionary<string,object>;
                object name,record,type,sha;
                if(value!=null && value.TryGetValue("ref",out name) && name as string=="refs/heads/main" &&
                   value.TryGetValue("object",out record))
                {
                    var head=record as Dictionary<string,object>;
                    if(head!=null && head.TryGetValue("type",out type) && type as string=="commit" &&
                       head.TryGetValue("sha",out sha)) return Commit(sha as string);
                }
            }
            catch(ArgumentException ex) { throw new InvalidDataException("Invalid GitHub response.",ex); }
            throw new InvalidDataException("GitHub did not return a commit for Vice Visor main.");
        }

        internal static string Download(string home,string commit,Action<string> log)
        {
            return Download(home,commit,log,Fetch);
        }

        internal static string Download(string home,string commit,Action<string> log,Func<string,int,byte[]> fetch)
        {
            string parent=Path.Combine(SourceBuild.Local(home),"sources");
            SourceBuild.CheckPath(parent);
            string id=Commit(commit).Substring(0,12)+"-"+Guid.NewGuid().ToString("N").Substring(0,12);
            string work=Path.Combine(parent,".partial-"+id), result=Path.Combine(parent,id);
            if(log!=null) log("Downloading Vice Visor main at "+commit+"…");
            byte[] bytes=fetch(Archive+commit,MaxZip);
            if(bytes==null || bytes.Length==0 || bytes.Length>MaxZip)
                throw new InvalidDataException("Unexpected source download size.");
            if(log!=null) log("Checking the download and unpacking a new copy…");
            SourceBuild.CheckPath(work);
            if(Directory.Exists(work)) throw new IOException("Download folder already exists.");
            Directory.CreateDirectory(work);
            try
            {
                SourceBuild.CheckPath(work);
                using(var input=new MemoryStream(bytes,false))
                using(var zip=new ZipArchive(input,ZipArchiveMode.Read))
                    Extract(zip,"Vice-Visor-"+commit+"/",work);
                SourceBuild.Validate(work);
                Directory.Move(work,result);
            }
            finally
            {
                if(Directory.Exists(work))
                {
                    SourceBuild.CheckPath(work);
                    Directory.Delete(work,true);
                }
            }
            if(log!=null) log("Source ready in "+result);
            return result;
        }

        private static bool UnsafeName(string part)
        {
            return part.Length==0 || part.EndsWith(".",StringComparison.Ordinal) ||
                part.EndsWith(" ",StringComparison.Ordinal) || part.IndexOfAny(Path.GetInvalidFileNameChars())>=0 ||
                part.Equals(".git",StringComparison.OrdinalIgnoreCase) || part.Contains("~") ||
                Regex.IsMatch(part.Split('.')[0].TrimEnd(),@"\A(CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|COM[1-9¹²³]|LPT[1-9¹²³])\z",
                    RegexOptions.IgnoreCase|RegexOptions.CultureInvariant);
        }

        private static void Extract(ZipArchive zip,string prefix,string root)
        {
            if(zip.Entries.Count>MaxFiles) throw new InvalidDataException("Too many files in the source archive.");
            var seen=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            var buffer=new byte[65536];
            long total=0;
            foreach(var entry in zip.Entries)
            {
                bool dir=entry.FullName.EndsWith("/",StringComparison.Ordinal);
                int kind=(entry.ExternalAttributes>>16)&0xf000;
                if(!entry.FullName.StartsWith(prefix,StringComparison.Ordinal) ||
                   entry.FullName.Contains("\\") || (kind!=0 && kind!=(dir ? 0x4000 : 0x8000)) ||
                   (entry.ExternalAttributes&(int)FileAttributes.ReparsePoint)!=0 ||
                   (dir && entry.Length!=0) || entry.Length<0 || entry.Length>MaxFile ||
                   (total+=entry.Length)>MaxTotal)
                    throw new InvalidDataException("Unexpected file or size in Vice Visor source archive.");
                if(entry.FullName==prefix) continue;
                string name=entry.FullName.Substring(prefix.Length);
                if(dir) name=name.Substring(0,name.Length-1);
                foreach(string part in name.Split('/'))
                    if(UnsafeName(part)) throw new InvalidDataException("Invalid source file name.");
                string path=Path.GetFullPath(Path.Combine(root,name));
                if(!path.StartsWith(root+"\\",StringComparison.OrdinalIgnoreCase) || !seen.Add(path))
                    throw new InvalidDataException("Unsafe or duplicate source file.");
                SourceBuild.CheckPath(path);
                Directory.CreateDirectory(dir ? path : Path.GetDirectoryName(path));
                if(dir) continue;
                using(var from=entry.Open())
                using(var to=new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                {
                    long left=entry.Length;
                    int n;
                    while((n=from.Read(buffer,0,buffer.Length))!=0)
                    {
                        if((left-=n)<0) throw new InvalidDataException("Source file exceeds its declared length.");
                        to.Write(buffer,0,n);
                    }
                    if(left!=0) throw new InvalidDataException("Incomplete source file.");
                }
            }
        }
    }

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
        private const string ArcticModel=@"e-moto\models\xe-pro-r.vvbike";
        private static readonly string[] BikeModels={
            @"e-moto\models\light-bee-x.vvbike",@"e-moto\models\ultra-bee.vvbike",
            @"e-moto\models\volta-72.vvbike",@"e-moto\models\ember-mx.vvbike",ArcticModel
        };

        internal static string Local(string path)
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

        internal static void CheckPath(string path)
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

        // Early runners read models at runtime. Published four-bike sources
        // predate the Arctic include. Only stage allowlisted embedded models.
        private static IEnumerable<string> BuildFiles(string root)
        {
            foreach(string name in Files) yield return name;
            string pack=Path.Combine(root,@"crates\larp-gpu\src\emoto\pack.rs");
            if(!File.Exists(pack)) yield break;
            CheckPath(pack);
            if(new FileInfo(pack).Length>32*1024*1024)
                throw new InvalidDataException("Unexpected size for the E-Moto source file.");
            bool bundled=false,arctic=false;
            string include=ArcticModel.Replace('\\','/')+"\"";
            foreach(string line in File.ReadLines(pack))
            {
                if(!line.Contains("e-moto/models/")) continue;
                bundled=true;
                if(line.Contains(include)) { arctic=true; break; }
            }
            if(!bundled) yield break;
            foreach(string name in BikeModels)
            {
                if(name==ArcticModel && !arctic) continue;
                string path=Path.Combine(root,name);
                CheckPath(path);
                var model=new FileInfo(path);
                if(!model.Exists || model.Length==0)
                    throw new InvalidDataException("Missing or empty E-Moto model: "+name+
                        ". Choose Update source to download a complete copy, then Build again.");
                yield return name;
            }
        }

        internal static void Validate(string source)
        {
            string root=Local(source);
            if(!Directory.Exists(root)) throw new DirectoryNotFoundException("Source folder not found.");
            foreach(string name in BuildFiles(root)) Require(root,name);
            foreach(string name in new[]{@"apps\larp\src\main.rs",@"apps\larp\build.rs",
                @"crates\larp-hle\src\settings\visor.rs",@"plugins\vice-visor\plugin.cpp",
                @"shaders\replace\README.md",@"third-party\libdeflate-1.27\libdeflate.h"})
                Require(root,name);
        }

        internal static Version ParseEngine(string value)
        {
            Version v;
            return Version.TryParse(value,out v) && v.Build>=0 && v.Revision<0 &&
                v.ToString()==value && value.Length<=16 ? v : null;
        }

        // Read the engine package, never the workspace or a dependency.
        internal static Version SourceEngine(string folder)
        {
            string file=Path.Combine(folder,@"apps\larp\Cargo.toml");
            CheckPath(file);
            var info=new FileInfo(file);
            if(!info.Exists || info.Length>65536) return null;
            bool package=false;
            foreach(string line in File.ReadLines(file))
            {
                if(line.TrimStart().StartsWith("[")) package=Regex.IsMatch(line,@"^\s*\[package\]\s*(?:#.*)?$");
                if(!package) continue;
                Match match=Regex.Match(line,"^\\s*version\\s*=\\s*\"([0-9.]+)\"\\s*(?:#.*)?$");
                if(match.Success) return ParseEngine(match.Groups[1].Value);
            }
            return null;
        }

        // Keep a distinct, informational label in the separate output. It
        // must never double as the installed Play stamp or a signed receipt.
        internal const string BuildStamp="test-engine.txt";
        private static string Digest(string path)
        {
            CheckPath(path);
            using(var s=File.OpenRead(path))
            using(var sha=SHA256.Create())
                return BitConverter.ToString(sha.ComputeHash(s)).Replace("-","");
        }

        private static void StampBuild(string pair,Version engine)
        {
            if(engine==null) return;
            string runner=Digest(Path.Combine(pair,"vodka.exe"));
            string plugin=Digest(Path.Combine(pair,@"mods\ViceVisor.asi"));
            using(var writer=new StreamWriter(new FileStream(Path.Combine(pair,BuildStamp),
                FileMode.CreateNew,FileAccess.Write,FileShare.None)))
            {
                writer.WriteLine(engine);
                writer.WriteLine(runner);
                writer.WriteLine(plugin);
            }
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
                    case ".cbvs": case ".srvs": case ".tsrvs": case ".tuavs":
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

        // Build.rs generates these in the fresh snapshot even when Cargo
        // reuses compiled crates. Never take replacements from the cache.
        private static void CopyShaders(string source,string target,bool variant=false)
        {
            CheckPath(source);
            int compiled=0;
            foreach(string file in Directory.EnumerateFiles(source))
            {
                switch(Path.GetExtension(file).ToLowerInvariant())
                {
                    case ".dxil": compiled++; break;
                    case ".views": case ".interface": case ".cbvs": case ".srvs":
                    case ".tsrvs": case ".tuavs": break;
                    default: continue;
                }
                Plain(file);
                if(new FileInfo(file).Length==0) throw new InvalidDataException("Empty shader file: "+file);
                Directory.CreateDirectory(target);
                File.Copy(file,Path.Combine(target,Path.GetFileName(file)));
            }
            if(compiled==0) throw new InvalidDataException("No compiled shaders found beside this build.");
            string alternate=Path.Combine(source,"nvidia-od");
            if(!variant && Directory.Exists(alternate))
                CopyShaders(alternate,Path.Combine(target,"nvidia-od"),true);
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
            bool plugin=String.Equals(Path.GetFileName(exe),"powershell.exe",StringComparison.OrdinalIgnoreCase);
            if(plugin)
                env["PSModulePath"]=Path.Combine(Path.GetDirectoryName(exe),"Modules");
            env["CARGO_TARGET_DIR"]=Path.Combine(cache,"cargo");
            if(String.IsNullOrWhiteSpace(env["CARGO_BUILD_JOBS"])) env["CARGO_BUILD_JOBS"]="2";
            env.Remove("CARGO_BUILD_TARGET");
            env.Remove("CARGO_BUILD_BUILD_DIR");
            env["NoDefaultCurrentDirectoryInExePath"]="1";
            string path=Environment.SystemDirectory;
            // VS2019's VsDevCmd calls vswhere.exe by name from the installer
            // folder. Give only the plugin child that known search path.
            // Never allow tools to resolve from the working directory.
            if(plugin)
            {
                string root=Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);
                if(!String.IsNullOrEmpty(root))
                {
                    string installer=Path.Combine(root,@"Microsoft Visual Studio\Installer");
                    if(!Within(installer,source) && !Within(installer,cache) &&
                       File.Exists(Path.Combine(installer,"vswhere.exe"))) path+=";"+installer;
                }
            }
            path+=";"+Path.GetDirectoryName(cargo);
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

        // Keep the full log on disk. The UI only receives short batches, even
        // when stdout and stderr produce thousands of lines in one burst.
        private sealed class BuildLog : TextWriter
        {
            private readonly TextWriter file;
            private readonly Action<string> progress;
            private readonly StringBuilder batch=new StringBuilder();
            private readonly Stopwatch timer=Stopwatch.StartNew();
            private bool first=true,omitted;
            internal BuildLog(TextWriter output,Action<string> report) { file=output; progress=report; }
            public override Encoding Encoding { get { return file.Encoding; } }
            public override void WriteLine(string line)
            {
                lock(this)
                {
                    file.WriteLine(line);
                    if(progress==null || String.IsNullOrEmpty(line)) return;
                    if(batch.Length+line.Length+2<=4096) batch.AppendLine(line);
                    else omitted=true;
                    if(first || timer.ElapsedMilliseconds>=120) Flush();
                }
            }
            public override void Flush()
            {
                lock(this)
                {
                    file.Flush();
                    if(batch.Length==0 && !omitted) return;
                    if(omitted) batch.AppendLine("… See the build log for the complete output.");
                    progress(batch.ToString().TrimEnd());
                    batch.Clear();
                    first=omitted=false;
                    timer.Restart();
                }
            }
            protected override void Dispose(bool disposing)
            {
                if(disposing) Flush();
                base.Dispose(disposing);
            }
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
                        catch(Exception error) { failed=error; }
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
                            foreach(string file in BuildFiles(source))
                            {
                                string dest=Path.Combine(work,file);
                                Directory.CreateDirectory(Path.GetDirectoryName(dest));
                                CopyInput(Path.Combine(source,file),dest);
                            }
                            foreach(string folder in Folders)
                                CopyTree(Path.Combine(source,folder),Path.Combine(work,folder));
                            // Validate what Cargo will actually read. A complete download
                            // alone does not prove that the scratch copy is complete.
                            Validate(work);
                            if(File.Exists(Path.Combine(work,BikeModels[0])))
                            {
                                string count=File.Exists(Path.Combine(work,ArcticModel)) ? "five" : "four";
                                string message="All "+count+" E-Moto models are in the build folder.";
                                log.WriteLine(message);
                                if(progress!=null) progress(message);
                            }
                            Version engine=SourceEngine(work);
                            string args="build --locked --release -p larp --bin vodka";
                            if(progress!=null) progress("Building the Windows runner. See "+logPath);
                            log.WriteLine(cargo+" "+args);
                            // Cargo re-exports even a fresh cached executable.
                            // Never accept a prior result if a tool produces none.
                            CheckPath(runner);
                            if(File.Exists(runner)) File.Delete(runner);
                            using(var stream=new BuildLog(log,progress))
                                run(Command(cargo,args,work,cache,cargo,source),stream);
                            CheckPath(runner);
                            CheckBinary(runner,false);
                            Directory.CreateDirectory(mods);
                            File.Copy(runner,Path.Combine(pair,"vodka.exe"));
                            CopyShaders(Path.Combine(work,@"target\shader-replace"),Path.Combine(pair,"shader-replace"));
                            if(progress!=null) progress("Building the story plugin. See "+logPath);
                            args="-NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File \""+
                                 Path.Combine(work,PluginScript)+"\" -OutputDir \""+mods+"\"";
                            log.WriteLine(ps+" "+args);
                            using(var stream=new BuildLog(log,progress))
                                run(Command(ps,args,work,cache,cargo,source),stream);
                            CheckBinary(Path.Combine(mods,"ViceVisor.asi"),true);
                            StampBuild(pair,engine);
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
