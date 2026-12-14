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
        for(int i=0;i<2;i++)
        {
            sample.Playing=i==1;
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
                foreach(Control a in form.Controls)
                {
                    if(a.Text=="Mods Manager") Check(a.Enabled==sample.HasMods,"manager detection");
                    Check(form.ClientRectangle.Contains(a.Bounds),"control outside form");
                    foreach(Control b in form.Controls)
                        Check(a==b || !a.Bounds.IntersectsWith(b.Bounds),"overlapping controls");
                }
                if(args.Length!=0)
                using(var client=image.Clone(new Rectangle(form.PointToScreen(Point.Empty).X-form.Left,
                    form.PointToScreen(Point.Empty).Y-form.Top,Home.W,Home.H),image.PixelFormat))
                {
                    if(i==0)
                    using(var g=Graphics.FromImage(client))
                        Opening.DrawFrame(g,new Rectangle(602,62,432,192),1190);
                    client.Save(Path.Combine(args[0],i==0 ? "home.png" : "home-busy.png"));
                }
            }
        }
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
            for(int i=0;i<2;i++)
            {
                window.Page(i==1);
                int visible=0;
                foreach(Control a in window.Controls)
                {
                    if(!a.Visible) continue;
                    visible++;
                    Check(window.ClientRectangle.Contains(a.Bounds),"runtime controls outside form");
                    foreach(Control b in window.Controls)
                        Check(!b.Visible || a==b || !a.Bounds.IntersectsWith(b.Bounds),"runtime controls overlap");
                }
                Check(visible==(i==0 ? 7+catalog.Length : 7),"runtime page controls");
                if(args.Length==0) continue;
                using(var image=new Bitmap(window.Width,window.Height))
                {
                    window.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                    using(var client=image.Clone(new Rectangle(window.PointToScreen(Point.Empty).X-window.Left,
                        window.PointToScreen(Point.Empty).Y-window.Top,window.ClientSize.Width,window.ClientSize.Height),image.PixelFormat))
                        client.Save(Path.Combine(args[0],i==0 ? "runtime.png":"builds.png"));
                }
            }
        }
        Console.WriteLine("Dashboard profiles, read-only behavior, layout, runtime pages and NVIDIA messages passed.");
        return 0;
    }
}
