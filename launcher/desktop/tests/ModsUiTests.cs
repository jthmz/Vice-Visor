using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.ExceptionServices;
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
                    try { CheckHome(ui,sandbox); CheckPlayCharacters(ui,sandbox); Interact(ui,f); }
                    catch (Exception ex) { failure=ex; }
                    finally { Application.ExitThread(); }
                };
                Application.Run(ui);
                if (failure!=null) ExceptionDispatchInfo.Capture(failure).Throw();
            }
            string path=Path.Combine(sandbox,"image.png");
            using(var art=Coast.Panorama()) art.Save(path,ImageFormat.Png);
            var gallery=new Lookbook(f.Store.Gallery);
            for(int i=0;i<9;i++)
            {
                Assert(gallery.Read(i)==null,"Local slots start empty");
                bool included;
                using(var image=gallery.Preview(i,240,out included))
                    Assert(included && image!=null && image.Width==240,"Included gameplay shot "+i);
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
            Console.WriteLine("UI passed. Categories, back, Play, fresh install, switch, filtered shuffle, wardrobe, repair, open game, wrong build, beachwear, nine included photos, three albums and PayPal.");
        }

        private static void Visit<T>(ModsHome home,string title,Action<T> inspect) where T : Form
        {
            Exception failure=null;
            bool seen=false;
            home.BeginInvoke(new Action(delegate {
                T page=null;
                foreach (Form current in Application.OpenForms)
                    if (current.Owner==home && current is T) page=(T)current;
                try
                {
                    Assert(page!=null && page.Visible,"Missing page for "+title);
                    seen=true;
                    inspect(page);
                }
                catch(Exception ex) { failure=ex; }
                finally
                {
                    foreach(Form current in Application.OpenForms)
                        if(current.Owner==home && current.Modal && current.DialogResult==DialogResult.None)
                            current.DialogResult=DialogResult.Cancel;
                }
            }));
            Find(home,title).PerformClick();
            if (failure!=null) ExceptionDispatchInfo.Capture(failure).Throw();
            Assert(seen,"No navigation from "+title);
        }

        private static void CheckHome(Form host,string sandbox)
        {
            var f=new ModStoreTests.Fixture(sandbox);
            f.AddSave();
            using(var home=new ModsHome(f.Store,true) { ShowInTaskbar=false, Opacity=0 })
            {
                home.Show(host);
                Assert(Find(home,"Characters").Enabled && Find(home,"Outfit gallery").Enabled,"Category choices");
                Assert(Find(home,"Mods folder").Enabled && !Find(home,"Backups").Enabled,"No backups yet");
                foreach(Tile tile in home.Controls)
                    Assert(!tile.Text.Contains("Mandy") && !tile.Text.Contains("Play"),"Editor actions on landing screen");
                Assert(f.Requests==0 && !Directory.Exists(f.Store.Gallery),"Home did not create photos or download files");
                Render(home,"mods-home");
                Visit<Manager>(home,"Characters",delegate(Manager page) {
                    Assert(Find(page,"Mandy").Visible,"Character editor");
                    Find(page,"Categories").PerformClick();
                });
                Assert(home.Visible && f.Requests==0,"Back to categories");
                Visit<Manager>(home,"Characters",delegate(Manager page) {
                    Click(page,"07");
                    Click(page,"Install Mandy Love");
                    page.Close();
                });
                Assert(home.Visible && Find(home,"Backups").Enabled && f.Requests==1,"Editor close refreshes backups");
                Render(home,"mods-library");
                string settings=File.ReadAllText(f.Ini);
                Visit<Manager>(home,"Uninstall…",delegate(Manager page) {
                    Assert(Find(page,"Uninstall").Enabled,"uninstall entry opens the existing review screen");
                    Find(page,"Categories").PerformClick();
                });
                string other=Path.Combine(f.AddAmericasMod(),"protagonist-swap.ini");
                string otherSettings=File.ReadAllText(other);
                Find(home,"Hide character mod").PerformClick();
                using(var reopened=new ModsHome(f.Store,true) { ShowInTaskbar=false,Opacity=0 }) {
                    reopened.Show(host);
                    foreach(Tile tile in reopened.Controls)
                        Assert(!tile.Visible || (tile.Text!="Characters" && tile.Text!="Uninstall…" &&
                            tile.Text!="Americas Launcher mod…"),
                            "hidden character mod stays hidden after reopening");
                    Assert(Find(reopened,"Backups").Enabled && Find(reopened,"Mods folder").Enabled,
                        "hiding a character keeps other tools");
                    Visit<Gallery>(reopened,"Outfit gallery",delegate(Gallery page) {
                        Assert(Find(page,"Lucia").Selected,"private gallery opens directly to Lucia");
                        Find(page,"Jason").PerformClick();
                        Assert(Find(page,"Jason").Selected,"Jason photos stay available");
                        foreach(Control tile in page.Controls)
                            Assert(!tile.Visible || tile.Text!="Mandy","hidden album cannot reappear when switching");
                        Find(page,"Done").PerformClick();
                    });
                    Find(reopened,"Show character mod").PerformClick();
                    Assert(Find(reopened,"Characters").Enabled && Find(reopened,"Uninstall…").Enabled,
                        "restoring visibility brings back both actions");
                    Visit<Manager>(reopened,"Americas Launcher mod…",delegate(Manager page) {
                        Assert(page.Text.Contains("Americas Launcher") && Find(page,"Uninstall").Enabled,
                            "secondary target is clearly identified");
                        foreach(Control tile in page.Controls)
                            Assert(tile.Text!="Play Vice Visor","secondary editor must not start the wrong runtime");
                        Find(page,"Done").PerformClick();
                    });
                    Assert(reopened.Visible && File.ReadAllText(other)==otherSettings,
                        "leaving the secondary editor does not launch a game or change the swap");
                }
                Assert(f.Requests==1 && File.ReadAllText(f.Ini)==settings && f.Store.Scan().Active,
                    "reviewing or hiding never uninstalls or toggles the mod");
                f.Playing=true;
                Visit<Gallery>(home,"Outfit gallery",delegate(Gallery page) {
                    Assert(Find(page,"Outfit 07").Selected,"Gallery starts at stored outfit");
                    Find(page,"Outfit 05").PerformClick();
                    Find(page,"Done").PerformClick();
                });
                Assert(home.Visible && !Directory.Exists(f.Store.Gallery) && f.Store.Scan().Settings.Look==6,
                    "Opening gallery during play preserves the selected outfit");
                Assert(Find(home,"Characters").Enabled && Find(home,"Hide character mod").Visible,
                    "Closing the gallery picks up restored categories without a focus change");
                f.Playing=false;
                Visit<Manager>(home,"Characters",delegate(Manager page) {
                    Find(page,"Play Vice Visor").PerformClick();
                    Assert(page.DialogResult==DialogResult.OK,"Play exits editor");
                });
                Assert(!home.Visible && f.Requests==1,"Play exits the outer menu without a second action");
            }
        }

        private static void CheckPlayCharacters(Form host,string sandbox)
        {
            var f=new ModStoreTests.Fixture(sandbox);
            f.AddWardrobe();
            string other=Path.Combine(f.AddAmericasMod(),"protagonist-swap.ini");
            string settings=File.ReadAllText(other);
            using(var page=new Manager(f.Store,f.Store.Scan()) { ShowInTaskbar=false,Opacity=0 }) {
                page.Show(host);
                var control=Find(page,"Lucia / Mandy");
                Assert(control.Enabled && !control.Selected && control.TabStop &&
                    control.AccessibleName.Contains("Lucia selected") &&
                    control.AccessibleDescription.Contains("copies your saves") &&
                    control.AccessibleDescription.Contains("Change clothes"),"Accessible character switch and first-use notice");
                foreach(Tile tile in page.Controls)
                    Assert(!tile.Visible || (tile.Text!="Review setup" && tile.Text!="Repair" &&
                        tile.Text!="Mandy" && tile.Text!="Lucia" && tile.Text!="Install Mandy Love"),
                        "Protected Play does not present a broken install or regular mod actions");
                Assert(f.Requests==0 && !f.Store.Scan().MandyInPlay,"Navigation must not prepare or select Mandy");
                Render(page,"play-lucia");
                f.Playing=true;
                Click(page,"Refresh");
                Assert(!control.Enabled && control.AccessibleDescription.Contains("Close the game"),
                    "Running game must explain why switching is unavailable");
                control.PerformClick();
                Assert(!f.Store.Scan().MandyInPlay && f.Requests==0,"Disabled switch cannot prepare or activate Mandy");
                f.Playing=false;
                Click(page,"Refresh");
                Click(page,"Lucia / Mandy");
                Assert(control.Selected && control.AccessibleName.Contains("Mandy selected") &&
                    f.Store.Scan().MandyInPlay,"One switch selects Mandy for Play");
                Render(page,"play-mandy");
                int requests=f.Requests;
                Click(page,"Lucia / Mandy");
                Assert(!control.Selected && !f.Store.Scan().MandyInPlay && f.Store.Scan().MandyPrepared,
                    "Return to the regular wardrobe keeps the separate Mandy installation");
                Click(page,"Lucia / Mandy");
                Assert(control.Selected && f.Requests==requests,"Resume Mandy without downloading again");
                Click(page,"Lucia / Mandy");
                Find(page,"Americas Launcher settings").PerformClick();
                Assert(page.DialogResult==DialogResult.Retry && !f.Store.Scan().MandyInPlay &&
                    File.ReadAllText(other)==settings,"Secondary settings handoff cannot change either selection");
                page.Close();
            }
            using(var home=new ModsHome(f.Store,true) { ShowInTaskbar=false,Opacity=0 }) {
                home.Show(host);
                Assert(Find(home,"Characters").AccessibleDescription.Contains("Lucia"),"Category identifies Play selection");
                Visit<Manager>(home,"Characters",delegate(Manager page) {
                    Find(page,"Close Mods").PerformClick();
                });
                Assert(!home.Visible && !f.Store.Scan().MandyInPlay && File.ReadAllText(other)==settings,
                    "Close Mods leaves the selection and separate installation unchanged");
            }
            var incomplete=new ModStoreTests.Fixture(sandbox);
            incomplete.AddWardrobe();
            File.Delete(Path.Combine(Path.GetDirectoryName(incomplete.Store.Saves),"settings.ini"));
            var locked=incomplete.Store.Scan();
            using(var page=new Manager(incomplete.Store,locked) { ShowInTaskbar=false,Opacity=0 }) {
                page.Show(host);
                var control=Find(page,"Lucia / Mandy");
                Assert(!control.Enabled && !String.IsNullOrEmpty(locked.SwitchReason) &&
                    control.AccessibleDescription.Contains(locked.SwitchReason) &&
                    Find(page,"Close Mods").AccessibleDescription.Contains(locked.SwitchReason),
                    "Unsupported profile explains the lock on both the switch and a focusable control");
                Assert(incomplete.Requests==0,"An incomplete profile must not start a transfer");
            }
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
                Assert(Find(grid,"Mandy").Selected && Find(grid,"View full size").Enabled,"Mandy album has previews");
                for(int i=1;i<=9;i++)
                    Assert(Find(grid,"Outfit 0"+i).AccessibleName.Contains("included"),"Missing included slot "+i);
                Find(grid,"Outfit 05").PerformClick();
                Assert(reads==0 && !Find(grid,"Remove copy").Enabled,"No automatic clipboard or remove");
                Render(grid,"gallery");
                Find(grid,"Paste").PerformClick();
                Assert(reads==1 && !Directory.Exists(folder),"Paste only previews");
                Assert(!Find(grid,"Lucia").Enabled && !Find(grid,"Jason").Enabled,"Pending photo locks album selection");
                Assert(!Find(grid,"Outfit 06").Enabled && Find(grid,"Save photo").AccessibleName.Contains("Outfit 05"),
                    "Confirm the selected slot before saving");
                Render(grid,"gallery-preview");
                Find(grid,"Save photo").PerformClick();
                Assert(Directory.GetFiles(folder).Length==1 && book.Read(5)==null,"Only the selected slot changed");
                Assert(Find(grid,"Outfit 05").AccessibleName.Contains("saved") && Find(grid,"Remove copy").Enabled,
                    "A personal photo overrides the included example");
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
                Assert(Find(grid,"Outfit 05").AccessibleName.Contains("included") && Find(grid,"View full size").Enabled &&
                    !Find(grid,"Remove copy").Enabled,"Removing a copy restores the included photo");
                Find(grid,"Lucia").PerformClick();
                Assert(!Find(grid,"View full size").Enabled && Find(grid,"Outfit 01").Selected,"Empty Lucia album");
                Render(grid,"gallery-lucia");
                Find(grid,"Outfit 05").PerformClick();
                grid.PreviewFile(source);
                Find(grid,"Save photo").PerformClick();
                Find(grid,"Jason").PerformClick();
                Find(grid,"Outfit 05").PerformClick();
                Assert(!Find(grid,"View full size").Enabled,"Jason starts without Mandy or Lucia photos");
                using(var file=new Bitmap(130,80)) file.Save(source,ImageFormat.Jpeg);
                grid.PreviewFile(source);
                Find(grid,"Save photo").PerformClick();
                using(var lucia=book.For(Album.Lucia).Read(4))
                using(var jason=book.For(Album.Jason).Read(4))
                    Assert(lucia.Width==70 && jason.Width==130 && book.Read(4)==null,"Independent albums");
                Find(grid,"Lucia").PerformClick();
                Assert(Find(grid,"Outfit 05").Selected && Find(grid,"Remove copy").Enabled,"Restored Lucia selection");
                Find(grid,"Remove copy").PerformClick();
                Find(grid,"Remove copy").PerformClick();
                Assert(!Find(grid,"View full size").Enabled,"Removing Lucia photo reveals an empty slot");
                Find(grid,"Mandy").PerformClick();
                Assert(Find(grid,"Outfit 05").Selected && !Find(grid,"Remove copy").Enabled,"Mandy selection preserved");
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

        private static void CheckBeachwear(Manager ui,ModStoreTests.Fixture f)
        {
            var rng=new Random(735);
            for(int current=0;current<9;current++)
            {
                int seen=0;
                for(int i=0;i<64;i++)
                {
                    int slot=Outfits.Shuffle(current,true,rng);
                    Assert(slot!=current && (slot==1 || slot==4 || slot==7),"Filtered shuffle");
                    seen|=1<<slot;
                }
                Assert(seen==(((1<<1)|(1<<4)|(1<<7)) & ~(1<<current)),"All alternative beach looks are reachable");
            }
            Assert(Find(ui,"All 9").Selected && Find(ui,"07").Selected,"Default view");
            Click(ui,"Beachwear");
            Assert(Find(ui,"Beachwear").Selected && Find(ui,"Play Vice Visor").Enabled,"Filter alone preserves setup");
            Assert(Find(ui,"Leopard bikini").AccessibleName.Contains("Outfit 02") &&
                Find(ui,"Red wrap + shorts").AccessibleName.Contains("Outfit 05") &&
                Find(ui,"Pink bikini top + shorts").AccessibleName.Contains("Outfit 08"),"Beachwear slot mapping");
            Assert(!Directory.Exists(f.Store.Gallery),"Browsing does not create local photos");
            Click(ui,"Leopard bikini");
            Assert(Find(ui,"Save changes").Enabled && Find(ui,"View photo").AccessibleName.EndsWith("Outfit 2"),"Outfit 02 draft");
            Render(ui,"beachwear");
            Click(ui,"Red wrap + shorts");
            Assert(Find(ui,"View photo").AccessibleName.EndsWith("Outfit 5"),"Outfit 05 draft");
            Click(ui,"Shuffle");
            Assert(Find(ui,"Leopard bikini").Selected || Find(ui,"Pink bikini top + shorts").Selected,"Beachwear shuffle");
            Click(ui,"Pink bikini top + shorts");
            Click(ui,"All 9");
            Assert(Find(ui,"08").Selected && f.Store.Scan().Settings.Look==6 && f.Requests==1,"No writes, downloads or draft loss");
            for(int i=1;i<=9;i++) Assert(Find(ui,i.ToString("00")).Enabled,"All outfits restored");
            Click(ui,"07");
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
            CheckBeachwear(ui,f);
            Click(ui,"Lucia");
            Click(ui,"Beachwear");
            Assert(!Find(ui,"Shuffle").Enabled && !Find(ui,"Red wrap + shorts").Enabled,"Lucia cannot select Mandy looks");
            Click(ui,"All 9");
            Assert(!Find(ui,"Uninstall").Enabled,"No uninstall on a draft");
            Render(ui,"lucia");
            Click(ui,"Save changes");
            Assert(!f.Store.Scan().Active && f.Store.Scan().Can(Change.Remove),"Disable");
            Click(ui,"Mandy");
            Click(ui,"Shuffle");
            Assert(!Find(ui,"07").Selected,"Shuffle picks a different outfit");
            Click(ui,"Lucia’s clothes");
            Assert(Find(ui,"Lucia’s clothes").Selected,"Story wardrobe");
            Click(ui,"Beachwear");
            Assert(Find(ui,"Lucia’s clothes").Selected,"Browsing keeps story clothing");
            Click(ui,"Pink bikini top + shorts");
            Assert(!Find(ui,"Lucia’s clothes").Selected,"Picking Mandy's own outfit clears story clothing");
            Click(ui,"All 9");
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
            var book=new Lookbook(f.Store.Gallery);
            using(var art=Coast.Panorama()) book.Save(4,art,false);
            Click(ui,"Beachwear");
            var red=Find(ui,"Red wrap + shorts");
            Assert(!red.Enabled && !Find(ui,"Shuffle").Enabled,"No wardrobe edits during play");
            Assert(red.Photo!=null && red.Photo.Width==160 && Find(ui,"Leopard bikini").Photo==null,"Existing local thumbnail, correct slot");
            Click(ui,"All 9");
            Assert(red.Photo==null,"Free the thumbnail when leaving the filter");
            book.Remove(4);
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
