using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Threading;
using System.Windows.Forms;

namespace ViceVisorMods
{
    internal static class ModsUiTests
    {
        private static Tile Find(Manager app, string title)
        {
            foreach (Tile t in app.Controls) if (t.Text==title) return t;
            throw new Exception("Missing "+title);
        }

        private static void Assert(bool condition,string reason)
        {
            if (!condition) throw new Exception(reason);
        }

        private static void Render(Manager app,string name)
        {
            string folder=Environment.GetEnvironmentVariable("VV_MODS_PREVIEWS");
            if (String.IsNullOrWhiteSpace(folder)) return;
            Directory.CreateDirectory(folder);
            using (var img=new Bitmap(app.Width,app.Height))
            {
                app.DrawToBitmap(img,new Rectangle(Point.Empty,img.Size));
                using(var crop=img.Clone(new Rectangle(app.PointToScreen(Point.Empty).X-app.Left,
                    app.PointToScreen(Point.Empty).Y-app.Top,app.ClientSize.Width,app.ClientSize.Height),img.PixelFormat))
                    crop.Save(Path.Combine(folder,name+".png"),ImageFormat.Png);
            }
        }

        private static void Click(Manager app,string button)
        {
            var tile=Find(app,button);
            Assert(tile.Enabled,"Unavailable "+button);
            tile.PerformClick();
            var limit=DateTime.Now.AddSeconds(15);
            while(!Find(app,"Refresh").Enabled)
            {
                if (DateTime.Now>limit) throw new Exception("Stalled "+button);
                Application.DoEvents();
                Thread.Sleep(5);
            }
            Application.DoEvents();
        }

        private static void Test(string sandbox)
        {
            var f=new ModStoreTests.Fixture(sandbox);
            f.AddSave();
            Directory.CreateDirectory(f.Store.Home);
            var payment=new Uri(Manager.CoffeeLink);
            Assert(payment.Scheme=="https" && payment.Host=="www.paypal.com" && payment.AbsolutePath=="/donate/"
                && payment.Query=="?hosted_button_id=P9R2QD2ZAKKN6","Joe's hosted PayPal page only");
            using (var ui=new Manager(f.Store,f.Store.Scan()))
            {
                ui.ShowInTaskbar=false;
                ui.Opacity=0;
                // Run under the production message loop so BackgroundWorker
                // always posts completion to the same WinForms UI thread.
                Exception failure=null;
                ui.Shown+=delegate {
                    try { Interact(ui,f); }
                    catch (Exception ex) { failure=ex; }
                    finally { Application.ExitThread(); }
                };
                Application.Run(ui);
                if (failure!=null) throw failure;
            }
            string path=Path.Combine(sandbox,"image.png");
            using(var art=Coast.Panorama()) art.Save(path,ImageFormat.Png);
            var gallery=new Lookbook(f.Store.Gallery);
            for(int i=0;i<9;i++)
            {
                Assert(gallery.Read(i)==null,"Gallery starts empty");
                gallery.Set(i,path);
                using(var image=gallery.Read(i)) Assert(image.Width==1600,"Preview resized");
            }
            gallery.Set(6,path);
            Assert(File.Exists(path) && Directory.GetFiles(f.Store.Gallery).Length==9,"Original and nine previews");
            Console.WriteLine("UI passed. Fresh install, switch, shuffle, wardrobe, repair, open game, wrong build, gallery and PayPal.");
        }

        private static void Interact(Manager ui,ModStoreTests.Fixture f)
        {
            Assert(Find(ui,"Buy Joe a coffee").Enabled,"Missing optional PayPal link");
            Render(ui,"install");
            Assert(f.Requests==0,"App opening must not download anything");
            Click(ui,"07");
            Click(ui,"Install Mandy Love");
            Assert(f.Store.Scan().Active && f.Store.Scan().Settings.Look==6 && f.Requests==1,"Fresh install");
            Assert(Find(ui,"Repair").Enabled && !Find(ui,"Update").Enabled,"Installed action availability");
            Render(ui,"installed");
            Click(ui,"Lucia");
            Assert(!Find(ui,"Uninstall").Enabled,"No uninstall on a draft");
            Render(ui,"lucia");
            Click(ui,"Save changes");
            Assert(!f.Store.Scan().Active && f.Store.Scan().Can(Change.Remove),"Disable");
            Click(ui,"Mandy");
            Click(ui,"Shuffle");
            Assert(!Find(ui,"07").Selected,"Shuffle picks a different outfit");
            Click(ui,"Lucia’s clothes");
            Assert(Find(ui,"Lucia’s clothes").Selected,"Story wardrobe");
            Click(ui,"09");
            Click(ui,"Save changes");
            Assert(f.Store.Scan().Active && f.Store.Scan().Settings.Look==8 && !f.Store.Scan().Settings.LuciaClothes,
                "Enable and switch outfit");
            Click(ui,"Repair");
            Assert(f.Requests==2 && f.Store.Scan().Settings.Look==8,"Repair preserved edited outfit");
            f.Playing=true;
            Click(ui,"Refresh");
            Assert(!Find(ui,"Repair").Enabled && !Find(ui,"Uninstall").Enabled,"Busy game");
            Render(ui,"playing");
            f.Playing=false;
            File.WriteAllText(f.Game,"wrong build");
            Click(ui,"Refresh");
            Assert(Find(ui,"Review setup").Enabled && !Find(ui,"Repair").Enabled,"Unsupported build");
            Render(ui,"blocked");
        }

        [STAThread]
        public static void Main()
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Environment.SetEnvironmentVariable("LARP_NO_MODS",null);
            Environment.SetEnvironmentVariable("LARP_MODS_DIR",null);
            ModStoreTests.Run();
            string sandbox=Directory.CreateDirectory(Path.Combine(Path.GetTempPath(),"vv-ui-"+Guid.NewGuid().ToString("N"))).FullName;
            try { Test(sandbox); }
            finally { Directory.Delete(sandbox,true); }
        }
    }
}
