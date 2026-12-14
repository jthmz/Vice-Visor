using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;

// The desktop shortcut owns the launch mutex throughout the update and
// game session. Only these two files belong to Vice Visor. No extraction,
// remote commands, downloads from manifest URLs or third-party updates.
internal sealed class Updates
{
    private const string Releases = "https://github.com/jthmz/Vice-Visor/releases/";
    private const string Descriptor = "vice-visor.json";
    private const int MaxDescriptor = 16384;
    private readonly string runner, plugin, home, current, backup, journal, key;
    private readonly Func<string,long,byte[]> fetch;
    private readonly Func<bool> running, probe;

    private sealed class Envelope
    {
        public string payload { get; set; }
        public string signature { get; set; }
    }

    private sealed class Release
    {
        public int schema { get; set; }
        public string version { get; set; }
        public string commit { get; set; }
        public string runnerSha256 { get; set; }
        public string pluginSha256 { get; set; }
        public long runnerBytes { get; set; }
        public long pluginBytes { get; set; }
    }

    internal Updates(string runnerDir, string homeDir, Func<string,long,byte[]> fetch,
                     Func<bool> running, Func<bool> probe, string publicKeyXml)
    {
        this.fetch = fetch;
        this.running = running;
        this.probe = probe;
        this.key = publicKeyXml;
        home = homeDir;
        runner = Path.Combine(runnerDir,"vodka.exe");
        plugin = Path.Combine(runnerDir,"mods","ViceVisor.asi");
        current = Path.Combine(home,"installed.json");
        backup = Path.Combine(home,"previous");
        journal = Path.Combine(home,"update-in-progress");
    }

    internal static Updates ForDesktop(string dir, string home, Func<bool> running)
    {
        using (var input = Assembly.GetExecutingAssembly().GetManifestResourceStream("ReleaseKey.xml"))
        using (var reader = new StreamReader(input))
            return new Updates(dir, home, Fetch, running, delegate {
                var info = new ProcessStartInfo(Path.Combine(dir,"vodka.exe"),"config") {
                    UseShellExecute=false, WorkingDirectory=dir, CreateNoWindow=true
                };
                using (var child=Process.Start(info)) {
                    if (child==null) return false;
                    if (child.WaitForExit(12000)) return child.ExitCode==0;
                    child.Kill();
                    child.WaitForExit(3000);
                    return false;
                }
            },reader.ReadToEnd());
    }

    private static byte[] Fetch(string url, long maximum)
    {
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        using (var client = new HttpClient()) {
            client.DefaultRequestHeaders.UserAgent.ParseAdd("ViceVisor-Desktop/1.0");
            client.Timeout = TimeSpan.FromSeconds(maximum==MaxDescriptor ? 4 : 90);
            // Applies to buffered responses, including chunked transfers.
            client.MaxResponseContentBufferSize=maximum;
            using (var response=client.GetAsync(url).GetAwaiter().GetResult()) {
                if (response.StatusCode==HttpStatusCode.NotFound && maximum==MaxDescriptor)
                    return null;
                response.EnsureSuccessStatusCode();
                if (response.RequestMessage.RequestUri.Scheme!=Uri.UriSchemeHttps)
                    throw new InvalidDataException("Unexpected update redirect.");
                return response.Content.ReadAsByteArrayAsync().GetAwaiter().GetResult();
            }
        }
    }

    private static byte[] ReadLimited(string path, long max, bool allowEmpty=false)
    {
        using (var s=File.OpenRead(path)) {
            if ((!allowEmpty && s.Length==0) || s.Length>max)
                throw new InvalidDataException("Unexpected file size.");
            using (var r=new BinaryReader(s)) return r.ReadBytes((int)s.Length);
        }
    }

