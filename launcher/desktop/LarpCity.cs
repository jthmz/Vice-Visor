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

namespace ViceVisorMods
{
    // Separate runtime. The caller holds the same launch lock as regular Play.
    internal static class LarpCity
    {
        internal const string Version="1.3.1";
        internal static readonly string[] Vendors={"NVIDIA","AMD","Intel Arc"};

        // Immutable Windows FULL assets from github.com/larpcity/larp/releases/tag/v1.3.1.
        // The final pin covers all retained files, including shaders and runtime DLLs.
        private sealed class Release
        {
            internal readonly int Asset,Bytes;
            internal readonly string Archive,Engine,Files;
            internal Release(int asset,int bytes,string archive,string engine,string files)
            { Asset=asset; Bytes=bytes; Archive=archive; Engine=engine; Files=files; }
        }
        private static readonly Release[] Releases={
            new Release(867031183,133940605,
                "646510D49837CAD8B7EFC6ADB5B48A7E1ABCAD36DA95A07BEE05CDE66E6DD7A8",
                "8E0461E4868939D031B71E47AA9490D1A5B1C22535F41941280DB9664EA2DA96",
                "17853B41F65BF69E848EF8A99C7AB196244E9D634FD550EB291D95F3E3205EA9"),
            new Release(867031177,134476888,
                "CC0A6FC2A5E7551D432A38A36B60C4F24F2ACA9F9630CE2B7064AAB55F50FA50",
                "A50D13ED91163236030E2C72CCB65831ED09431790933973930877D6AFB95B96",
                "BEA3B9D885988CF22C22AFDAD9AF86681DF535A01EA9EBA689DE653F3942C891"),
            new Release(867031182,135903790,
                "165A771190C5693CEB1F7D63743F861CF1EE8E04FFA4935EBC94BC4F14E17E2B",
                "26D887C986B60BEC49E82927C2AFB868598262F0E07A77C381A0245FC2275969",
                "4A4BA3A7AE1AF01383268F0BAA339E90F9E8311A97148DF282206CFC02F1D603")
        };

        internal static string Root(string home) { return Path.Combine(home,"larpcity","Larp"); }

        private static void CheckPath(string path)
        {
            for(string p=Path.GetFullPath(path);p!=null;p=Path.GetDirectoryName(p))
            {
                try {
                    if((File.GetAttributes(p)&FileAttributes.ReparsePoint)!=0)
                        throw new InvalidDataException("LarpCity folders and files cannot use links.");
                }
                catch(FileNotFoundException) { }
                catch(DirectoryNotFoundException) { }
            }
        }

        private static string Hex(byte[] hash) { return BitConverter.ToString(hash).Replace("-",""); }

        // Never follow a link while checking the installation or cleaning a private stage.
        private static IEnumerable<string> Files(string folder)
        {
            foreach(string path in Directory.EnumerateFileSystemEntries(folder)) {
                FileAttributes flags=File.GetAttributes(path);
                if((flags&FileAttributes.ReparsePoint)!=0)
                    throw new InvalidDataException("Linked files or folders detected in LarpCity.");
                if((flags&FileAttributes.Directory)==0) yield return path;
                else foreach(string file in Files(path)) yield return file;
            }
        }

        private static int Verify(string root,bool launching)
        {
            CheckPath(root);
            if(!Directory.Exists(root)) return File.Exists(root) ? -2 : -1;
            string bin=Path.Combine(root,"bin");
            CheckPath(bin);
            var files=new List<string>{"BUILD.txt","LICENSE.txt"};
            foreach(string file in Files(bin)) {
                if(files.Count>=350) return -2;
                files.Add(file.Substring(root.Length+1).Replace('\\','/'));
            }
            // Refuse extra libraries in the working directory. Save and cache
            // contents are mutable and not part of the package fingerprint.
            foreach(string path in Directory.EnumerateFileSystemEntries(root)) {
                CheckPath(path);
                string name=Path.GetFileName(path);
                if(Directory.Exists(path)) {
                    if(name=="bin") continue;
                    if(name!="data" && name!="cache" && name!="logs") return -2;
                    if(launching) foreach(string unused in Files(path)) { }
                } else if(name!="BUILD.txt" && name!="LICENSE.txt" && name!="controls.ini") return -2;
            }
            files.Sort(StringComparer.Ordinal);
            string exe=null;
            long total=0;
            var manifest=new StringBuilder();
            using(var sha=SHA256.Create()) {
                foreach(string relative in files) {
                    using(var stream=File.OpenRead(Path.Combine(root,relative))) {
                        if(stream.Length>67108864 || (total+=stream.Length)>268435456) return -2;
                        string digest=Hex(sha.ComputeHash(stream));
                        if(relative=="bin/larp.exe") exe=digest;
                        manifest.Append(relative).Append('=').Append(digest).Append('\n');
                    }
                }
                string pin=Hex(sha.ComputeHash(Encoding.UTF8.GetBytes(manifest.ToString())));
                for(int i=0;i<Releases.Length;i++)
                    if(Releases[i].Engine==exe && Releases[i].Files==pin) return i;
            }
            return -2;
        }

