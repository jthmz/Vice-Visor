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
        private static Tile Find(Form app, string title)
        {
            foreach (Tile t in app.Controls) if (t.Text==title && t.Visible) return t;
            throw new Exception("Missing "+title);
        }

        private static void Assert(bool condition,string reason)
        {
            if (!condition) throw new Exception(reason);
        }

        private static void Render(Form app,string name)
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

        private static void CheckOpening()
        {
            const int w=420, h=Coast.Height;
            var area=new Rectangle(8,8,w,h);
            using (var image=new Bitmap(w+16,h+16))
            using (var g=Graphics.FromImage(image))
            {
                Opening.DrawFrame(g,area,1150);
                Assert(image.GetPixel(8+w/2,h-72).A!=0,"Missing mascot");
                g.Clear(Color.Transparent);
                Opening.DrawFrame(g,area,200);
                Assert(image.GetPixel(5,h-72).A==0,"Animation leaked outside hero");
                g.Clear(Color.Transparent);
                Opening.DrawFrame(g,area,Opening.Duration);
                Assert(image.GetPixel(8+w/2,h-72).A==0,"Animation did not finish");
                using (var owner=new Form())
                using (var opening=new Opening(owner,area))
                {
                    var click=Message.Create(IntPtr.Zero,0x201,IntPtr.Zero,IntPtr.Zero);
                    Assert(!opening.PreFilterMessage(ref click),"Opening swallowed the click");
                    opening.Draw(g);
                }
            }
            string folder=Environment.GetEnvironmentVariable("VV_MODS_PREVIEWS");
            if (String.IsNullOrWhiteSpace(folder)) return;
            Directory.CreateDirectory(folder);
            int[] frames={490,620,810,1070,1240,1320,1900,2210,2460};
            using (var sky=Coast.Panorama(false))
            using (var sheet=new Bitmap(3*w+8,3*h+8))
            using (var g=Graphics.FromImage(sheet))
            {
                g.Clear(Coast.Ink);
                Coast.Prep(g);
                for (int i=0;i<frames.Length;i++)
                {
                    var cell=new Rectangle((i%3)*(w+4),(i/3)*(h+4),w,h);
                    g.DrawImage(sky,cell,sky.Width-w*2,0,w*2,h*2,GraphicsUnit.Pixel);
                    Opening.DrawFrame(g,cell,frames[i]);
                }
                sheet.Save(Path.Combine(folder,"walk.png"),ImageFormat.Png);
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
            CheckOpening();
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
                using(var image=Artwork.Decode(path)) gallery.Save(i,image,false);
                using(var image=gallery.Read(i)) Assert(image.Width==1600,"Preview resized");
            }
            using(var image=Artwork.Decode(path))
            {
                bool blocked=false;
                try { gallery.Save(6,image,false); }
                catch (IOException) { blocked=true; }
                Assert(blocked,"A new add must not overwrite an occupied slot");
                gallery.Save(6,image,true);
            }
            Assert(File.Exists(path) && Directory.GetFiles(f.Store.Gallery).Length==9,"Original and nine previews");
            Console.WriteLine("UI passed. Fresh install, switch, shuffle, wardrobe, repair, open game, wrong build, gallery and PayPal.");
        }

        private static void CheckGallery(Manager ui,string folder)
        {
            var book=new Lookbook(folder);
            Assert(!Directory.Exists(folder),"Browsing should not create a gallery");
            int reads=0;
            using(var grid=new Gallery(book,8,delegate {
                reads++;
                return reads==1 ? Coast.Panorama() : new Bitmap(300,600);
            }) { ShowInTaskbar=false,Opacity=0 })
            {
                grid.Show(ui);
                Assert(Find(grid,"Outfit 09").Selected,"Opens at the current outfit");
                Find(grid,"Outfit 05").PerformClick();
                Assert(reads==0 && !Find(grid,"Remove copy").Enabled,"No automatic clipboard or remove");
                Render(grid,"gallery");
                Find(grid,"Paste").PerformClick();
                Assert(reads==1 && !Directory.Exists(folder),"Paste only previews");
                Assert(!Find(grid,"Outfit 06").Enabled && Find(grid,"Save photo").AccessibleName.Contains("Outfit 05"),
                    "Confirm the selected slot before saving");
                Render(grid,"gallery-preview");
                Find(grid,"Save photo").PerformClick();
                Assert(Directory.GetFiles(folder).Length==1 && book.Read(5)==null,"Only the selected slot changed");
                string source=Path.Combine(Path.GetDirectoryName(folder),"test-shot.jpg");
                using(var file=new Bitmap(140,80)) file.Save(source,ImageFormat.Jpeg);
                grid.PreviewFile(source);
                using(var file=new Bitmap(70,40)) file.Save(source,ImageFormat.Jpeg);
                using(var image=book.Read(4)) Assert(image.Width==1600,"Opening a file cannot overwrite a copy");
                Find(grid,"Replace photo").PerformClick();
                using(var image=book.Read(4)) Assert(image.Width==140,"Save the file preview, never reopen the source");
                using(var image=Artwork.Decode(source)) Assert(image.Width==70,"The original file is untouched");
                Find(grid,"Paste").PerformClick();
                Find(grid,"Cancel").PerformClick();
                using(var image=book.Read(4)) Assert(image.Width==140,"Cancelled replacement preserves the previous copy");
                Find(grid,"Paste").PerformClick();
                Find(grid,"Replace photo").PerformClick();
                using(var image=book.Read(4)) Assert(image.Height==600 && image.Width==300,"Confirmed replacement");
                Find(grid,"Remove copy").PerformClick();
                Find(grid,"Cancel").PerformClick();
                Assert(Find(grid,"View full size").Enabled,"Cancelled removal leaves the copy");
                Find(grid,"Remove copy").PerformClick();
                Find(grid,"Remove copy").PerformClick();
                Assert(book.Read(4)==null && reads==3,"Remove touches only a gallery copy");
                File.WriteAllText(Path.Combine(folder,"outfit-09.png"),"unreadable");
                Find(grid,"Outfit 09").PerformClick();
                Assert(!Find(grid,"View full size").Enabled && Find(grid,"Remove copy").Enabled,"Corrupt photo recovery");
                Find(grid,"Paste").PerformClick();
                Assert(Find(grid,"Replace photo").AccessibleName.Contains("Outfit 09"),"Corrupt files require confirmation too");
                Find(grid,"Cancel").PerformClick();
                Find(grid,"Remove copy").PerformClick();
                Find(grid,"Remove copy").PerformClick();
                Find(grid,"Paste").PerformClick();
            }
            Assert(Directory.GetFiles(folder).Length==0 && reads==5,"Closing discards a pending paste");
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
            Assert(Find(ui,"Gallery").Enabled,"Gallery available during play");
            CheckGallery(ui,f.Store.Gallery);
            Assert(Find(ui,"09").Selected && f.Requests==2,"Gallery cannot edit settings or download files");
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
