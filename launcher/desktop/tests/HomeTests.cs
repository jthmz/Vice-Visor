using System;
using System.Drawing;
using System.IO;
using System.Windows.Forms;
using ViceVisorMods;

internal static class HomeTests
{
    private static void Check(bool ok,string reason)
    {
        if(!ok) throw new InvalidOperationException(reason);
    }

    private static Tile VisibleTile(Form panel,string text)
    {
        foreach(Control c in panel.Controls)
            if(c.Visible && c is Tile && c.Text==text) return (Tile)c;
        return null;
    }

    private static string Digest(string path)
    {
        using(var hash=System.Security.Cryptography.SHA256.Create())
            return BitConverter.ToString(hash.ComputeHash(File.ReadAllBytes(path))).Replace("-","");
    }

    [System.Runtime.InteropServices.DllImport("kernel32.dll",CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
    private static extern byte CreateSymbolicLink(string link,string target,uint flags);

    private static void ExpectIsolationFailure(string studio,string reason)
    {
        try { StudioRuntime.CheckIsolation(studio); }
        catch(InvalidDataException) { return; }
        throw new InvalidOperationException(reason);
    }

    private static void CheckStudio(string dir,string[] args)
    {
        string home=Path.Combine(dir,Guid.NewGuid().ToString("N"));
        string studio=Path.Combine(home,"studio"), regular=Path.Combine(home,"normal");
        foreach(bool isolated in new[]{false,true})
        {
            var plan=new System.Diagnostics.ProcessStartInfo {
                WorkingDirectory=isolated ? studio : regular, UseShellExecute=false
            };
            var env=plan.EnvironmentVariables;
            env["VICE_VISOR_STUDIO"]="inherited";
            env["LARP_MODS_DIR"]="other-mods";
            env["LARP_NO_MODS"]="1";
            env["VISE_XINPUT_NO_BOOTSTRAP"]="1";
            env["LARP_MNK_BINDINGS"]="normal-bindings";
            StudioRuntime.Configure(plan,regular,isolated);
            if(isolated)
                Check(env["VICE_VISOR_STUDIO"]=="1" && env["LARP_MODS_DIR"]==null &&
                    env["LARP_NO_MODS"]==null && env["VISE_XINPUT_NO_BOOTSTRAP"]==null &&
                    env["LARP_DATA_DIR"]==Path.Combine(studio,"data") &&
                    env["LARP_MNK_BINDINGS"]==Path.Combine(studio,"bindings.ini"),
                    "Studio saves, bindings and mods isolated from parent");
            else
                Check(env["VICE_VISOR_STUDIO"]==null && env["LARP_MODS_DIR"]=="other-mods" &&
                    env["LARP_NO_MODS"]=="1" && env["VISE_XINPUT_NO_BOOTSTRAP"]=="1" && env["LARP_DATA_DIR"]==regular &&
                    env["LARP_MNK_BINDINGS"]=="normal-bindings","normal and preview preserve existing overrides");
        }
        Check(!Directory.Exists(home),"configuring child environments creates no user files");
        foreach(string name in new[]{"vodka.exe",@"mods\ViceVisor.asi",@"mods\ViceHook.dll",
            "vise.ini",@"profiles\1.0.2.1.json",@"profiles\natives.1.0.2.1.json",
            "xinput1_4.dll","vise_core.dll",@"plugins\modmee.asi",@"plugins\modmee_core\modmee_core.dll"})
        {
            string file=Path.Combine(studio,name);
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            File.WriteAllText(file,"fixture");
        }
        string settings=Path.Combine(studio,@"data\7952987A\settings.ini");
        string hash=Digest(Path.Combine(studio,"vodka.exe"));
        File.WriteAllLines(Path.Combine(studio,"engine-version.txt"),new[]{"0.7.3",hash,hash});
        Check(!StudioRuntime.Available(studio) && !File.Exists(settings),"never fall back to regular settings");
        Directory.CreateDirectory(Path.GetDirectoryName(settings));
        File.WriteAllText(settings,"[picture]");
        string saves=Directory.CreateDirectory(Path.Combine(studio,@"data\7952987A\saves")).FullName;
        ExpectIsolationFailure(studio,"Studio needs a seeded saves folder");
        Directory.CreateDirectory(Path.Combine(saves,"slot"));
        File.WriteAllText(Path.Combine(saves,@"slot\story.dat"),"fixture");
        StudioRuntime.CheckIsolation(studio);
        foreach(string extra in new[]{"ViceHook.dll",@"mods\mandy-love.asi",@"mods\second.DLL",@"plugins\TRAINER.ASI"})
        {
            string file=Path.Combine(studio,extra);
            File.WriteAllText(file,"fixture");
            try { ExpectIsolationFailure(studio,"unexpected plugin accepted: "+extra); }
            finally { File.Delete(file); }
        }
        // Windows may restrict symlink creation. Both the target and links
        // live entirely inside this disposable fixture.
        Directory.CreateDirectory(regular);
        foreach(string name in new[]{@"saves\linked-slot","ram-assist"})
        {
            string link=Path.Combine(Path.GetDirectoryName(settings),name);
            if(CreateSymbolicLink(link,regular,3)==0 && CreateSymbolicLink(link,regular,1)==0)
            {
                Console.WriteLine("Studio link test unavailable on this host: "+name);
                continue;
            }
            try { ExpectIsolationFailure(studio,"Studio accepted linked data: "+name); }
            finally { Directory.Delete(link); }
        }
        StudioRuntime.CheckIsolation(studio);
        Check(!StudioRuntime.Available(studio),"incompatible ViceHook must be rejected");

        foreach(bool playing in new[]{true,false})
        using(var guide=new Handbook(false,true,playing) { Opacity=0 })
        {
            guide.Show();
            Check(VisibleTile(guide,"Play studio")==null,"Studio launch only on Vice Life");
            guide.LifePage();
            Tile action=VisibleTile(guide,"Play studio");
            Check(action!=null && action.Enabled!=playing && action.TabStop &&
                action.AccessibleName.Contains("separate save") && guide.AccessibleDescription.Contains("F5") &&
                guide.AccessibleDescription.Contains("F10"),"Studio launch status, keys and separate saves");
            Check(guide.ClientRectangle.Contains(action.Bounds),"Studio button inside guide");
            foreach(Control control in guide.Controls)
                Check(control==action || !control.Visible || !action.Bounds.IntersectsWith(control.Bounds),
                    "Studio button clear of other guide actions");
            if(!playing && args.Length!=0)
            using(var image=new Bitmap(guide.Width,guide.Height))
            {
                guide.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                using(var client=image.Clone(new Rectangle(guide.PointToScreen(Point.Empty).X-guide.Left,
                    guide.PointToScreen(Point.Empty).Y-guide.Top,guide.ClientSize.Width,guide.ClientSize.Height),image.PixelFormat))
                    client.Save(Path.Combine(args[0],"life-studio.png"));
            }
            action.PerformClick();
            Check((guide.DialogResult==DialogResult.OK)==!playing,"only enabled Studio submits the launch");
        }
    }

    private static void CheckSourceChoice(string root)
    {
        string home=Directory.CreateDirectory(Path.Combine(root,Guid.NewGuid().ToString("N"))).FullName;
        const string sha="a12f892391abcd12345678ab1234567890abcdef";
        string folder=Path.Combine(home,"sources",sha.Substring(0,12)+"-99ff11223344");
        foreach(string file in new[]{".larp-root","Cargo.toml","Cargo.lock","rust-toolchain.toml",
            @".cargo\config.toml",@"scripts\build-vice-visor-plugin.ps1",@"plugins\vice-visor\plugin.cpp",
            @"apps\larp\src\main.rs",@"apps\larp\build.rs",@"crates\larp-hle\src\settings\visor.rs",
            @"shaders\replace\README.md",@"third-party\libdeflate-1.27\libdeflate.h"})
        {
            string path=Path.Combine(folder,file);
            Directory.CreateDirectory(Path.GetDirectoryName(path));
            File.WriteAllText(path,"fixture");
        }
        string manifest=Path.Combine(folder,@"apps\larp\Cargo.toml");
        File.WriteAllText(manifest,"[package]\nversion = \"0.7.3\"\n[dependencies]\nversion = \"0.0.0\"\n");
        var selected=SourceChoice.From(folder,sha);
        selected.Save(home);
        var loaded=SourceChoice.Load(home);
        Check(loaded.Commit==sha && loaded.Folder==folder && loaded.Engine.ToString()=="0.7.3" && loaded.NeedsBuild,
              "checked source selection survives restart");
        string result=Path.Combine(home,@"builds\20261214-114455-12345abcde");
        string runner=Path.Combine(result,"vodka.exe"),plugin=Path.Combine(result,@"mods\ViceVisor.asi");
        Directory.CreateDirectory(Path.GetDirectoryName(plugin));
        File.WriteAllText(runner,"test runner");
        File.WriteAllText(plugin,"test plugin");
        loaded.Result=result;
        loaded.Save(home);
        Check(!SourceChoice.Load(home).NeedsBuild,"completed test build is remembered");
        string marker=Path.Combine(home,"engine-version.txt");
        File.WriteAllLines(marker,new[]{"0.7.3",Digest(runner),Digest(plugin)});
        Check(SourceChoice.ActiveEngine(home,runner).ToString()=="0.7.3","active version checks both hashes");
        File.WriteAllText(plugin,"different");
        Check(SourceChoice.ActiveEngine(home,runner)==null,"stale plugin fingerprint");
        File.WriteAllText(plugin,"test plugin");
        File.WriteAllText(runner,"different");
        Check(SourceChoice.ActiveEngine(home,runner)==null,"stale runner fingerprint");
        File.Delete(plugin);
        Check(SourceChoice.Load(home).NeedsBuild,"missing artifact needs rebuilding");
        SourceChoice.From(folder).Save(home);
        Check(SourceChoice.Load(home).Commit==sha,"manual folder choices stay transient");
        File.Delete(Path.Combine(folder,"Cargo.lock"));
        Check(SourceChoice.Load(home)==null,"invalidated snapshot can be replaced with a fresh download");
        File.WriteAllLines(Path.Combine(home,@"sources\selection.txt"),new[]{sha,@"..\other",""});
        Check(SourceChoice.Load(home)==null,"private source selection cannot escape its folder");
        const string verified="Verified stable 0.3.1",available="Available 0.3.2 from GitHub.";
        Check(RuntimePanel.CanOffer(available,verified,false,false),"signed release eligible");
        Check(!RuntimePanel.CanOffer("Current version 0.3.1.",verified,false,false) &&
              !RuntimePanel.CanOffer(available,verified,false,true) &&
              !RuntimePanel.CanOffer(available,"Recovery pending",false,false) &&
              !RuntimePanel.CanOffer(available,"No signed receipt",true,false) &&
              !RuntimePanel.CanOffer(available,"Local files differ from 0.3.1",false,false),
              "no install offer for local rebuilds, paused or current releases");
    }

    private static void CheckPrompt(RuntimePrompt prompt,string action,string fixture,string[] args)
    {
        using(prompt)
        {
            prompt.Opacity=0;
            prompt.Show();
            var cancel=VisibleTile(prompt,"Cancel");
            var proceed=VisibleTile(prompt,action);
            Check(cancel!=null && proceed!=null,"confirmation actions");
            Check(prompt.ActiveControl==cancel && prompt.AcceptButton==cancel &&
                prompt.CancelButton==cancel && cancel.DialogResult==DialogResult.Cancel,
                "Enter and Escape must cancel by default");
            Check(proceed.DialogResult==DialogResult.OK && proceed.AccessibleName==action,
                "only the named action should approve");
            foreach(Control a in prompt.Controls)
            {
                Check(prompt.ClientRectangle.Contains(a.Bounds),"confirmation controls outside prompt");
                foreach(Control b in prompt.Controls)
                    Check(a==b || !a.Bounds.IntersectsWith(b.Bounds),"confirmation controls overlap");
            }
            if(args.Length!=0)
            using(var image=new Bitmap(prompt.Width,prompt.Height))
            {
                prompt.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                image.Save(Path.Combine(args[0],fixture+".png"));
            }
            cancel.PerformClick();
            Check(prompt.DialogResult==DialogResult.Cancel,"cancel never confirms");
        }
    }

    [STAThread]
    public static int Main(string[] args)
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        string dir=AppDomain.CurrentDomain.BaseDirectory;
        var sample=new Home.Status { Total=64,Available=42.4,HasMods=true,HasLogs=true };
        string config=Path.Combine(dir,Guid.NewGuid().ToString("N")+".ini");
        sample.ReadSettings(config);
        Check(sample.Dual=="Off" && sample.Ram=="Off","new install defaults");
        File.WriteAllText(config,"; dual_gpu = auto\r\nram_assist = auto\r\ndual_gpu = default\r\n");
        sample.ReadSettings(config);
        Check(sample.Ram=="Auto" && sample.Dual=="Off","existing settings");
        var saved="ram_assist = 128 GiB + guard\r\ndual_gpu = test ; guest setting\r\n";
        File.WriteAllText(config,saved);
        sample.ReadSettings(config);
        Check(sample.Ram=="128 GiB + guard" && sample.Dual=="Test","custom settings");
        Check(File.ReadAllText(config)==saved,"reading the profile must never save it");
        File.Delete(config);
        var refreshed=new Home.Status { Ram=sample.Ram,Dual=sample.Dual };
        refreshed.ReadSettings(config);
        Check(refreshed.Ram=="Off" && refreshed.Dual=="Off","missing settings must not show old mode labels");
        string studio=Directory.CreateDirectory(Path.Combine(dir,Guid.NewGuid().ToString("N"))).FullName;
        string record=Path.Combine(Directory.CreateDirectory(Path.Combine(studio,@"data\7952987A\ram-assist")).FullName,"vice-life.txt");
        Check(!LifeSummary.Read(studio).Started && !LifeSummary.Read(studio).Unknown,"new resident");
        string fields="1 0 3 2 1 2 2 0 0 1 0 1450 1 100 90 65 0 0 0 0 0 0 0 0\n0\n-\n-\n-\n-\n-\n-\n-\n";
        string book="VV-LIFE-2 1\nLucia\n"+fields+"Joe Wilkes\n"+fields+"Mandy\n"+fields;
        File.WriteAllText(record,book);
        LifeSummary summary=LifeSummary.Read(studio);
        Check(summary.Started && summary.Name=="JOE WILKES" && summary.Day==1 && summary.Cash==1450 &&
            !summary.Unknown && File.ReadAllText(record)==book,"current resident, no edits");
        File.WriteAllText(record,book.Substring(0,book.Length-10));
        Check(LifeSummary.Read(studio).Unknown && !LifeSummary.Read(studio).Started,"do not present broken saves as new");
        File.WriteAllText(record,new string('x',4097));
        Check(LifeSummary.Read(studio).Unknown,"reject oversized life profiles");
        for(int i=0;i<7;i++)
        {
            sample.Playing=i==1;
            sample.Studio=i==3 || i==4 || i==6;
            sample.StudioBroken=i==5;
            sample.Resident=i==4 ? summary : new LifeSummary();
            sample.Release="STABLE  0.3.1";
            sample.Launcher="1.1.0";
            sample.Preview=i==0 || i==6 ? null : new Version(0,7,3);
            sample.HasMods=i==0 || sample.Studio;
            if(i==0) sample.Ram="Auto";
            else sample.Ram="128 GiB + guard";
            using(var form=new Home(dir,sample))
            using(var image=new Bitmap(form.Width,form.Height))
            {
                form.ShowInTaskbar=false;
                form.Opacity=0;
                form.Show();
                form.DrawToBitmap(image,new Rectangle(0,0,image.Width,image.Height));
                var play=(Button)form.AcceptButton;
                Check(play.Enabled!=sample.Playing,"Play must respect an active game");
                var preview=VisibleTile(form,"Local preview  ·  0.7.3  ·  Story saves");
                Check((preview!=null)==(sample.Preview!=null && !sample.UsePreview),"no duplicate play actions");
                if(preview!=null)
                {
                    Check(preview.Enabled!=sample.Playing,"Offline preview must respect an active game");
                    Check(play!=preview && play.AccessibleName.Contains("STABLE"),"preview never becomes default");
                    Check(preview.TabStop && preview.AccessibleName==preview.Text &&
                        preview.AccessibleDescription.Contains("F10") && preview.AccessibleDescription.Contains("story saves"),
                        "preview keyboard access and save disclosure");
                }
                string[] actions={"Open Updates","Game running","Play Life preview","Start Vice Life",
                    "Continue Vice Life","Check Studio","Start Vice Life"};
                Tile lifeAction=null;
                foreach(Control c in form.Controls)
                    if(c!=play && c.Text==actions[i] && c.Visible) lifeAction=(Tile)c;
                Check(lifeAction!=null && lifeAction.Enabled!=sample.Playing && lifeAction.TabStop &&
                    lifeAction.AccessibleName==lifeAction.Text,"Life is a separate accessible non-default action");
                Check(!sample.Studio || lifeAction.AccessibleDescription.Contains("separate story saves"),"Studio saves explained");
                Check(!sample.UsePreview || lifeAction.AccessibleDescription.Contains("normal story saves"),"shared saves explained");
                Check(!sample.StudioBroken || !sample.UsePreview,"broken Studio never redirects players to regular saves");
                var titles=new System.Collections.Generic.HashSet<string>();
                foreach(Control a in form.Controls)
                {
                    titles.Add(a.Text);
                    if(a.Text=="Mods Manager") Check(a.Enabled==sample.HasMods,"manager detection");
                    if(a.Text=="Vice Life") Check(a.Enabled && a.AccessibleDescription.Contains("F10") &&
                        a.AccessibleDescription.Contains("Studio quick guide")==sample.Studio,"in-game Life guide");
                    if(a.Text=="Dual GPU") Check(a.Enabled!=sample.Playing,"dual GPU settings require an idle game");
                    if(a.Text=="Vice Visor website") Check(a.Enabled && a.TabStop && a!=form.AcceptButton &&
                        a.AccessibleDescription.Contains("https://vice-visor.lovable.app/") &&
                        a.AccessibleDescription.Contains("F10"),"player site is optional, accessible and separate from Play");
                    Check(form.ClientRectangle.Contains(a.Bounds),"control outside form");
                    foreach(Control b in form.Controls)
                        Check(a==b || !a.Bounds.IntersectsWith(b.Bounds),"overlapping controls");
                }
                foreach(var action in new[]{"Mods Manager","Garage","Controller","Vice Life","Runtime","Updates",
                    "Logs","FPS guide","Credits","Buy Joe a coffee","Dual GPU","Vice Visor website"})
                    Check(titles.Contains(action),"missing dashboard action "+action);
                if(args.Length!=0)
                using(var client=image.Clone(new Rectangle(form.PointToScreen(Point.Empty).X-form.Left,
                    form.PointToScreen(Point.Empty).Y-form.Top,Home.W,Home.H),image.PixelFormat))
                {
                    if(i==0)
                    using(var g=Graphics.FromImage(client))
                        Opening.DrawFrame(g,new Rectangle(602,62,432,192),1190);
                    client.Save(Path.Combine(args[0],i==0 ? "home.png" : i==1 ? "home-busy.png" :
                        i==3 ? "home-studio.png" : i==4 ? "home-resume.png" :
                        i==5 ? "home-repair.png" : i==6 ? "home-only-studio.png" : "home-preview.png"));
                }
            }
        }
        using(var guide=new Handbook(false) { Opacity=0 })
        {
            guide.Show();
            foreach(string page in new[]{"garage","controller","life"})
            {
                if(page=="life") VisibleTile(guide,"Vice Life").PerformClick();
                else guide.Page(page=="controller");
                Check(VisibleTile(guide,"Vice Life").Selected==(page=="life"),"Life page navigation");
                if(page=="life")
                    Check(guide.AccessibleDescription.Contains("Life preview") &&
                          guide.AccessibleDescription.Contains("F10") && guide.AccessibleDescription.Contains("Menu or Options") &&
                          guide.AccessibleDescription.Contains("Locked doors"),"Life keyboard, controller and home guide");
                int shown=0;
                foreach(Tile a in guide.Controls)
                {
                    if(!a.Visible) continue;
                    shown++;
                    Check(guide.ClientRectangle.Contains(a.Bounds),"guide control outside page");
                    foreach(Control b in guide.Controls)
                        Check(a==b || !b.Visible || !a.Bounds.IntersectsWith(b.Bounds),"guide controls overlap");
                    if(a.Top>110) { a.PerformClick(); Check(a.Selected,"garage tour preview not selected"); }
                }
                Check(shown==(page=="garage" ? 9 : 4),"guide navigation");
                if(args.Length==0) continue;
                using(var image=new Bitmap(guide.Width,guide.Height))
                {
                    guide.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                    using(var client=image.Clone(new Rectangle(guide.PointToScreen(Point.Empty).X-guide.Left,
                        guide.PointToScreen(Point.Empty).Y-guide.Top,guide.ClientSize.Width,guide.ClientSize.Height),image.PixelFormat))
                        client.Save(Path.Combine(args[0],page+".png"));
                }
            }
        }
        string resume=Updates.LauncherResume;
        string inherited=Environment.GetEnvironmentVariable(resume);
        Check(Home.ChildPlan(Application.ExecutablePath).EnvironmentVariables[resume]=="1",
            "Play continues the dashboard session without checking the launcher twice");
        foreach(string mode in new[]{"--preview","--studio"})
            Check(Home.ChildPlan(Application.ExecutablePath,mode).EnvironmentVariables[resume]==inherited,
                "only regular Play marks the dashboard handoff");
        Check(Home.ChildPlan(Path.Combine(dir,"ViceVisor-Mods.exe")).EnvironmentVariables[resume]==inherited &&
            Environment.GetEnvironmentVariable(resume)==inherited,"no marker leaked to Mods Manager or the user's session");
        CheckStudio(dir,args);
        CheckSourceChoice(dir);
        CheckPrompt(RuntimePrompt.ForUpdate(false,"Verified stable 0.3.1"),"Install update","update-confirm",args);
        CheckPrompt(RuntimePrompt.ForUpdate(false,"No signed receipt"),"Install update","update-unknown",args);
        CheckPrompt(RuntimePrompt.ForUpdate(true,"Recovery pending"),"Recover files","update-recover",args);
        CheckPrompt(RuntimePrompt.ForBuild(@"C:\Code\Games & Projects\"+new string('V',150)),
            "Start build","build-confirm",args);
        Check(RuntimePanel.ProfileResult(0).Contains("in place"),"profile applied");
        Check(RuntimePanel.ProfileResult(1).Contains("could not"),"profile failed");
        Check(RuntimePanel.ProfileResult(2).Contains("administrator"),"profile needs approval");
        Check(RuntimePanel.ProfileResult(3).Contains("No applicable"),"no NVIDIA driver");
        var catalog=RuntimeFiles.Catalog;
        var rows=new RuntimeFiles.Row[catalog.Length];
        for(int i=0;i<catalog.Length;i++)
            rows[i]=new RuntimeFiles.Row { Index=i,Name=catalog[i].Name,Detail=catalog[i].Detail,
                Optional=catalog[i].Optional,Ready=i!=1,CanInstall=i==1,Status=i!=1 ? "Verified":"Missing" };
        using(var window=new RuntimePanel(dir,rows) { ShowInTaskbar=false, Opacity=0 })
        {
            window.Show();
            for(int i=0;i<3;i++)
            {
                if(i==1) VisibleTile(window,"Updates").PerformClick();
                if(i==2) {
                    window.Log("Downloaded Vice Visor main at a12f892.");
                    window.SelectSource(new SourceChoice { Folder=@"C:\Preview\sources\a12f892",Commit="a12f892",
                        Engine=new Version(0,7,3) });
                }
                Check((VisibleTile(window,"Check for updates")!=null)==(i!=0),"update action visibility");
                foreach(string text in new[]{"Update source","Choose folder","Build","Open builds"})
                    Check((VisibleTile(window,text)!=null)==(i!=0),"build action visibility "+text);
                if(i>0) Check(VisibleTile(window,"Build").Enabled==(i==2),"build needs a selected source");
                int visible=0;
                foreach(Control a in window.Controls)
                {
                    if(!a.Visible) continue;
                    visible++;
                    Check(window.ClientRectangle.Contains(a.Bounds),"runtime controls outside form");
                    foreach(Control b in window.Controls)
                        Check(!b.Visible || a==b || !a.Bounds.IntersectsWith(b.Bounds),"runtime controls overlap");
                }
                Check(visible==(i==0 ? 7+catalog.Length : 8),"runtime page controls");
                if(args.Length==0) continue;
                using(var image=new Bitmap(window.Width,window.Height))
                {
                    window.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                    using(var client=image.Clone(new Rectangle(window.PointToScreen(Point.Empty).X-window.Left,
                        window.PointToScreen(Point.Empty).Y-window.Top,window.ClientSize.Width,window.ClientSize.Height),image.PixelFormat))
                        client.Save(Path.Combine(args[0],i==0 ? "runtime.png" : i==1 ? "builds.png" : "advanced.png"));
                }
            }
            VisibleTile(window,"Runtime files").PerformClick();
            Check(VisibleTile(window,"Install missing").Enabled,"missing standard package can be installed");
            VisibleTile(window,"Updates").PerformClick();
            Check(VisibleTile(window,"Build").Enabled,"tab switch retains the selected source");
            foreach(Control c in window.Controls) if(c is TextBox) {
                var activity=(TextBox)c;
                Check(activity.ReadOnly && activity.Text.Contains("Source ready.") && !activity.Text.Contains("Install missing"),
                    "read-only activity survives tab changes without runtime scan hints");
                for(int i=0;i<12;i++) window.Log(new string('a',4500));
                window.Log("Newest message");
                Check(activity.TextLength<49000 && activity.Text.EndsWith("Newest message"),"recent log stays bounded");
            }
        }
        using(var window=new RuntimePanel(dir,rows) { StartOnUpdates=true,ShowInTaskbar=false,Opacity=0 })
        {
            window.Show();
            Check(VisibleTile(window,"Check for updates")!=null && VisibleTile(window,"Install missing")==null,
                "the Updates shortcut opens the correct page");
        }
        foreach(var row in rows)
        {
            row.Ready=!row.Optional;
            row.CanInstall=row.Optional;
            row.Status=row.Ready ? "Verified" : "Missing";
        }
        using(var window=new RuntimePanel(dir,rows,true) { ShowInTaskbar=false, Opacity=0 })
        {
            window.Show();
            Check(!VisibleTile(window,"Install missing").Enabled,"extras excluded by default");
            VisibleTile(window,"Include extras").PerformClick();
            Check(VisibleTile(window,"Install all missing").Enabled,"extras included on request");
            VisibleTile(window,"Updates").PerformClick();
            Check(!VisibleTile(window,"Updates paused").Enabled,"paused updates cannot install");
        }
        Console.WriteLine("Dashboard, Vice Life guide, update and build controls, source selection, engine labels and runtime checks passed.");
        return 0;
    }
}