        internal static int Installed(string home)
        {
            try { return Verify(Path.GetFullPath(Root(home)),false); }
            catch(InvalidDataException) { return -2; }
            catch(UnauthorizedAccessException) { return -2; }
            catch(IOException) { return -2; }
        }

        private static Release Prepare(string home,int vendor)
        {
            if(vendor<0 || vendor>=Releases.Length) throw new ArgumentOutOfRangeException("vendor");
            string root=Root(home);
            CheckPath(root);
            if(Directory.Exists(root) || File.Exists(root))
                throw new IOException("A LarpCity folder or file already exists. Nothing was replaced.");
            Directory.CreateDirectory(home);
            return Releases[vendor];
        }

        private static void Copy(Stream input,Stream output,long expected,Action<string> progress)
        {
            byte[] buffer=new byte[65536];
            long count=0;
            int percent=0,n;
            while((n=input.Read(buffer,0,buffer.Length))>0) {
                count+=n;
                if(count>expected) throw new InvalidDataException("LarpCity file exceeds its expected size.");
                output.Write(buffer,0,n);
                if(progress!=null && count*100/expected>=percent+5) {
                    percent=(int)(count*100/expected);
                    progress("Downloading LarpCity   "+percent+"%");
                }
            }
            if(count!=expected) throw new InvalidDataException("Incomplete LarpCity file.");
        }

        private static void Download(Release release,Stream output,Action<string> progress)
        {
            ServicePointManager.SecurityProtocol|=SecurityProtocolType.Tls12;
            using(var client=new HttpClient(new HttpClientHandler { AllowAutoRedirect=false,UseCookies=false })) {
                client.DefaultRequestHeaders.UserAgent.ParseAdd("ViceVisor-Desktop/1.0");
                client.DefaultRequestHeaders.Accept.ParseAdd("application/octet-stream");
                var url=new Uri("https://api.github.com/repos/larpcity/larp/releases/assets/"+release.Asset);
                for(int hop=0;hop<4;hop++) {
                    using(var response=client.GetAsync(url,HttpCompletionOption.ResponseHeadersRead).GetAwaiter().GetResult()) {
                        if(response.StatusCode==HttpStatusCode.OK) {
                            using(var input=response.Content.ReadAsStreamAsync().GetAwaiter().GetResult()) {
                                if(input.CanTimeout) input.ReadTimeout=90000;
                                Copy(input,output,release.Bytes,progress);
                            }
                            return;
                        }
                        var next=response.Headers.Location;
                        if((int)response.StatusCode<300 || (int)response.StatusCode>=400 || next==null)
                            throw new IOException("GitHub could not supply LarpCity (HTTP "+(int)response.StatusCode+").");
                        url=new Uri(url,next);
                        if(url.Scheme!="https" || !url.IsDefaultPort || url.UserInfo!="" ||
                           (url.Host!="release-assets.githubusercontent.com" && url.Host!="objects.githubusercontent.com"))
                            throw new InvalidDataException("Unexpected release download location.");
                    }
                }
                throw new IOException("Too many GitHub redirects.");
            }
        }

