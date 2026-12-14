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
[assembly: AssemblyVersion("1.0.0.0")]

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

    private static ProcessStartInfo Plan(bool preview=false,bool studio=false)
    {
        string config = Path.Combine(Home,"config.json");
        string dir=studio ? Path.Combine(DesktopHome,"studio") :
            preview ? Path.Combine(DesktopHome,"preview") : Runner;
        string exe=Path.Combine(dir,"vodka.exe");
        if(studio) ViceVisorMods.StudioRuntime.Validate(dir);
        if(preview && ViceVisorMods.SourceChoice.ActiveEngine(dir,exe)==null)
            throw new InvalidDataException("The local preview has changed. Rebuild the preview before starting it.");
        Require(config);
        Require(exe);
        Require(Path.Combine(dir,@"mods\ViceHook.dll"));
        Require(Path.Combine(dir,@"mods\ViceVisor.asi"));
        Preferences settings = new JavaScriptSerializer().Deserialize<Preferences>(File.ReadAllText(config));
        if (settings==null || string.IsNullOrWhiteSpace(settings.GameExe))
            throw new InvalidDataException("Please set the game path in Americas Launcher.");
        string game = settings.GameExe;
        if (!Path.IsPathRooted(game)) game = Path.Combine(settings.GameFolder, game);
        game = Path.GetFullPath(game);
        if (!String.Equals(Path.GetFileName(game), "game_scarlett_master.exe", StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("Please check the game path in Americas Launcher.");
        Require(game);
        var plan = new ProcessStartInfo(exe, "run \"" + game + "\" --execute");
        plan.WorkingDirectory = dir;
        plan.UseShellExecute = false;
        plan.CreateNoWindow = true;
        plan.RedirectStandardOutput = true;
        plan.RedirectStandardError = true;
        plan.EnvironmentVariables["LARP_GAME_DIR"] = Path.GetDirectoryName(game);
        ViceVisorMods.StudioRuntime.Configure(plan,Data,studio);
        return plan;
    }

    private static int Play(ProcessStartInfo plan)
    {
        Directory.CreateDirectory(Logs);
        string path = Path.Combine(Logs,DateTime.Now.ToString("yyyyMMdd-HHmmss-fff")+".log");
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
            if (!game.Start()) throw new InvalidOperationException("VODKA could not start.");
            game.BeginOutputReadLine();
            game.BeginErrorReadLine();
            game.WaitForExit();
            if (game.ExitCode!=0)
                MessageBox.Show("VODKA exited with code "+game.ExitCode+".\n\nThe game log is at\n"+path,
                    "Vice Visor", MessageBoxButtons.OK,MessageBoxIcon.Warning);
            return game.ExitCode;
        }
    }

    private static bool IsPlaying()
    {
        var active=Process.GetProcessesByName("vodka");
        foreach (var p in active) p.Dispose();
        return active.Length!=0;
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

    [STAThread]
    private static int Main(string[] args)
    {
        string action=args.Length==0 ? "" : args[0];
        bool preview=action=="--preview" || action=="--check-preview";
        bool studio=action=="--studio" || action=="--check-studio";
        bool check=action=="--check" || action=="--check-preview" || action=="--check-studio";
        bool maintenance=args.Length!=0 && action!="--home" && action!="--preview" && action!="--studio";
        if (args.Length>1 || (maintenance && !check && action!="--update" &&
            action!="--apply-pending" && action!="--rollback")) return 2;
        try {
            // The dashboard starts a separate launcher process for each game.
            if (action=="--home") return ViceVisorMods.Home.ShowDashboard(DesktopHome);
            if (check) {
                var plan=Plan(preview,studio);
                Console.WriteLine(plan.FileName);
                Console.WriteLine(plan.Arguments);
                Console.WriteLine(plan.WorkingDirectory);
                Console.WriteLine(plan.EnvironmentVariables["LARP_DATA_DIR"]);
                Console.WriteLine(plan.EnvironmentVariables["LARP_GAME_DIR"]);
                if(studio) {
                    Console.WriteLine(plan.EnvironmentVariables["LARP_MNK_BINDINGS"]);
                    Console.WriteLine("Local studio / separate story saves");
                } else Console.WriteLine(preview ? "Local preview" : Updates.ForDesktop(Runner,DesktopHome,IsPlaying).InstalledState());
                return 0;
            }
            bool first;
            using (var guard=new Mutex(true,@"Local\ViceVisor.OfflineLaunch",out first)) {
                if (!first || IsPlaying()) {
                    if (maintenance) { Report("Update deferred while VODKA is open."); return 3; }
                    MessageBox.Show("VODKA is already running. Switch to the open game with Alt + Tab.",
                        "Vice Visor",MessageBoxButtons.OK,MessageBoxIcon.Information);
                    return 0;
                }
                // All channels use the same launch mutex. A local build
                // cannot consume a signed release or change its receipt.
                if (preview || studio) return Play(Plan(preview,studio));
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
                return Play(plan);
            }
        }
        catch (Exception e) {
            if (maintenance) Console.Error.WriteLine(e.Message);
            else MessageBox.Show(e.Message,"Vice Visor",MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }
}
