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
        for(int i=0;i<3;i++)
        {
            sample.Playing=i==1;
            sample.Preview=i==0 ? null : new Version(0,7,3);
            sample.HasMods=i==0;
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
                var preview=VisibleTile(form,"Life preview  ·  0.7.3");
                Check((preview!=null)==(i!=0),"Show preview only if separately installed");
                if(preview!=null) Check(preview.Enabled!=sample.Playing,"Offline preview must respect an active game");
                var titles=new System.Collections.Generic.HashSet<string>();
                foreach(Control a in form.Controls)
                {
                    titles.Add(a.Text);
                    if(a.Text=="Mods Manager") Check(a.Enabled==sample.HasMods,"manager detection");
                    if(a.Text=="Vice Life") Check(a.Enabled && a.AccessibleDescription.Contains("F10"),"in-game Life guide");
                    if(a.Text=="Dual GPU") Check(a.Enabled!=sample.Playing,"dual GPU settings require an idle game");
                    Check(form.ClientRectangle.Contains(a.Bounds),"control outside form");
                    foreach(Control b in form.Controls)
                        Check(a==b || !a.Bounds.IntersectsWith(b.Bounds),"overlapping controls");
                }
                foreach(var action in new[]{"Mods Manager","Garage","Controller","Vice Life","Runtime","Updates",
                    "Logs","FPS guide","Credits","Buy Joe a coffee","Dual GPU"})
                    Check(titles.Contains(action),"missing dashboard action "+action);
                if(args.Length!=0)
                using(var client=image.Clone(new Rectangle(form.PointToScreen(Point.Empty).X-form.Left,
                    form.PointToScreen(Point.Empty).Y-form.Top,Home.W,Home.H),image.PixelFormat))
                {
                    if(i==0)
                    using(var g=Graphics.FromImage(client))
                        Opening.DrawFrame(g,new Rectangle(602,62,432,192),1190);
                    client.Save(Path.Combine(args[0],i==0 ? "home.png" : i==1 ? "home-busy.png" : "home-preview.png"));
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
