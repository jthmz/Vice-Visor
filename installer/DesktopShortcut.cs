using System;
using System.IO;
using System.Reflection;

// The one-click installer carries a launcher and manager built from the
// desktop sources. Stage each file on its destination volume so a
// redirected Desktop works too. Preserve earlier shortcut files together.
internal sealed class DesktopShortcut : IDisposable
{
    private readonly string runner,desktop,home,backup,exe,icon,link,modsExe,modsLink;
    private readonly string id=Guid.NewGuid().ToString("N");
    private readonly dynamic shell;
    private string tempExe,tempIcon,tempLink,tempModsExe,tempModsLink;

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
        modsExe=Path.Combine(home,"ViceVisor-Mods.exe");
        modsLink=Path.Combine(desktop,"Vice Visor Mods.lnk");
        shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        CheckLinks();
    }

    private void CheckLinks()
    {
        CheckLink(link,exe,Path.Combine(home,"ViceVisor.exe"));
        CheckLink(modsLink,modsExe,null);
    }

    private void CheckLink(string path,string expected,string legacy)
    {
        if (Directory.Exists(path)) throw new IOException("Cannot create a shortcut at "+path+".");
        if (!File.Exists(path)) return;
        dynamic old=shell.CreateShortcut(path);
        string target=old.TargetPath;
        bool dashboard=Same(target,exe) && (string)old.Arguments=="--home";
        if ((!Same(target,expected) && (legacy==null || !Same(target,legacy)))
            || (!dashboard && !String.IsNullOrEmpty((string)old.Arguments)))
            throw new IOException("Another shortcut already uses "+path+". Rename it before installing.");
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
        tempModsExe=modsExe+"."+id+".tmp";
        tempIcon=icon+"."+id+".tmp";
        tempLink=Path.Combine(desktop,"Vice Visor-"+id+".lnk");
        tempModsLink=Path.Combine(desktop,"Vice Visor Mods-"+id+".lnk");
        Extract(tempExe,Path.GetFileName(exe));
        Extract(tempIcon,Path.GetFileName(icon));
        Extract(tempModsExe,Path.GetFileName(modsExe));
        PrepareLink(tempLink,exe,runner,icon,"Launch Vice Visor for offline story mode","--home");
        PrepareLink(tempModsLink,modsExe,home,modsExe,"Manage Vice Visor story mods");
    }

    private void PrepareLink(string path,string target,string workingDirectory,string iconFile,string description,string arguments="")
    {
        dynamic shortcut=shell.CreateShortcut(path);
        shortcut.TargetPath=target;
        shortcut.Arguments=arguments;
        shortcut.WorkingDirectory=workingDirectory;
        shortcut.Description=description;
        shortcut.IconLocation=iconFile+",0";
        shortcut.Save();
        dynamic saved=shell.CreateShortcut(path);
        if (!Same(saved.TargetPath,target) || (string)saved.Arguments!=arguments
            || !Same(saved.WorkingDirectory,workingDirectory) || !Same(saved.IconLocation,iconFile+",0"))
            throw new IOException("Windows could not save the shortcut for "+target+".");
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
        CheckLinks();
        Replace(tempModsExe,modsExe);
        Replace(tempExe,exe);
        Replace(tempIcon,icon);
        Replace(tempLink,link);
        Replace(tempModsLink,modsLink);
        if (Directory.Exists(backup)) Console.WriteLine("Previous shortcut files saved in "+backup);
    }

    public void Dispose()
    {
        foreach (string path in new[] { tempExe,tempIcon,tempLink,tempModsExe,tempModsLink })
            if (File.Exists(path)) File.Delete(path);
    }
}
