using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Threading;
using System.Web.Script.Serialization;
using System.Windows.Forms;

[assembly: AssemblyTitle("Vice Visor")]
[assembly: AssemblyDescription("Offline VODKA shortcut for Vice Visor")]
[assembly: AssemblyProduct("Vice Visor")]
[assembly: AssemblyCompany("Joe Martin")]
[assembly: AssemblyVersion("1.2.6.0")]

internal static class ViceVisor
{
    private static readonly string Local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    private static readonly string Home = Path.Combine(Local,"AmericasLauncher");
    private static readonly string Data = Path.Combine(Local, @"larp\data");
    private static readonly string DesktopHome = Path.Combine(Local,"ViceVisor");
    // Select once so launch, updates and recovery all use the same installation.
    private static readonly string PrivateRuntime = Path.Combine(DesktopHome,"runtime");
    private static readonly string Runner = File.Exists(Path.Combine(PrivateRuntime,"vice-visor-local.txt"))
        ? PrivateRuntime : Path.Combine(Home, @"sources\vodka\target\release");
    private static readonly string Logs = Path.Combine(DesktopHome,"logs");

    public sealed class Preferences
    {
        public string GameExe { get; set; }
        public string GameFolder { get; set; }
    }

    private static void Require(string path)
    {
        if (!File.Exists(path)) throw new FileNotFoundException("Could not find " + path);
    }

    private static ProcessStartInfo Plan(bool preview=false,bool studio=false,bool life=false,bool mandy=false)
    {
        string config = Path.Combine(Home,"config.json");
        string dir=studio ? Path.Combine(DesktopHome,life ? "studio-life" : "studio") :
            preview ? Path.Combine(DesktopHome,"preview") : Runner;
        if(mandy) {
            if(preview || studio || life) throw new InvalidDataException("Choose one story profile.");
            dir=ViceVisorMods.MandyPlay.Validate(DesktopHome,Runner);
        }
        string exe=Path.Combine(dir,"vodka.exe");
        if(studio) ViceVisorMods.StudioRuntime.Validate(dir);
        if(preview && ViceVisorMods.SourceChoice.ActiveEngine(dir,exe)==null)
            throw new InvalidDataException("The local preview has changed. Rebuild the preview before starting it.");
        Require(config);
        Require(exe);
        Require(Path.Combine(dir,@"mods\ViceHook.dll"));
        Require(Path.Combine(dir,@"mods\ViceVisor.asi"));
        string game=GamePath();
        // The Americas path or the title may have changed since selection.
        if(mandy && !ViceVisorMods.ModStore.MatchesGame(game))
            throw new InvalidDataException("Mandy needs Xbox build 1.0.2.1. Check the game in Americas Launcher or switch back to Lucia.");
        var plan = new ProcessStartInfo(exe, "run \"" + game + "\" --execute");
        plan.WorkingDirectory = dir;
        plan.UseShellExecute = false;
        plan.CreateNoWindow = true;
        plan.RedirectStandardOutput = true;
        plan.RedirectStandardError = true;
        plan.EnvironmentVariables["LARP_GAME_DIR"] = Path.GetDirectoryName(game);
        bool storyEditor=!preview && !studio && dir==PrivateRuntime &&
            ViceVisorMods.StudioRuntime.ValidateStory(dir);
        ViceVisorMods.StudioRuntime.Configure(plan,Data,studio,storyEditor,life);
        if(mandy) ViceVisorMods.MandyPlay.Configure(plan);
        if(!preview && !studio) plan.EnvironmentVariables["VICE_VISOR_STORY_BIKES"]="1";
        if(File.Exists(Path.Combine(DesktopHome,"dualsense-effects-on")))
            plan.EnvironmentVariables["VICE_VISOR_PAD_AUDIO"]="1";
        return plan;
    }