    private Release Authenticate(byte[] bytes)
    {
        if (bytes==null || bytes.Length==0 || bytes.Length>MaxDescriptor)
            throw new InvalidDataException("Invalid release descriptor.");
        var json = new JavaScriptSerializer { MaxJsonLength=MaxDescriptor, RecursionLimit=5 };
        var envelope = json.Deserialize<Envelope>(Encoding.UTF8.GetString(bytes));
        var payload = Convert.FromBase64String(envelope.payload);
        var signature = Convert.FromBase64String(envelope.signature);
        using (var rsa = new RSACryptoServiceProvider(new CspParameters(24))) {
            rsa.PersistKeyInCsp=false;
            rsa.FromXmlString(key);
            if (!rsa.VerifyData(payload, "SHA256", signature))
                throw new InvalidDataException("Release signature does not match the publisher.");
        }
        var release = json.Deserialize<Release>(Encoding.UTF8.GetString(payload));
        Version parsed;
        if (release.schema!=1 || !Version.TryParse(release.version,out parsed)
            || parsed.Build<0 || parsed.Revision>=0 || parsed.ToString()!=release.version
            || !Regex.IsMatch(release.commit ?? "",@"\A[a-f0-9]{40}\z")
            || !Regex.IsMatch(release.runnerSha256 ?? "",@"\A[a-fA-F0-9]{64}\z")
            || !Regex.IsMatch(release.pluginSha256 ?? "",@"\A[a-fA-F0-9]{64}\z")
            || release.runnerBytes<1 || release.runnerBytes>134217728
            || release.pluginBytes<1 || release.pluginBytes>33554432)
            throw new InvalidDataException("Unsupported release descriptor.");
        return release;
    }

    private static string Digest(byte[] data)
    {
        using (var hash=SHA256.Create())
            return BitConverter.ToString(hash.ComputeHash(data)).Replace("-","");
    }