        internal static void Install(string home,int vendor,Action<string> progress)
        {
            Release release=Prepare(home,vendor);
            string zip=Path.Combine(home,"larpcity-"+Guid.NewGuid().ToString("N")+".zip");
            bool created=false;
            try {
                using(var output=new FileStream(zip,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {
                    created=true;
                    Download(release,output,progress);
                }
                InstallArchive(home,vendor,zip,progress);
            } finally {
                if(created && File.Exists(zip)) { CheckPath(zip); File.Delete(zip); }
            }
        }

        // Only the pinned runtime, shaders, build receipt and license. Skip
        // all scripts, utilities, old options and the optional setup files.
        private const string Keep=@"\A(?:BUILD\.txt|LICENSE\.txt|bin/(?:larp\.exe|(?:(?:D3D12|fsr|dlss)/)?[a-zA-Z0-9_-]+\.dll|shader-replace/(?:[a-z0-9-]+/)*[a-zA-Z0-9_.-]+\.(?:dxil|views|interface)))\z";

        private static void Extract(ZipArchive archive,string stage)
        {
            var seen=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            long total=0;
            foreach(var entry in archive.Entries) {
                int kind=(entry.ExternalAttributes>>16)&0xf000;
                if(!entry.FullName.StartsWith("Larp/",StringComparison.Ordinal) ||
                   (kind!=0 && kind!=0x8000) || (entry.ExternalAttributes&(int)FileAttributes.ReparsePoint)!=0 ||
                   entry.Length<0 || entry.Length>67108864 || (total+=entry.Length)>268435456)
                    throw new InvalidDataException("Unexpected file in the LarpCity archive.");
                string name=entry.FullName.Substring(5);
                if(!Regex.IsMatch(name,Keep)) continue;
                string path=Path.GetFullPath(Path.Combine(stage,name));
                if(!path.StartsWith(stage+"\\",StringComparison.OrdinalIgnoreCase) || !seen.Add(path))
                    throw new InvalidDataException("Unsafe or duplicate LarpCity file.");
                CheckPath(path);
                Directory.CreateDirectory(Path.GetDirectoryName(path));
                using(var source=entry.Open())
                using(var file=new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                    Copy(source,file,entry.Length,null);
            }
        }

        internal static void InstallArchive(string home,int vendor,string zip,Action<string> progress)
        {
            Release release=Prepare(home,vendor);
            CheckPath(zip);
            string root=Path.GetFullPath(Root(home));
            string stage=Path.Combine(Path.GetDirectoryName(root),".install-"+Guid.NewGuid().ToString("N"));
            if(progress!=null) progress("Verifying the official "+Vendors[vendor]+" download…");
            using(var input=File.OpenRead(zip))
            using(var sha=SHA256.Create()) {
                if(input.Length!=release.Bytes || Hex(sha.ComputeHash(input))!=release.Archive)
                    throw new InvalidDataException("The archive does not match the official LarpCity "+Version+" "+Vendors[vendor]+" release.");
                input.Position=0;
                if(progress!=null) progress("Preparing a separate LarpCity folder…");
                CheckPath(stage);
                if(File.Exists(stage) || Directory.Exists(stage)) throw new IOException("Staging folder already exists.");
                Directory.CreateDirectory(stage);
                try {
                    using(var archive=new ZipArchive(input,ZipArchiveMode.Read,true)) Extract(archive,stage);
                    if(Verify(stage,false)!=vendor) throw new InvalidDataException("LarpCity installation verification failed.");
                    CheckPath(root);
                    Directory.Move(stage,root);
                } finally {
                    if(Directory.Exists(stage)) {
                        CheckPath(stage);
                        foreach(string unused in Files(stage)) { }
                        Directory.Delete(stage,true);
                    }
                }
            }
        }

        internal static ProcessStartInfo Plan(string home,string game,bool seriesS)
        {
            string root=Path.GetFullPath(Root(home));
            int vendor=Verify(root,true);
            if(vendor<0) throw new InvalidDataException("Install or check LarpCity before playing.");
            string title=Path.GetFullPath(game);
            if(!String.Equals(Path.GetFileName(title),"game_scarlett_master.exe",StringComparison.OrdinalIgnoreCase) ||
               !File.Exists(title) || title.StartsWith(root+"\\",StringComparison.OrdinalIgnoreCase))
                throw new InvalidDataException("Check the original game path in Americas Launcher.");
            foreach(string folder in new[]{"cache","data","logs"}) Directory.CreateDirectory(Path.Combine(root,folder));
            string bin=Path.Combine(root,"bin");
            var start=new ProcessStartInfo(Path.Combine(bin,"larp.exe"),
                "run \""+title+"\" --execute"+(seriesS ? " --console series-s" : "")+" -- -skipToIIS") {
                WorkingDirectory=root,UseShellExecute=false,CreateNoWindow=true,
                RedirectStandardOutput=true,RedirectStandardError=true
            };
            var env=start.EnvironmentVariables;
            foreach(string key in new List<string>(AsKeys(env)))
                if(key.StartsWith("LARP_",StringComparison.OrdinalIgnoreCase) ||
                   key.StartsWith("VICE_VISOR_",StringComparison.OrdinalIgnoreCase) ||
                   key.StartsWith("VISE_",StringComparison.OrdinalIgnoreCase))
                    env.Remove(key);
            env["LARP_CACHE_DIR"]=Path.Combine(root,"cache");
            env["LARP_DATA_DIR"]=Path.Combine(root,"data");
            env["LARP_DLSS_PATH"]=Path.Combine(bin,"dlss");
            env["LARP_FSR_PATH"]=Path.Combine(bin,"fsr");
            env["LARP_DS_TRIGGERS"]="1";
            env["LARP_PROMPTS"]="auto";
            env["LARP_NO_MODS"]="1";
            if(vendor==2) env["LARP_D3D12_DRED"]="1";
            return start;
        }

        private static IEnumerable<string> AsKeys(System.Collections.Specialized.StringDictionary env)
        {
            foreach(string key in env.Keys) yield return key;
        }
    }
}
