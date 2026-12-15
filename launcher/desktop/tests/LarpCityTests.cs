using System;
using System.IO;
using ViceVisorMods;

internal static class LarpCityTests
{
    private static void Check(bool valid,string message)
    {
        if(!valid) throw new InvalidOperationException(message);
    }

    // Three official Windows FULL zip paths in vendor order. Never start a game.
    public static int Main(string[] args)
    {
        if(args.Length!=3) return 2;
        string temp=Path.Combine(Path.GetTempPath(),"vv-city-"+Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(temp);
        try {
            string game=Path.Combine(temp,"game_scarlett_master.exe");
            File.WriteAllText(game,"fixture");
            Environment.SetEnvironmentVariable("LARP_FRAME_RATE","30");
            Environment.SetEnvironmentVariable("LARP_DATA_DIR","regular");
            Environment.SetEnvironmentVariable("VICE_VISOR_STORY_EDITOR","1");
            for(int i=0;i<args.Length;i++) {
                string home=Path.Combine(temp,"edition "+i);
                Directory.CreateDirectory(home);
                Check(LarpCity.Installed(home)==-1,"new profile");
                bool refused=false;
                try { LarpCity.InstallArchive(home,i,args[(i+1)%args.Length],null); }
                catch(InvalidDataException) { refused=true; }
                Check(refused && LarpCity.Installed(home)==-1,"wrong download refused");
                LarpCity.InstallArchive(home,i,args[i],Console.WriteLine);
                Check(LarpCity.Installed(home)==i,"verified vendor");
                foreach(bool small in new[]{true,false}) {
                    var p=LarpCity.Plan(home,game,small);
                    var env=p.EnvironmentVariables;
                    Check(!p.UseShellExecute && p.Arguments.Contains("series-s")==small,"direct series choice");
                    Check(env["LARP_DATA_DIR"]==Path.Combine(LarpCity.Root(home),"data") &&
                        env["LARP_CACHE_DIR"]==Path.Combine(LarpCity.Root(home),"cache"),"private paths");
                    Check(env["LARP_FRAME_RATE"]==null && env["VICE_VISOR_STORY_EDITOR"]==null &&
                        env["LARP_NO_MODS"]=="1" && env["LARP_TRAINER"]==null,"clean environment");
                }
                string marker=Path.Combine(LarpCity.Root(home),"data","keep.txt");
                File.WriteAllText(marker,"save");
                refused=false;
                try { LarpCity.InstallArchive(home,i,args[i],null); }
                catch(IOException) { refused=true; }
                Check(refused && File.ReadAllText(marker)=="save","refuse overwrite");
                File.AppendAllText(Path.Combine(LarpCity.Root(home),"bin","larp.exe"),"corrupt");
                Check(LarpCity.Installed(home)==-2,"altered runner");
                refused=false;
                try { LarpCity.Plan(home,game,false); } catch(InvalidDataException) { refused=true; }
                Check(refused,"no launch of changed files");
                Console.WriteLine(LarpCity.Vendors[i]+" checks passed.");
            }
        } finally {
            Directory.Delete(temp,true);
        }
        return 0;
    }
}