    private static string GamePath()
    {
        string config=Path.Combine(Home,"config.json");
        Require(config);
        Preferences settings = new JavaScriptSerializer().Deserialize<Preferences>(File.ReadAllText(config));
        if (settings==null || string.IsNullOrWhiteSpace(settings.GameExe))
            throw new InvalidDataException("Please set the game path in Americas Launcher.");
        string game = settings.GameExe;
        if (!Path.IsPathRooted(game)) game = Path.Combine(settings.GameFolder, game);
        game = Path.GetFullPath(game);
        if (!String.Equals(Path.GetFileName(game), "game_scarlett_master.exe", StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("Please check the game path in Americas Launcher.");
        Require(game);
        return game;
    }

    // Return the failure to Main before showing any modal UI. Both the log
    // file and the launch mutex must be free while the player reads it.
    private sealed class LaunchNotice : Exception
    {
        internal readonly int Code;
        internal LaunchNotice(string message,int code) : base(message) { Code=code; }
    }

    private static int Play(ProcessStartInfo plan,bool city=false)
    {
        string logFolder=city ? Path.Combine(plan.WorkingDirectory,"logs") : Logs;
        string title=city ? "LarpCity" : "VODKA";
        Directory.CreateDirectory(logFolder);
        string path = Path.Combine(logFolder,DateTime.Now.ToString("yyyyMMdd-HHmmss-fff")+".log");
        using (var stream = new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.Read))
        using (var log = new StreamWriter(stream))
        using (var game = new Process())
        {
            log.AutoFlush=true;
            game.StartInfo=plan;
            DataReceivedEventHandler writer = (sender,e) => {
                if (e.Data==null) return;
                lock (log) { try { log.WriteLine(e.Data); } catch (IOException) { } }
            };
            game.OutputDataReceived+=writer;
            game.ErrorDataReceived+=writer;
            if (!game.Start()) throw new InvalidOperationException(title+" could not start.");
            game.BeginOutputReadLine();
            game.BeginErrorReadLine();
            game.WaitForExit();
            if (game.ExitCode!=0)
                throw new LaunchNotice(title+" exited with code "+game.ExitCode+
                    ".\n\nThe game log is at\n"+path,game.ExitCode);
            return game.ExitCode;
        }
    }

    private static bool IsPlaying()
    {
        return ViceVisorMods.Home.Status.Running();
    }

    private static void Report(string message)
    {
        Console.WriteLine(message);
        try {
            Directory.CreateDirectory(Logs);
            File.AppendAllText(Path.Combine(Logs,"updates.log"),DateTime.UtcNow.ToString("o")+" "+message+Environment.NewLine);
        } catch (IOException) { }
          catch (UnauthorizedAccessException) { }
    }

    private static readonly Version LauncherVersion=Assembly.GetExecutingAssembly().GetName().Version;
    private const string DashboardLock=@"Local\ViceVisor.LauncherUpdate";
    private const string GameLock=@"Local\ViceVisor.OfflineLaunch";

    private static bool At(string name)
    {
        return String.Equals(Assembly.GetExecutingAssembly().Location,
            Path.Combine(DesktopHome,name),StringComparison.OrdinalIgnoreCase);
    }

    private static ProcessStartInfo LocalProcess(string path,string args)
    {
        return new ProcessStartInfo(path,args) {
            UseShellExecute=false,WorkingDirectory=DesktopHome,CreateNoWindow=true
        };
    }

    private static bool Probe(string path,Version version,string pin)
    {
        AssemblyName name=AssemblyName.GetAssemblyName(path);
        if (name.Name!="ViceVisor-Launch" || name.Version!=version) return false;
        using (var child=Process.Start(LocalProcess(path,"--probe-launcher "+pin))) {
            if (child==null) return false;
            if (child.WaitForExit(8000)) return child.ExitCode==0;
            child.Kill();
            child.WaitForExit(2000);
            return false;
        }
    }

    private static int RefreshDashboard(bool stage)
    {
        try {
            if (stage && !At(Updates.LauncherFile)) throw new IOException("Run the installed launcher to stage an update.");
            bool first;
            using (var guard=new Mutex(true,DashboardLock,out first)) {
                if (!first) { Report("Launcher update already in progress."); return 3; }
                string status=Updates.ForDesktop(Runner,DesktopHome,IsPlaying).RefreshLauncher(LauncherVersion,stage);
                if (stage) Report(status);
                else Console.WriteLine(status);
            }
            return 0;
        } catch (Exception error) {
            string message="Launcher update unavailable. "+error.GetBaseException().Message;
            if (stage) Report(message);
            else Console.Error.WriteLine(message);
            return 4;
        }
    }

    // Normal launches do no synchronous network I/O for the dashboard.
    // A staged update is applied before showing the window or taking the
    // game mutex. Studio and preview launches never run the swap.
    private static bool StartDashboardUpdate(bool dashboard)
    {
        // The swap helper and the open dashboard already checked this launch.
        // Consume the marker before creating any other child, including VODKA.
        if (Environment.GetEnvironmentVariable(Updates.LauncherResume)=="1") {
            Environment.SetEnvironmentVariable(Updates.LauncherResume,null);
            return false;
        }
        if (!At(Updates.LauncherFile) || IsPlaying()) return false;
        try {
            bool first;
            using (var guard=new Mutex(true,DashboardLock,out first)) {
                if (!first) return false;
                var update=Updates.ForDesktop(Runner,DesktopHome,IsPlaying);
                if (update.PrepareHelper(LauncherVersion)) {
                    string path=Path.Combine(DesktopHome,Updates.HelperFile);
                    using (File.OpenRead(path)) {
                        Updates.VerifyCopy(path,Assembly.GetExecutingAssembly().Location);
                        string action=dashboard ? "--finish-launcher-home " : "--finish-launcher-play ";
                        using (var self=Process.GetCurrentProcess())
                        using (var helper=Process.Start(LocalProcess(path,action+self.Id)))
                            if (helper!=null) return true;
                    }
                }
            }
        } catch (Exception error) {
            Report("Launcher replacement deferred. "+error.GetBaseException().Message);
        }
        // Keep this one worker alive long enough to finish staging if the
        // player immediately clicks Play or closes the dashboard. The UI and
        // game never wait for it. The game lock is held only during a swap.
        var worker=new Thread(new ThreadStart(delegate { RefreshDashboard(true); }));
        worker.Name="Vice Visor launcher check";
        worker.Start();
        return false;
    }

    private static void Restart(Updates update,string applied,bool dashboard)
    {
        string path=Path.Combine(DesktopHome,Updates.LauncherFile);
        using (File.OpenRead(path)) {
            update.CheckRestart(applied);
            var start=LocalProcess(path,dashboard ? "--home" : "");
            start.EnvironmentVariables[Updates.LauncherResume]="1";
            using (var child=Process.Start(start))
                if (child==null) throw new IOException("Could not reopen Vice Visor.");
        }
    }

    // The parent copied itself to a fixed helper name. Wait for its Windows
    // image lock to disappear, then repeat the signature, version and hash
    // checks. Only relaunch the original mode. No executable paths are inputs.
    private static int FinishDashboardUpdate(bool dashboard,string parent)
    {
        int pid;
        if (!At(Updates.HelperFile) || !Int32.TryParse(parent,out pid) || pid<=0) return 2;
        string applied=null;
        var update=Updates.ForDesktop(Runner,DesktopHome,IsPlaying);
        try {
            try {
                using (var process=Process.GetProcessById(pid))
                    if (!process.WaitForExit(10000)) throw new IOException("Launcher is still busy.");
            } catch (ArgumentException) { /* parent already exited */ }
            bool first,idle;
            using (var desk=new Mutex(true,DashboardLock,out first))
            using (var play=new Mutex(true,GameLock,out idle)) {
                if (!first || !idle) throw new IOException("Another session is active.");
                Report(update.ApplyLauncher(LauncherVersion,
                    (file,version)=>Probe(file,version,update.PinDigest),out applied));
            }
        } catch (Exception error) {
            Report("Launcher update deferred. "+error.GetBaseException().Message);
        }
        try {
            try { Restart(update,applied,dashboard); }
            catch {
                if (applied==null || IsPlaying()) throw;
                bool first,idle;
                using (var desk=new Mutex(true,DashboardLock,out first))
                using (var play=new Mutex(true,GameLock,out idle)) {
                    if (!first || !idle) throw;
                    update.RestoreLauncher(applied);
                }
                Report("Reverted launcher after restart failed.");
                Restart(update,null,dashboard);
            }
            return 0;
        } catch (Exception error) {
            Report("Could not reopen Vice Visor. "+error.GetBaseException().Message);
            return 1;
        }
    }

    [STAThread]
    private static int Main(string[] args)
    {
        string action=args.Length==0 ? "" : args[0];
        if(args.Length==1 && (action=="--character" || action=="--mods" || action=="--check-mods"))
            return ViceVisorMods.App.Main(action=="--mods" ? new string[0] :
                new[]{action=="--check-mods" ? "--check" : "--character"});
        if (args.Length==2 && action=="--probe-launcher") {
            try {
                // Mascot.ReadSheet needs all four 32 x 32 RGBA frames on first paint.
                using (var art=Assembly.GetExecutingAssembly().GetManifestResourceStream("mascot.rgba"))
                    return art!=null && art.Length==16384 &&
                        args[1]==Updates.ForDesktop(Runner,DesktopHome,IsPlaying).PinDigest ? 0 : 1;
            } catch (Exception) { return 1; }
        }
        if (args.Length==2 && (action=="--finish-launcher-home" || action=="--finish-launcher-play"))
            return FinishDashboardUpdate(action=="--finish-launcher-home",args[1]);
        if (args.Length==1 && (action=="--check-launcher" || action=="--update-launcher"))
            return RefreshDashboard(action=="--update-launcher");
        bool city=action=="--larpcity" || action=="--larpcity-s" || action=="--check-larpcity";
        bool preview=action=="--preview" || action=="--check-preview";
        bool life=action=="--life" || action=="--check-life";
        bool studio=life || action=="--studio" || action=="--check-studio";
        bool studioSettings=action=="--enable-studio-updates" || action=="--pause-studio-updates";
        bool studioCheck=action=="--check-studio-updates";
        bool check=action=="--check-larpcity" || action=="--check-life" || action=="--check" || action=="--check-preview" || action=="--check-studio";
        bool maintenance=(!city || check) && args.Length!=0 && action!="--home" && action!="--preview" && action!="--studio" && action!="--life";
        if (args.Length>1 || (maintenance && !check && !studioSettings && !studioCheck && action!="--update" &&
            action!="--apply-pending" && action!="--rollback")) return 2;
        try {
            // The dashboard starts a separate launcher process for each game.
            if ((args.Length==0 || action=="--home") && StartDashboardUpdate(action=="--home")) return 0;
            if (action=="--home") return ViceVisorMods.Home.ShowDashboard(DesktopHome);
            if (check) {
                bool mandy=action=="--check" && ViceVisorMods.MandyPlay.Selected(DesktopHome);
                if(mandy) ViceVisorMods.MandyPlay.RequireTrusted(Updates.ForDesktop(Runner,DesktopHome,IsPlaying).InstalledState());
                var plan=city ? ViceVisorMods.LarpCity.Plan(DesktopHome,GamePath(),false) : Plan(preview,studio,life,mandy);
                Console.WriteLine(plan.FileName);
                Console.WriteLine(plan.Arguments);
                Console.WriteLine(plan.WorkingDirectory);
                Console.WriteLine(plan.EnvironmentVariables["LARP_DATA_DIR"]);
                Console.WriteLine(plan.EnvironmentVariables["LARP_GAME_DIR"]);
                if(city) {
                    Console.WriteLine("LarpCity "+ViceVisorMods.LarpCity.Version+" / separate saves and cache");
                    return 0;
                }
                if(studio) {
                    Console.WriteLine(plan.EnvironmentVariables["LARP_MNK_BINDINGS"]);
                    Console.WriteLine(life ? "Vice Life / personal profile / separate saves" : "Local studio / separate story saves");
                } else {
                    if(mandy) Console.WriteLine("Mandy / separate story saves");
                    if(plan.EnvironmentVariables["VICE_VISOR_STORY_EDITOR"]=="1")
                        Console.WriteLine("Regular saves / Life > Change clothes");
                    if(plan.EnvironmentVariables["VICE_VISOR_EMOTO"]=="1")
                        Console.WriteLine("E-Moto / all four local models verified");
                    else if(!preview && File.Exists(Path.Combine(plan.WorkingDirectory,"mods","ViceVisor.asi")))
                        Console.WriteLine("E-Moto / use included story models with Vice Visor 0.4.4 or later");
                    Console.WriteLine(preview ? "Local preview" : Updates.ForDesktop(Runner,DesktopHome,IsPlaying).InstalledState());
                }
                return 0;
            }
            bool first;
            using (var guard=new Mutex(true,GameLock,out first)) {
                bool running=IsPlaying();
                if (!first || running) {
                    string reason=running ? "A game is already running. Switch to the open game with Alt + Tab." :
                        "Another launch or update is in progress. Wait for it to finish and try again.";
                    if (maintenance) { Report("Update deferred. "+reason); return 3; }
                    throw new LaunchNotice(reason,0);
                }
                if (city) return Play(ViceVisorMods.LarpCity.Plan(DesktopHome,GamePath(),action=="--larpcity-s"),true);
                if (preview) return Play(Plan(true,false));
                // The private Life runner has its own save root and is outside the Studio update channel.
                if (life) return Play(Plan(false,true,true));
                if (studio || studioSettings || studioCheck) {
                    string folder=Path.Combine(DesktopHome,"studio");
                    var channel=Updates.ForDesktop(folder,folder,IsPlaying);
                    // Recovery must precede validation if the previous swap stopped
                    // between files. Maintenance checks never repair or install.
                    bool recovering=channel.StudioInterrupted;
                    if (recovering && !studio)
                        throw new InvalidDataException("Start Studio to recover its previous update first.");
                    if (recovering) channel.RecoverStudio();
                    ViceVisorMods.StudioRuntime.Validate(folder);
                    if (studioCheck) { Console.WriteLine(channel.CheckStudio()); return 0; }
                    if (studioSettings) {
                        Report(channel.SetStudioUpdates(action=="--enable-studio-updates"));
                        return 0;
                    }
                    try {
                        // Give the player one launch of the recovered set before retrying.
                        Report(recovering ? "Studio / Recovered the previous build." :
                            "Studio / "+channel.RefreshStudio());
                    } catch (Exception e) {
                        Report("Studio update unavailable. "+e.GetBaseException().Message);
                        if (channel.StudioInterrupted) throw;
                    }
                    if (IsPlaying()) return 3;
                    return Play(Plan(false,true));
                }
                var updater=Updates.ForDesktop(Runner,DesktopHome,IsPlaying);
                updater.Recover();
                if (action=="--rollback") {
                    updater.Rollback();
                    Report("Restored previous version and paused updates.");
                    return 0;
                }
                var plan=Plan();
                try {
                    Report(maintenance ? updater.Refresh(action!="--apply-pending") : updater.RefreshOnPlay());
                } catch (Exception e) {
                    Report("Update unavailable. "+e.GetBaseException().Message);
                    if (updater.Interrupted) throw;
                    if (maintenance) return 4;
                }
                if (maintenance) return 0;
                if (IsPlaying()) return 3;
                if (ViceVisorMods.MandyPlay.Selected(DesktopHome)) {
                    ViceVisorMods.MandyPlay.Installed.Sync(DesktopHome,Runner,updater.InstalledState,IsPlaying);
                    plan=Plan(mandy:true);
                    if(IsPlaying()) return 3;
                }
                return Play(plan);
            }
        }
        catch (LaunchNotice notice) {
            MessageBox.Show(notice.Message,"Vice Visor",MessageBoxButtons.OK,
                notice.Code==0 ? MessageBoxIcon.Information : MessageBoxIcon.Warning);
            return notice.Code;
        }
        catch (Exception e) {
            if (maintenance) Console.Error.WriteLine(e.Message);
            else MessageBox.Show(e.Message,"Vice Visor",MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }
}