    private static void Verify(byte[] bytes,long length,string hash)
    {
        if (bytes==null || bytes.LongLength!=length ||
            !String.Equals(Digest(bytes),hash,StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("Release file check failed.");
    }

    private static void Replace(string path, byte[] data, bool createOnly=false)
    {
        string tmp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
        try {
            using (var stream=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {
                stream.Write(data,0,data.Length);
                stream.Flush(true);
            }
            if (!createOnly && File.Exists(path)) File.Replace(tmp,path,null);
            else File.Move(tmp,path);
        } finally {
            if (File.Exists(tmp)) File.Delete(tmp);
        }
    }

    private void RequireIdle()
    {
        if (running()) throw new InvalidOperationException("Waiting for VODKA to close.");
    }

    internal bool Interrupted { get { return File.Exists(journal); } }

    // A private preview can share the receipt from an older stable install.
    // Only label the active pair as signed when *both* files match it.
    internal string InstalledState()
    {
        if (Interrupted) return "Recovery pending";
        if (!File.Exists(current)) return "No signed receipt";
        var prior=Authenticate(ReadLimited(current,MaxDescriptor));
        if (!File.Exists(runner) || !File.Exists(plugin)) return "Incomplete installation";
        try {
            Verify(ReadLimited(runner,134217728),prior.runnerBytes,prior.runnerSha256);
            Verify(ReadLimited(plugin,33554432),prior.pluginBytes,prior.pluginSha256);
            return "Verified stable "+prior.version;
        } catch (InvalidDataException) { return "Local files differ from "+prior.version; }
    }

    private void SavePrevious(byte[] oldRunner,byte[] oldPlugin,byte[] previous,byte[] next)
    {
        Directory.CreateDirectory(backup);
        Replace(Path.Combine(backup,"vodka.exe"),oldRunner);
        Replace(Path.Combine(backup,"ViceVisor.asi"),oldPlugin);
        Replace(Path.Combine(backup,"installed.json"),previous ?? new byte[0]);
        // Recognize the signed destination even if power fails before installed.json
        // changes. This lets recovery distinguish our plugin from an unrelated file.
        Replace(Path.Combine(backup,"next.json"),next);
        string hashes=Digest(oldRunner)+"\n"+Digest(oldPlugin)+"\n"+Digest(previous ?? new byte[0]);
        Replace(Path.Combine(backup,"hashes.txt"),Encoding.ASCII.GetBytes(hashes));
        // No live files change until a complete recovery set exists.
        Replace(journal,Encoding.ASCII.GetBytes("recover"));
    }

    private static void RestoreFile(string destination,byte[] bytes)
    {
        if (!File.Exists(destination) || Digest(File.ReadAllBytes(destination))!=Digest(bytes))
            Replace(destination,bytes);
    }

    private static void CheckRestorable(string path, byte[] before, long limit, long size, string hash)
    {
        if (!File.Exists(path)) return;
        byte[] data=ReadLimited(path,limit);
        if (Digest(data)!=Digest(before) && (data.LongLength!=size ||
            !String.Equals(Digest(data),hash,StringComparison.OrdinalIgnoreCase)))
            throw new InvalidDataException("Rollback stopped. A local copy of "+Path.GetFileName(path)+" has changed.");
    }

    private void Restore()
    {
        RequireIdle();
        var a=ReadLimited(Path.Combine(backup,"vodka.exe"),134217728);
        var b=ReadLimited(Path.Combine(backup,"ViceVisor.asi"),33554432,true);
        var prior=ReadLimited(Path.Combine(backup,"installed.json"),MaxDescriptor,true);
        var hashes=File.ReadAllLines(Path.Combine(backup,"hashes.txt"));
        if (hashes.Length!=3 || hashes[0]!=Digest(a) || hashes[1]!=Digest(b) || hashes[2]!=Digest(prior))
            throw new InvalidDataException("The rollback files have changed.");
        if (prior.Length>0) {
            Release old=Authenticate(prior);
            Verify(a,old.runnerBytes,old.runnerSha256);
            Verify(b,old.pluginBytes,old.pluginSha256);
        }
        string target=Path.Combine(backup,"next.json");
        // Old installations had no next.json and always backed up a real plugin.
        if (!File.Exists(target) && b.Length==0)
            throw new InvalidDataException("Missing first-install recovery descriptor.");
        if (!File.Exists(target) && !Interrupted) target=current;
        if (File.Exists(target)) {
            var next=Authenticate(ReadLimited(target,MaxDescriptor));
            CheckRestorable(runner,a,134217728,next.runnerBytes,next.runnerSha256);
            CheckRestorable(plugin,b,33554432,next.pluginBytes,next.pluginSha256);
        }
        Replace(journal,Encoding.ASCII.GetBytes("recover"));
        if (b.Length==0) File.Delete(plugin);
        else RestoreFile(plugin,b);
        RestoreFile(runner,a);
        if (prior.Length>0) Replace(current,prior);
        else File.Delete(current);
        File.Delete(journal);
    }

    internal void Recover()
    {
        if (Interrupted) Restore();
    }

    internal void Rollback()
    {
        RequireIdle();
        Replace(Path.Combine(home,"updates-off"),new byte[0]);
        Restore();
    }

    internal string Refresh(bool network)
    {
        return Apply(network,false);
    }

    // An existing local pair without a receipt may be someone's own build.
    // Only setup or an explicit update can opt it into signed replacements.
    internal string RefreshOnPlay()
    {
        Recover();
        if (!File.Exists(current))
            return "Local installation unchanged. Use Updates to opt into signed releases.";
        return Refresh(true);
    }

    // A check only reads signed descriptors. Refresh reauthenticates both
    // descriptors and binaries if the player later confirms installation.
    internal string Check()
    {
        if (Interrupted) return "Recovery pending";
        if (File.Exists(Path.Combine(home,"updates-off"))) return "Updates paused.";
        var version=File.Exists(current)
            ? new Version(Authenticate(ReadLimited(current,MaxDescriptor)).version)
            : new Version(0,0,0);
        var local=Path.Combine(home,"pending",Descriptor);
        if (File.Exists(local)) {
            var staged=Authenticate(ReadLimited(local,MaxDescriptor));
            if (new Version(staged.version)>version) return "Available "+staged.version+" (staged).";
        }
        var bytes=fetch(Releases+"latest/download/"+Descriptor,MaxDescriptor);
        if (bytes==null) return "No stable release published.";
        var next=Authenticate(bytes);
        return new Version(next.version)>version
            ? "Available "+next.version+" from GitHub." : "Current version "+version+".";
    }

    // Only the explicit installer can add a first plugin. A missing plugin in
    // a previously signed installation is a local change, never a blank slate.
    internal string Install()
    {
        return Apply(true,true);
    }

    private string Apply(bool network,bool install)
    {
        Recover();
        if (File.Exists(Path.Combine(home,"updates-off"))) {
            if (install) throw new InvalidOperationException("Updates are paused.");
            return "Updates paused.";
        }
        RequireIdle();
        byte[] old=File.Exists(current) ? ReadLimited(current,MaxDescriptor) : null;
        Release prior=old==null ? null : Authenticate(old);
        if (install && prior!=null) {
            // Re-running setup must also notice local edits on the latest version.
            Verify(ReadLimited(runner,134217728),prior.runnerBytes,prior.runnerSha256);
            Verify(ReadLimited(plugin,33554432),prior.pluginBytes,prior.pluginSha256);
        }
        var version=prior==null ? new Version(0,0,0) : new Version(prior.version);
        var pending=Path.Combine(home,"pending");
        var local=Path.Combine(pending,Descriptor);
        byte[] envelope=null;
        Release next=null;
        // The installer always asks for the published stable release.
        if (!install && File.Exists(local)) {
            envelope=ReadLimited(local,MaxDescriptor);
            next=Authenticate(envelope);
            if (new Version(next.version)<=version) next=null;
        }
        bool staged=next!=null;
        if (!staged) {
            if (!network) return "No staged update.";
            envelope=fetch(Releases+"latest/download/"+Descriptor,MaxDescriptor);
            if (envelope==null) {
                if (install) throw new InvalidOperationException("No stable release published.");
                return "No stable release published.";
            }
            next=Authenticate(envelope);
            if (new Version(next.version)<=version) return "Current version "+version+".";
        }
        var a=ReadLimited(runner,134217728);
        bool adding=install && prior==null && !File.Exists(plugin);
        // Empty bytes are an absence marker in previous/ only. Never put a
        // placeholder ASI in the game's mods folder, even on a failed download.
        var b=adding ? new byte[0] : ReadLimited(plugin,33554432);
        // Respect a local rebuild or a different version installed by the
        // upstream launcher after the last successful signed installation.
        if (prior!=null) {
            Verify(a,prior.runnerBytes,prior.runnerSha256);
            Verify(b,prior.pluginBytes,prior.pluginSha256);
        }
        string prefix=Releases+"download/vice-visor-v"+next.version+"/";
        var binary=staged ? ReadLimited(Path.Combine(pending,"vodka.exe"),next.runnerBytes)
                          : fetch(prefix+"vodka.exe",next.runnerBytes);
        Verify(binary,next.runnerBytes,next.runnerSha256);
        var asi=staged ? ReadLimited(Path.Combine(pending,"ViceVisor.asi"),next.pluginBytes)
                       : fetch(prefix+"ViceVisor.asi",next.pluginBytes);
        Verify(asi,next.pluginBytes,next.pluginSha256);
        RequireIdle();
        Verify(File.ReadAllBytes(runner),a.Length,Digest(a));
        if (adding) {
            if (File.Exists(plugin)) throw new IOException("A plugin appeared during installation.");
        } else Verify(File.ReadAllBytes(plugin),b.Length,Digest(b));
        SavePrevious(a,b,old,envelope);
        try {
            RequireIdle();
            if (adding) Replace(plugin,asi,true);
            Replace(runner,binary);
            if (!adding) Replace(plugin,asi);
            Verify(File.ReadAllBytes(runner),next.runnerBytes,next.runnerSha256);
            Verify(File.ReadAllBytes(plugin),next.pluginBytes,next.pluginSha256);
            if (!probe()) throw new InvalidDataException("The new runner failed its configuration check.");
            Replace(current,envelope);
            File.Delete(journal);
        } catch {
            Recover();
            throw;
        }
        return "Installed "+next.version+" from "+next.commit+".";
    }
}
