using System;
using System.IO;
using System.Reflection;

// The one-click installer carries a launcher built from the same desktop
// sources and public key. Stage each file on its destination volume so a
// redirected Desktop works too. Preserve earlier shortcut files together.
internal sealed class DesktopShortcut : IDisposable
{
    private readonly string runner,desktop,home,backup,exe,icon,link;
    private readonly string id=Guid.NewGuid().ToString("N");
    private readonly dynamic shell;
    private string tempExe,tempIcon,tempLink;

    internal DesktopShortcut(string runner,string home,string desktop)
    {
        if (!Directory.Exists(desktop)) throw new DirectoryNotFoundException("Could not find the current user desktop.");
        this.runner=runner;
        this.home=home;
        this.desktop=desktop;
        backup=Path.Combine(home,@"backups\shortcut-"+id);
        exe=Path.Combine(home,"ViceVisor-Launch.exe");
        icon=Path.Combine(home,"ViceVisor-Sunset.ico");
        link=Path.Combine(desktop,"Vice Visor.lnk");
        shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        CheckLink();
    }

    private void CheckLink()
    {
        if (!File.Exists(link)) return;
        dynamic old=shell.CreateShortcut(link);
        string target=old.TargetPath;
        if ((!Same(target,exe) && !Same(target,Path.Combine(home,"ViceVisor.exe")))
            || !String.IsNullOrEmpty((string)old.Arguments))
            throw new IOException("Another shortcut already uses "+link+". Rename it before installing.");
    }

    private static bool Same(string x,string y)
    {
        return String.Equals(x,y,StringComparison.OrdinalIgnoreCase);
    }

    private static void Extract(string path,string name)
    {
        using (var input=Assembly.GetExecutingAssembly().GetManifestResourceStream(name)) {
            if (input==null || input.Length==0) throw new InvalidDataException("Missing setup resource "+name);
            using (var file=new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                input.CopyTo(file);
        }
    }

    internal void Prepare()
    {
        Directory.CreateDirectory(home);
        tempExe=exe+"."+id+".tmp";
        tempIcon=icon+"."+id+".tmp";
        tempLink=Path.Combine(desktop,"Vice Visor-"+id+".lnk");
        Extract(tempExe,Path.GetFileName(exe));
        Extract(tempIcon,Path.GetFileName(icon));
        dynamic shortcut=shell.CreateShortcut(tempLink);
        shortcut.TargetPath=exe;
        shortcut.WorkingDirectory=runner;
        shortcut.Description="Launch Vice Visor for offline story mode";
        shortcut.IconLocation=icon+",0";
        shortcut.Save();
        dynamic saved=shell.CreateShortcut(tempLink);
        if (!Same(saved.TargetPath,exe) || !String.IsNullOrEmpty(saved.Arguments)
            || !Same(saved.WorkingDirectory,runner) || !Same(saved.IconLocation,icon+",0"))
            throw new IOException("Windows could not save the Vice Visor shortcut.");
    }

    private void Replace(string source,string target)
    {
        if (File.Exists(target)) {
            Directory.CreateDirectory(backup);
            File.Copy(target,Path.Combine(backup,Path.GetFileName(target)));
            File.Replace(source,target,null,true);
        } else File.Move(source,target);
    }

    internal void Publish()
    {
        CheckLink();
        Replace(tempExe,exe);
        Replace(tempIcon,icon);
        Replace(tempLink,link);
        if (Directory.Exists(backup)) Console.WriteLine("Previous shortcut files saved in "+backup);
    }

    public void Dispose()
    {
        foreach (string path in new[] { tempExe,tempIcon,tempLink })
            if (File.Exists(path)) File.Delete(path);
    }
}
