// Built locally with the same updater and RSA public key as the shortcut.
using System;
using System.Diagnostics;
using System.IO;
using System.Security.Cryptography;
using System.Threading;
using System.Web.Script.Serialization;

internal static class Setup
{
    // bin/ViceHook.dll in the pinned Windows x64 v0.9.0 archive. See docs/install.md.
    private const string HookSha256 = "09A195F4CA558CF93AC284F2EFB161A5BD6958C11A4FDE89C2E689F049151541";

    private sealed class Preferences
    {
        public string GameExe { get; set; }
        public string GameFolder { get; set; }
    }

    private static bool Playing()
    {
        foreach (var name in new[] { "vodka", "game_scarlett_master" }) {
            var processes=Process.GetProcessesByName(name);
            foreach (var p in processes) p.Dispose();
            if (processes.Length!=0) return true;
        }
        return false;
    }

    // Read-only preflight. The test suite supplies a disposable layout and
    // an inert fixture hash. No path, hash or release URL is accepted on the CLI.
    internal static string Check(string home,string hookHash,Func<bool> playing)
    {
        if (playing()) throw new InvalidOperationException("Close VODKA and your game before installing.");
        string dir=Path.Combine(home,@"sources\vodka\target\release");
        if (!File.Exists(Path.Combine(dir,"vodka.exe")))
            throw new FileNotFoundException("Install VODKA through Americas Launcher first. Expected vodka.exe in "+dir);
        string config=Path.Combine(home,"config.json");
        const string gameError="Choose your game folder and game_scarlett_master.exe in Americas Launcher first.";
        if (!File.Exists(config)) throw new FileNotFoundException(gameError);
        Preferences settings;
        try { settings=new JavaScriptSerializer().Deserialize<Preferences>(File.ReadAllText(config)); }
        catch (ArgumentException) { throw new InvalidDataException(gameError); }
        if (settings==null || String.IsNullOrWhiteSpace(settings.GameExe))
            throw new InvalidDataException(gameError);
        string game=settings.GameExe;
        if (!Path.IsPathRooted(game)) {
            if (String.IsNullOrWhiteSpace(settings.GameFolder) || !Path.IsPathRooted(settings.GameFolder))
                throw new InvalidDataException(gameError);
            game=Path.Combine(settings.GameFolder,game);
        }
        if (!String.Equals(Path.GetFileName(game),"game_scarlett_master.exe",StringComparison.OrdinalIgnoreCase)
            || !File.Exists(game)) throw new InvalidDataException(gameError);

        string hook=Path.Combine(dir,@"mods\ViceHook.dll");
        if (!File.Exists(hook))
            throw new FileNotFoundException("Install only bin\\ViceHook.dll from ViceHook 0.9.0 at "+hook+". See docs\\install.md.");
        using (var sha=SHA256.Create())
        using (var input=File.OpenRead(hook)) {
            if (BitConverter.ToString(sha.ComputeHash(input)).Replace("-","")!=hookHash)
                throw new InvalidDataException("Unrecognized ViceHook.dll. This installer requires the official Windows x64 0.9.0 file. See docs\\install.md.");
        }
        return dir;
    }

    private static int Install(bool checkOnly)
    {
        string local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        string state=Path.Combine(local,"ViceVisor");
        string dir=Check(Path.Combine(local,"AmericasLauncher"),HookSha256,Playing);
        Console.WriteLine("Found VODKA, the configured game path and ViceHook 0.9.0.");
        if (File.Exists(Path.Combine(state,"updates-off")))
            throw new InvalidOperationException("Updates are paused. See docs\\desktop-updates.md to resume before installing.");
        using (var shortcut=new DesktopShortcut(dir,state,Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory))) {
            if (checkOnly) {
                Console.WriteLine("Local prerequisites passed. No downloads or installation requested.");
                return 0;
            }
            shortcut.Prepare();
            Console.WriteLine("Checking the latest stable release and its publisher signature...");
            var updater=Updates.ForDesktop(dir,state,Playing);
            Console.WriteLine(updater.Install());
            if (Directory.Exists(Path.Combine(state,"previous")))
                Console.WriteLine("Previous files saved in "+Path.Combine(state,"previous"));
            try { shortcut.Publish(); }
            catch {
                Console.Error.WriteLine("The signed files are ready. Close Vice Visor Mods and run setup again to repair the shortcuts.");
                throw;
            }
            Console.WriteLine("Ready. Launch Vice Visor from the desktop. F10 opens the menu and F9 shows live stats.");
            Console.WriteLine("The shortcut checks for signed updates before play.");
            Console.WriteLine("Use Vice Visor Mods on the desktop to install Mandy Love separately. Setup leaves your story mods alone.");
            return 0;
        }
    }

    private static int Main(string[] args)
    {
        if (args.Length>1 || (args.Length==1 && args[0]!="--check")) return 2;
        try {
            bool first;
            using (var guard=new Mutex(true,@"Local\ViceVisor.OfflineLaunch",out first)) {
                if (!first) throw new InvalidOperationException("Close the open game or Vice Visor setup, then try again.");
                try { return Install(args.Length==1); }
                finally { guard.ReleaseMutex(); }
            }
        } catch (Exception e) {
            Console.Error.WriteLine(e.GetBaseException().Message);
            return 1;
        }
    }
}
