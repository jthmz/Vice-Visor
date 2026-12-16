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

// The runner and plugin are always one transaction. The dashboard has its
// own signed feed and stages separately. Neither accepts URLs or commands.
internal sealed partial class Updates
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
        public string channel { get; set; }
        public string version { get; set; }
        public string engine { get; set; } // Optional for earlier signed releases.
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
                info.EnvironmentVariables.Remove("VICE_VISOR_STORY_EDITOR");
                if (StudioRoot(dir,home)) {
                    info.EnvironmentVariables["LARP_DATA_DIR"]=Path.Combine(dir,"data");
                    info.EnvironmentVariables["LARP_MNK_BINDINGS"]=Path.Combine(dir,"bindings.ini");
                    info.EnvironmentVariables.Remove("LARP_MODS_DIR");
                    info.EnvironmentVariables.Remove("LARP_NO_MODS");
                    info.EnvironmentVariables.Remove("VISE_XINPUT_NO_BOOTSTRAP");
                    info.EnvironmentVariables["VICE_VISOR_STUDIO"]="1";
                } else if (File.Exists(Path.Combine(dir,"vice-visor-wardrobe.txt"))) {
                    // An update probe should never start a fitting session on story saves.
                    info.EnvironmentVariables.Remove("VICE_VISOR_STUDIO");
                    info.EnvironmentVariables["VISE_XINPUT_NO_BOOTSTRAP"]="1";
                    info.EnvironmentVariables["LARP_NO_MODS"]="1";
                }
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
            client.Timeout = TimeSpan.FromSeconds(maximum==MaxDescriptor ? 4 :
                url.EndsWith("/"+LauncherFile,StringComparison.Ordinal) ? 20 : 90);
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

    private T Signed<T>(byte[] bytes) where T : class
    {
        if (bytes==null || bytes.Length==0 || bytes.Length>MaxDescriptor)
            throw new InvalidDataException("Invalid release descriptor.");
        var json = new JavaScriptSerializer { MaxJsonLength=MaxDescriptor, RecursionLimit=5 };
        var envelope = json.Deserialize<Envelope>(Encoding.UTF8.GetString(bytes));
        if (envelope==null || envelope.payload==null || envelope.signature==null)
            throw new InvalidDataException("Missing signed release descriptor.");
        var payload = Convert.FromBase64String(envelope.payload);
        var signature = Convert.FromBase64String(envelope.signature);
        using (var rsa = new RSACryptoServiceProvider(new CspParameters(24))) {
            rsa.PersistKeyInCsp=false;
            rsa.FromXmlString(key);
            if (!rsa.VerifyData(payload, "SHA256", signature))
                throw new InvalidDataException("Release signature does not match the publisher.");
        }
        var obj=json.Deserialize<T>(Encoding.UTF8.GetString(payload));
        if (obj==null) throw new InvalidDataException("Empty release descriptor.");
        return obj;
    }

    private Release Authenticate(byte[] bytes)
    {
        var release=Signed<Release>(bytes);
        Version parsed;
        if (release.schema!=1 || release.channel!=null || !Version.TryParse(release.version,out parsed)
            || parsed.Build<0 || parsed.Revision>=0 || parsed.ToString()!=release.version
            || (release.engine!=null && (release.engine.Length>16 || !ValidVersion(release.engine)))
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

    // Only an explicit local install writes this file. The signed receipt stays
    // the version floor, never a claim that the local binaries are published.
    // The pin is restricted to these two files and that exact authenticated
    // receipt. It cannot select a download, authorize a new build or lower the floor.
    private string[] StoryPin(byte[] receipt)
    {
        string path=LocalFile("story-local.txt");
        if (receipt==null || !File.Exists(path)) return null;
        string[] pin=Encoding.ASCII.GetString(ReadLimited(path,256)).TrimEnd('\n','\r').Replace("\r","").Split('\n');
        if (pin.Length!=3 || pin[0]!=Digest(receipt) ||
            !Regex.IsMatch(pin[1],@"\A[A-F0-9]{64}\z") || !Regex.IsMatch(pin[2],@"\A[A-F0-9]{64}\z"))
            return null;
        return pin;
    }

    private bool LocalStory(byte[] receipt,byte[] exe,byte[] asi)
    {
        var pin=StoryPin(receipt);
        return pin!=null && exe.Length>0 && asi.Length>0 && Digest(exe)==pin[1] && Digest(asi)==pin[2];
    }

    private string CurrentStory(Version version)
    {
        if (File.Exists(Path.Combine(home,"story-local.txt"))) {
            string state=InstalledState();
            if (state=="Local story build")
                return "Local story build. No signed update newer than "+version+".";
            if (!state.StartsWith("Verified stable ",StringComparison.Ordinal)) return state;
        }
        return "Current version "+version+".";
    }

    private void VerifyBaseline(byte[] receipt,Release signed,byte[] exe,byte[] asi)
    {
        if (LocalStory(receipt,exe,asi)) return;
        Verify(exe,signed.runnerBytes,signed.runnerSha256);
        Verify(asi,signed.pluginBytes,signed.pluginSha256);
    }

    // A private preview can share the receipt from an older stable install.
    // Only label the active pair as signed when *both* files match it.
    internal string InstalledState()
    {
        Version ignored;
        return InstalledState(out ignored);
    }

    internal string InstalledState(out Version engine)
    {
        engine=null;
        if (Interrupted) return "Recovery pending";
        if (!File.Exists(current)) return "No signed receipt";
        var receipt=ReadLimited(current,MaxDescriptor);
        var prior=Authenticate(receipt);
        if (!File.Exists(runner) || !File.Exists(plugin)) return "Incomplete installation";
        try {
            byte[] exe=ReadLimited(runner,134217728), asi=ReadLimited(plugin,33554432);
            if (LocalStory(receipt,exe,asi)) return "Local story build";
            Verify(exe,prior.runnerBytes,prior.runnerSha256);
            Verify(asi,prior.pluginBytes,prior.pluginSha256);
            if (prior.engine!=null) engine=new Version(prior.engine);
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

    private static void CheckRestorable(string path, byte[] before, long limit, long size, string hash,
                                        string localTarget=null)
    {
        if (!File.Exists(path)) return;
        byte[] data=ReadLimited(path,limit);
        string digest=Digest(data);
        if (digest!=Digest(before) && digest!=localTarget && (data.LongLength!=size ||
            !String.Equals(digest,hash,StringComparison.OrdinalIgnoreCase)))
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
            VerifyBaseline(prior,old,a,b);
        }
        string target=Path.Combine(backup,"next.json");
        // Old installations had no next.json and always backed up a real plugin.
        if (!File.Exists(target) && b.Length==0)
            throw new InvalidDataException("Missing first-install recovery descriptor.");
        if (!File.Exists(target) && !Interrupted) target=current;
        if (File.Exists(target)) {
            var receipt=ReadLimited(target,MaxDescriptor);
            var next=Authenticate(receipt);
            // An initial local install keeps the same signed floor in both
            // slots. Allow recovery halfway through that exact local swap.
            var pin=Digest(prior)==Digest(receipt) ? StoryPin(receipt) : null;
            CheckRestorable(runner,a,134217728,next.runnerBytes,next.runnerSha256,pin==null ? null : pin[1]);
            CheckRestorable(plugin,b,33554432,next.pluginBytes,next.pluginSha256,pin==null ? null : pin[2]);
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
        Version ignored;
        return Check(out ignored);
    }

    // The offered engine belongs to a verified descriptor. Keep it distinct
    // from the installed pair until both binaries and the startup check pass.
    internal string Check(out Version offeredEngine)
    {
        offeredEngine=null;
        if (Interrupted) return "Recovery pending";
        if (File.Exists(Path.Combine(home,"updates-off"))) return "Updates paused.";
        var version=File.Exists(current)
            ? new Version(Authenticate(ReadLimited(current,MaxDescriptor)).version)
            : new Version(0,0,0);
        var local=Path.Combine(home,"pending",Descriptor);
        if (File.Exists(local)) {
            var staged=Authenticate(ReadLimited(local,MaxDescriptor));
            if (new Version(staged.version)>version) {
                if (staged.engine!=null) offeredEngine=new Version(staged.engine);
                return "Available "+staged.version+" (staged).";
            }
        }
        var bytes=fetch(Releases+"latest/download/"+Descriptor,MaxDescriptor);
        if (bytes==null) return "No stable release published.";
        var next=Authenticate(bytes);
        if (new Version(next.version)<=version) return CurrentStory(version);
        if (next.engine!=null) offeredEngine=new Version(next.engine);
        return "Available "+next.version+" from GitHub.";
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
            if (new Version(next.version)<=version) return CurrentStory(version);
        }
        var a=ReadLimited(runner,134217728);
        bool adding=install && prior==null && !File.Exists(plugin);
        // Empty bytes are an absence marker in previous/ only. Never put a
        // placeholder ASI in the game's mods folder, even on a failed download.
        var b=adding ? new byte[0] : ReadLimited(plugin,33554432);
        // Respect a local rebuild or a different version installed by the
        // upstream launcher after the last successful signed installation.
        if (prior!=null) VerifyBaseline(old,prior,a,b);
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
        if (Paused) throw new IOException("Updates were paused while downloading.");
        if (prior!=null) {
            Verify(ReadLimited(current,MaxDescriptor),old.Length,Digest(old));
            VerifyBaseline(old,prior,a,b);
        }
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

// A signed launcher release is optional. Even a release without this file
// can still update the game. Version follows AssemblyVersion (X.Y.Z.0),
// independent of the game tag to which the asset was attached.
internal sealed partial class Updates
{
    internal const string LauncherFile="ViceVisor-Launch.exe";
    internal const string HelperFile="launcher-swap.exe";
    internal const string LauncherResume="VICE_VISOR_LAUNCHER_RESUME";
    private const long MaxLauncher=16*1024*1024;
    private const string TagPrefix="vice-visor-v";
    private sealed class LauncherRelease
    {
        public int schema { get; set; }
        public string version { get; set; }
        public string commit { get; set; }
        public string tag { get; set; }
        public long launcherBytes { get; set; }
        public string launcherSha256 { get; set; }
    }

    private static bool ValidVersion(string text)
    {
        Version v;
        return Version.TryParse(text,out v) && v.Build>=0 && v.Revision<0 && v.ToString()==text;
    }

    private LauncherRelease LauncherManifest(byte[] data)
    {
        var r=Signed<LauncherRelease>(data);
        if (r.schema!=1 || !ValidVersion(r.version) ||
            !(r.tag??"").StartsWith(TagPrefix,StringComparison.Ordinal) ||
            !ValidVersion(r.tag.Substring(TagPrefix.Length)) ||
            !Regex.IsMatch(r.commit??"", @"\A[0-9a-f]{40}\z") ||
            !Regex.IsMatch(r.launcherSha256??"", @"\A[0-9a-f]{64}\z") ||
            r.launcherBytes<1 || r.launcherBytes>MaxLauncher)
            throw new InvalidDataException("Unsupported launcher descriptor.");
        return r;
    }

    // Every target is a fixed leaf directly under the installed dashboard.
    // Never swap through a link into a different installation.
    private string LocalFile(string name)
    {
        string path=Path.Combine(home,name);
        for(string p=path;p!=null;p=Path.GetDirectoryName(p)) {
            try {
                if ((File.GetAttributes(p)&FileAttributes.ReparsePoint)!=0)
                    throw new InvalidDataException("Linked launcher paths are not supported.");
            } catch (FileNotFoundException) { if (p!=path) throw; }
        }
        return path;
    }

    private bool Paused { get { return File.Exists(Path.Combine(home,"updates-off")); } }
    private byte[] CurrentLauncher() { return ReadLimited(LocalFile(LauncherFile),MaxLauncher); }
    private bool Rejected(string hash)
    {
        string path=LocalFile("launcher-rejected.sha256");
        return File.Exists(path) && Encoding.ASCII.GetString(ReadLimited(path,64))==hash;
    }

    private LauncherRelease PendingLauncher(Version installed,out byte[] candidate)
    {
        candidate=null;
        string path=LocalFile("launcher-pending.json");
        if (!File.Exists(path)) return null;
        var release=LauncherManifest(ReadLimited(path,MaxDescriptor));
        if (new Version(release.version)<=installed || Rejected(release.launcherSha256)) return null;
        var origin=ReadLimited(LocalFile("launcher-origin.sha256"),64);
        if (Encoding.ASCII.GetString(origin)!=Digest(CurrentLauncher()))
            throw new InvalidDataException("The launcher was rebuilt after staging.");
        candidate=ReadLimited(LocalFile("launcher-pending.bin"),release.launcherBytes);
        Verify(candidate,release.launcherBytes,release.launcherSha256);
        return release;
    }

    internal string RefreshLauncher(Version installed,bool stage)
    {
        string status="Launcher "+installed.ToString(3)+". ";
        if (Paused) return status+"Updates paused.";
        if (stage) RequireIdle();
        // A valid newer staged file always wins over an older feed. A damaged
        // staging area can be repaired from an authenticated online release.
        byte[] cached;
        LauncherRelease pending=null;
        try { pending=PendingLauncher(installed,out cached); }
        catch (Exception) { /* never execute an unverified local candidate */ }
        if (pending!=null) return status+"Launcher "+pending.version+" staged for next start.";
        string before=stage ? Digest(CurrentLauncher()) : null;
        var envelope=fetch(Releases+"latest/download/launcher.json",MaxDescriptor);
        if (envelope==null) return status+"No launcher update published.";
        var next=LauncherManifest(envelope);
        if (new Version(next.version)<=installed) return status+"Up to date.";
        if (Rejected(next.launcherSha256)) return status+"Skipped launcher "+next.version+" after a failed startup check.";
        if (!stage) return status+"Available "+next.version+" from GitHub.";
        byte[] binary=fetch(Releases+"download/"+next.tag+"/"+LauncherFile,next.launcherBytes);
        Verify(binary,next.launcherBytes,next.launcherSha256);
        if (Paused || before!=Digest(CurrentLauncher()))
            return status+"Update deferred. Local settings or launcher changed.";
        // The executable remains inert until the next start. The signed
        // descriptor is written last, after both payload and origin are durable.
        Replace(LocalFile("launcher-pending.bin"),binary);
        Replace(LocalFile("launcher-origin.sha256"),Encoding.ASCII.GetBytes(before));
        Replace(LocalFile("launcher-pending.json"),envelope);
        return status+"Launcher "+next.version+" staged for next start.";
    }

    internal bool PrepareHelper(Version installed)
    {
        if (Paused || running()) return false;
        byte[] candidate;
        if (PendingLauncher(installed,out candidate)==null) return false;
        // Start only a fresh copy of the running launcher. Never execute a
        // helper delivered by a release, or trust an old helper left on disk.
        var currentBytes=CurrentLauncher();
        Replace(LocalFile(HelperFile),currentBytes);
        return true;
    }

    internal static void VerifyCopy(string path,string original)
    {
        byte[] source=ReadLimited(original,MaxLauncher);
        Verify(ReadLimited(path,MaxLauncher),source.Length,Digest(source));
    }

    internal string PinDigest { get { return Digest(Encoding.UTF8.GetBytes(key.Trim())); } }

    private void RequireProbe(string path,LauncherRelease next,Func<string,Version,bool> check)
    {
        try {
            if (!check(path,new Version(next.version+".0")))
                throw new InvalidDataException("Launcher failed the startup check.");
        } catch {
            // Do not retry a broken binary on every subsequent opening.
            Replace(LocalFile("launcher-rejected.sha256"),Encoding.ASCII.GetBytes(next.launcherSha256));
            throw;
        }
    }

    // A helper may only restart the exact image it just verified or its
    // own byte-for-byte predecessor, never a changed file at the same path.
    internal void CheckRestart(string expected)
    {
        if (expected==null) VerifyCopy(LocalFile(LauncherFile),LocalFile(HelperFile));
        else if (!String.Equals(Digest(CurrentLauncher()),expected,StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("Launcher changed before restart.");
    }

    internal void RestoreLauncher(string expected)
    {
        if (expected==null) throw new InvalidOperationException("No installed launcher to undo.");
        CheckRestart(expected);
        var saved=ReadLimited(LocalFile("launcher-previous.bin"),MaxLauncher);
        Verify(ReadLimited(LocalFile(HelperFile),MaxLauncher),saved.Length,Digest(saved));
        Replace(LocalFile(LauncherFile),saved);
        Replace(LocalFile("launcher-rejected.sha256"),Encoding.ASCII.GetBytes(expected));
    }

    // Run only under the launch and dashboard locks after the parent exits.
    // Probe both an isolated copy and the installed file. A replacement is
    // a single same-volume operation and the old bytes survive a failed probe.
    internal string ApplyLauncher(Version installed,Func<string,Version,bool> probeLauncher,out string applied)
    {
        applied=null;
        if (Paused) return "Launcher updates paused.";
        RequireIdle();
        string live=LocalFile(LauncherFile);
        string helper=LocalFile(HelperFile);
        VerifyCopy(live,helper);
        byte[] binary;
        var next=PendingLauncher(installed,out binary);
        if (next==null) return "No newer staged launcher.";
        string trial=LocalFile("launcher-"+Guid.NewGuid().ToString("N")+".exe");
        try {
            Replace(trial,binary,true);
            using (File.OpenRead(trial)) {
                Verify(ReadLimited(trial,MaxLauncher),next.launcherBytes,next.launcherSha256);
                RequireProbe(trial,next,probeLauncher);
            }
            RequireIdle();
            if (Paused) return "Launcher updates paused.";
            var before=CurrentLauncher();
            VerifyCopy(live,helper);
            Replace(LocalFile("launcher-previous.bin"),before);
            Replace(live,binary);
            try {
                using (File.OpenRead(live)) {
                    Verify(CurrentLauncher(),next.launcherBytes,next.launcherSha256);
                    RequireProbe(live,next,probeLauncher);
                }
                applied=next.launcherSha256;
            } catch {
                // Never restore over an unrelated edit made during a check.
                Verify(CurrentLauncher(),next.launcherBytes,next.launcherSha256);
                Replace(live,before);
                throw;
            }
        } finally {
            File.Delete(trial);
        }
        File.Delete(LocalFile("launcher-pending.json"));
        File.Delete(LocalFile("launcher-pending.bin"));
        File.Delete(LocalFile("launcher-origin.sha256"));
        return "Installed launcher "+next.version+" from "+next.commit+".";
    }
}

// Studio has its own opt-in, release channel and journal. The three binaries,
// engine label and signed receipt are one transaction under the launch mutex.
internal sealed partial class Updates
{
    private const string StudioEngine="0.7.3", StudioOpt="updates-on.txt",
        StudioJournal="studio-update-in-progress", StudioBackup="studio-previous";
    private static readonly string[] StudioPaths={
        "vodka.exe", @"mods\ViceVisor.asi", @"plugins\modmee_core\modmee_core.dll",
        "engine-version.txt", "studio-installed.json"
    };
    private static readonly long[] StudioCaps={134217728,33554432,33554432,256,MaxDescriptor};

    private sealed class StudioRelease
    {
        public int schema { get; set; }
        public string channel { get; set; }
        public string version { get; set; }
        public string commit { get; set; }
        public string engine { get; set; }
        public long runnerBytes { get; set; }
        public long pluginBytes { get; set; }
        public long editorBytes { get; set; }
        public string runnerSha256 { get; set; }
        public string pluginSha256 { get; set; }
        public string editorSha256 { get; set; }
        internal string[] Hashes() { return new[]{runnerSha256,pluginSha256,editorSha256}; }
        internal long[] Sizes() { return new[]{runnerBytes,pluginBytes,editorBytes}; }
        internal byte[] Label()
        {
            return Encoding.ASCII.GetBytes(engine+"\r\n"+runnerSha256.ToUpperInvariant()+
                "\r\n"+pluginSha256.ToUpperInvariant()+"\r\n");
        }
    }

    private static bool StudioRoot(string dir,string root)
    {
        // LocalFile walks every parent. Reject aliases such as a relative
        // path or a ".." component that could bypass those ancestor checks.
        string path=root.TrimEnd('\\');
        return path.Length>3 && path[1]==':' &&
            String.Equals(path,Path.GetFullPath(path),StringComparison.OrdinalIgnoreCase) &&
            String.Equals(Path.GetFileName(path),"studio",StringComparison.OrdinalIgnoreCase) &&
            String.Equals(path,dir.TrimEnd('\\'),StringComparison.OrdinalIgnoreCase);
    }

    private static bool StudioHash(string value)
    {
        return Regex.IsMatch(value??"",@"\A[0-9a-fA-F]{64}\z");
    }

    private StudioRelease StudioManifest(byte[] data)
    {
        var r=Signed<StudioRelease>(data);
        if(r.schema!=1 || r.channel!="vice-life-studio" || r.engine!=StudioEngine ||
            !ValidVersion(r.version) || !Regex.IsMatch(r.commit??"",@"\A[a-f0-9]{40}\z"))
            throw new InvalidDataException("Unsupported Studio release descriptor.");
        var hashes=r.Hashes();
        var sizes=r.Sizes();
        for(int i=0;i<3;i++)
            if(!StudioHash(hashes[i]) || sizes[i]<1 || sizes[i]>StudioCaps[i])
                throw new InvalidDataException("Invalid Studio asset metadata.");
        return r;
    }

    private static string[] StudioLines(byte[] bytes,int count)
    {
        string text=Encoding.ASCII.GetString(bytes).Replace("\r\n","\n");
        if(text.EndsWith("\n",StringComparison.Ordinal)) text=text.Substring(0,text.Length-1);
        string[] lines=text.Split('\n');
        if(lines.Length!=count || !ValidVersion(lines[0]))
            throw new InvalidDataException("Invalid Studio version marker.");
        for(int i=1;i<count;i++)
            if(!StudioHash(lines[i])) throw new InvalidDataException("Invalid Studio file hash.");
        return lines;
    }

    private string StudioSaved(string name)
    {
        return LocalFile(Path.Combine(StudioBackup,Path.GetFileName(name)));
    }

    private byte[][] StudioFiles(bool saved)
    {
        var files=new byte[StudioPaths.Length][];
        for(int i=0;i<files.Length;i++) {
            string path=saved ? StudioSaved(StudioPaths[i]) : LocalFile(StudioPaths[i]);
            // Only a first install has no receipt. An existing empty receipt is invalid.
            files[i]=!saved && i==4 && !File.Exists(path) ? new byte[0] :
                ReadLimited(path,StudioCaps[i],saved && i==4);
        }
        return files;
    }

    private Version VerifiedStudio(byte[][] files,byte[] opt)
    {
        string[] baseline=StudioLines(opt,4), label=StudioLines(files[3],3);
        var floor=new Version(baseline[0]);
        // After the first signed installation only its receipt can attest the binaries.
        var prior=files[4].Length==0 ? null : StudioManifest(files[4]);
        var hashes=prior==null ? new[]{baseline[1],baseline[2],baseline[3]} : prior.Hashes();
        var sizes=prior==null ? null : prior.Sizes();
        if(label[0]!=StudioEngine ||
            !String.Equals(label[1],hashes[0],StringComparison.OrdinalIgnoreCase) ||
            !String.Equals(label[2],hashes[1],StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("The Studio engine label has changed.");
        for(int i=0;i<3;i++) Verify(files[i],sizes==null ? files[i].LongLength : sizes[i],hashes[i]);
        return prior==null || new Version(prior.version)<floor ? floor : new Version(prior.version);
    }

    internal bool StudioInterrupted {
        get {
            if(!StudioRoot(Path.GetDirectoryName(runner),home))
                throw new InvalidDataException("Studio requires its own installation folder.");
            return Directory.Exists(home) && File.Exists(LocalFile(StudioJournal));
        }
    }

    private bool StudioPaused()
    {
        return File.Exists(LocalFile("updates-off")) ||
            File.Exists(Path.Combine(Directory.GetParent(home.TrimEnd('\\')).FullName,"updates-off"));
    }

    private static byte[] StudioMark(byte[][] files,byte[] opt,byte[] next)
    {
        string stamp=Digest(opt)+Digest(next);
        foreach(var bytes in files) stamp+=Digest(bytes);
        return Encoding.ASCII.GetBytes(stamp);
    }

    // Recheck the exact bytes seen before downloading. A replacement must not
    // silently take over a developer build, newly-created receipt or changed opt-in.
    private void CheckStudioFile(int i,byte[] expected)
    {
        string path=LocalFile(StudioPaths[i]);
        if(expected.Length!=0) Verify(ReadLimited(path,StudioCaps[i]),expected.Length,Digest(expected));
        else if(File.Exists(path)) throw new InvalidDataException("Studio receipt appeared during update.");
    }

    internal void RecoverStudio()
    {
        if(!StudioInterrupted) return;
        RequireIdle();
        var old=StudioFiles(true);
        var opt=ReadLimited(StudioSaved(StudioOpt),256);
        var envelope=ReadLimited(StudioSaved("next.json"),MaxDescriptor);
        var mark=StudioMark(old,opt,envelope);
        Verify(ReadLimited(LocalFile(StudioJournal),512),mark.Length,Digest(mark));
        var next=StudioManifest(envelope);
        if(new Version(next.version)<=VerifiedStudio(old,opt))
            throw new InvalidDataException("Invalid Studio recovery version.");
        // A crash can leave any mixture of old and new files. Reject any third
        // version before touching any file, including the label and receipt.
        var sizes=next.Sizes();
        var hashes=next.Hashes();
        var label=next.Label();
        for(int i=0;i<old.Length;i++) {
            var meta=i==3 ? label : envelope;
            CheckRestorable(LocalFile(StudioPaths[i]),old[i],StudioCaps[i],
                i<3 ? sizes[i] : meta.LongLength,i<3 ? hashes[i] : Digest(meta));
        }
        RequireIdle();
        for(int i=0;i<old.Length;i++) {
            string path=LocalFile(StudioPaths[i]);
            // A file held open for reading may have blocked the update. Do not
            // try to rewrite it if it is already the version we are restoring.
            if(File.Exists(path) && Digest(ReadLimited(path,StudioCaps[i]))==Digest(old[i])) continue;
            if(old[i].Length==0) File.Delete(path);
            else Replace(path,old[i]);
            CheckStudioFile(i,old[i]);
        }
        File.Delete(LocalFile(StudioJournal));
    }

    internal string CheckStudio() { return UpdateStudio(false); }
    internal string RefreshStudio() { RecoverStudio(); return UpdateStudio(true); }

    // Called after StudioRuntime.Validate under the game lock. Enrol exactly
    // once. Toggling updates must never turn a local edit into a trusted build.
    internal string SetStudioUpdates(bool enable)
    {
        RequireIdle();
        if(StudioInterrupted) throw new InvalidOperationException("Studio recovery pending.");
        string opt=LocalFile(StudioOpt), pause=LocalFile("updates-off");
        bool enrolled=File.Exists(opt);
        if(!enable) {
            if(!enrolled) return "Studio updates off.";
            if(!File.Exists(pause)) Replace(pause,new byte[0],true);
            return "Studio updates paused.";
        }
        var files=StudioFiles(false);
        if(!enrolled && files[4].Length!=0)
            throw new InvalidDataException("Restore the original Studio updates-on.txt before resuming.");
        var baseline=enrolled ? ReadLimited(opt,256) : Encoding.ASCII.GetBytes(
            "0.3.1\r\n"+Digest(files[0])+"\r\n"+Digest(files[1])+"\r\n"+Digest(files[2])+"\r\n");
        VerifiedStudio(files,baseline);
        for(int i=0;i<files.Length;i++) CheckStudioFile(i,files[i]);
        RequireIdle();
        if(StudioInterrupted) throw new InvalidOperationException("Studio recovery pending.");
        pause=LocalFile("updates-off");
        if(File.Exists(pause) && new FileInfo(pause).Length!=0)
            throw new InvalidDataException("Studio updates paused. Review the custom updates-off file.");
        if(!enrolled) Replace(LocalFile(StudioOpt),baseline,true);
        Verify(ReadLimited(LocalFile(StudioOpt),256),baseline.Length,Digest(baseline));
        if(File.Exists(pause)) {
            using(var marker=File.Open(LocalFile("updates-off"),FileMode.Open,FileAccess.Read,
                FileShare.Read|FileShare.Delete)) {
                if(marker.Length!=0) throw new InvalidDataException("The Studio pause file changed.");
                File.Delete(pause);
            }
        }
        return StudioPaused() ? "Studio updates paused by the launcher." : "Studio updates on.";
    }

    private string UpdateStudio(bool install)
    {
        if(StudioInterrupted) return "Studio recovery pending.";
        if(!Directory.Exists(home)) return "Studio updates off.";
        if(StudioPaused()) return "Studio updates paused.";
        if(!File.Exists(LocalFile(StudioOpt))) return "Studio updates off.";
        if(install) RequireIdle();
        var opt=ReadLimited(LocalFile(StudioOpt),256);
        var old=StudioFiles(false);
        Version version=VerifiedStudio(old,opt);
        var envelope=fetch(Releases+"latest/download/studio.json",MaxDescriptor);
        if(envelope==null) return "No Studio release published.";
        var next=StudioManifest(envelope);
        if(new Version(next.version)<=version) return "Current Studio version "+version+".";
        if(!install) return "Available "+next.version+" for Studio from GitHub.";
        string prefix=Releases+"download/"+TagPrefix+next.version+"/";
        string[] assets={"studio-vodka.exe","studio-ViceVisor.asi","studio-modmee_core.dll"};
        var sizes=next.Sizes();
        var hashes=next.Hashes();
        byte[][] fresh={null,null,null,next.Label(),envelope};
        for(int i=0;i<assets.Length;i++) {
            fresh[i]=fetch(prefix+assets[i],sizes[i]);
            Verify(fresh[i],sizes[i],hashes[i]);
        }

        RequireIdle();
        if(StudioPaused()) return "Studio updates paused.";
        if(StudioInterrupted) throw new InvalidOperationException("Studio recovery pending.");
        for(int i=0;i<old.Length;i++) CheckStudioFile(i,old[i]);
        Directory.CreateDirectory(LocalFile(StudioBackup));
        for(int i=0;i<old.Length;i++) Replace(StudioSaved(StudioPaths[i]),old[i]);
        Replace(StudioSaved(StudioOpt),opt);
        Replace(StudioSaved("next.json"),envelope);
        Verify(ReadLimited(LocalFile(StudioOpt),256),opt.Length,Digest(opt));
        RequireIdle();
        if(StudioPaused()) return "Studio updates paused.";
        Replace(LocalFile(StudioJournal),StudioMark(old,opt,envelope),true);
        try {
            for(int i=0;i<4;i++) {
                RequireIdle();
                CheckStudioFile(i,old[i]);
                Replace(LocalFile(StudioPaths[i]),fresh[i]);
            }
            // Keep the verified files open through the local config probe
            // so a different binary cannot be substituted before startup.
            using(File.OpenRead(LocalFile(StudioPaths[0])))
            using(File.OpenRead(LocalFile(StudioPaths[1])))
            using(File.OpenRead(LocalFile(StudioPaths[2]))) {
                for(int i=0;i<4;i++) CheckStudioFile(i,fresh[i]);
                RequireIdle();
                if(!probe()) throw new InvalidDataException("The new Studio runner failed its configuration check.");
                RequireIdle();
                CheckStudioFile(3,fresh[3]);
                CheckStudioFile(4,old[4]);
                Replace(LocalFile(StudioPaths[4]),envelope,old[4].Length==0);
                CheckStudioFile(4,envelope);
                File.Delete(LocalFile(StudioJournal));
            }
        } catch {
            RecoverStudio();
            throw;
        }
        return "Installed Studio "+next.version+" from "+next.commit+".";
    }
}
