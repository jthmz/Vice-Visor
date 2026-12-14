using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Reflection;
using System.Windows.Forms;

[assembly: AssemblyTitle("Vice Visor Mods")]
[assembly: AssemblyDescription("Offline story Mods Manager")]
[assembly: AssemblyProduct("Vice Visor")]
[assembly: AssemblyCompany("Joe Martin")]
[assembly: AssemblyVersion("1.0.0.0")]

namespace ViceVisorMods
{
    internal sealed class Manager : Form
    {
        // The hosted page handles amounts, identity and checkout in the browser.
        internal const string CoffeeLink="https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6";
        private const int W=1040, H=690;
        private readonly ModStore store;
        private readonly Lookbook gallery;
        private readonly Bitmap panorama=Coast.Panorama();
        private readonly ToolTip tips=new ToolTip { InitialDelay=350, AutoPopDelay=12000 };
        private readonly Random random=new Random();
        private readonly Tile[] slots=new Tile[9];
        private readonly Tile mandy, lucia, wardrobe, clothes, story, shuffle, photos, photo, main, refresh,
            repair, update, uninstall, source;
        private readonly string launcher;
        private Snapshot state;
        private SwapSettings draft;
        private string note;
        private bool busy, error;
        private readonly bool preview;
        private readonly Opening opening;

        internal Manager(ModStore storage, Snapshot fixture=null)
        {
            store=storage;
            gallery=new Lookbook(store.Gallery);
            launcher=Path.Combine(store.Home,"ViceVisor-Launch.exe");
            preview=fixture!=null;
            Text="Vice Visor Mods";
            BackColor=Coast.Ink;
            Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            StartPosition=FormStartPosition.CenterScreen;
            AutoScaleMode=AutoScaleMode.None;
            FormBorderStyle=FormBorderStyle.FixedSingle;
            MaximizeBox=false;
            DoubleBuffered=true;
            ClientSize=new Size(W,H);
            // On compact desktops the controls can still be reached by scrolling.
            var available=Screen.PrimaryScreen.WorkingArea;
            if (!preview && (Width>available.Width || Height>available.Height))
            {
                AutoScroll=true;
                AutoScrollMinSize=new Size(W,H);
                Size=new Size(Math.Min(Width+20,available.Width),Math.Min(Height+20,available.Height));
            }
            Add("Mods folder",574,13,130,36,Style.Quiet,delegate { OpenFolder(store.Mods); },
                "Open the active mods folder", "\uED25");
            Add("Backups",708,13,110,36,Style.Quiet,delegate {
                string backup=Directory.Exists(store.Backups) ? store.Backups : Path.Combine(store.Home,"backups");
                OpenFolder(backup);
            },"Open local backups", "\uE81C");
            Add("Buy Joe a coffee",840,12,173,38,Style.Coffee,delegate { Browse(CoffeeLink); },
                "Optional support for Joe Martin. Opens PayPal in your browser.");
            mandy=Add("Mandy",310,289,148,38,Style.Option,delegate { draft.Enabled=true; Edited(); },
                "Play as Mandy in Lucia's place. Jason stays himself.");
            lucia=Add("Lucia",464,289,147,38,Style.Option,delegate { draft.Enabled=false; Edited(); },
                "Switch off the mod and restore Lucia.");
            photos=Add("Gallery",204,347,96,33,Style.Quiet,ShowGallery,
                "Browse all nine outfits and add your screenshots.", "\uE722");
            shuffle=Add("Shuffle",305,347,99,33,Style.Quiet,delegate {
                Pick((draft.Look+1+random.Next(8))%9);
            },"Pick a different outfit. Save changes when you're ready.", "\uE8B1");
            for (int i=0;i<slots.Length;i++)
            {
                int slot=i;
                slots[i]=Add((i+1).ToString("00"),48+((i%3)*119),389+(i/3)*52,111,44,
                    Style.Slot,delegate { Pick(slot); },"Use Mandy's outfit "+(i+1));
            }
            photo=Add("Add photo",418,353,193,184,Style.Photo,ShowGallery,
                "Choose a JPG or PNG, or paste a screenshot. Photos stay on this PC.");
            wardrobe=Add("Shops & barber",45,555,184,36,Style.Toggle,delegate {
                draft.Wardrobe=!draft.Wardrobe; Edited();
            },"Allow the game's clothing shops, wardrobe and barber. Off keeps the selected outfit.");
            clothes=Add("Lucia’s clothes",237,555,175,36,Style.Toggle,delegate {
                draft.LuciaClothes=!draft.LuciaClothes; Edited();
            },"Allow story outfits on Mandy. Turn off for Mandy's own styles.");
            story=Add("Swap story roles",428,555,189,36,Style.Toggle,delegate {
                draft.SwapPlaces=!draft.SwapPlaces; Edited();
            },"Show Lucia in Mandy's usual scenes to avoid two Mandys.");
            refresh=Add("Refresh",886,289,105,36,Style.Quiet,delegate { if (Discard()) Reload(null); },
                "Recheck the selected game, mod and settings", "\uE72C");
            source=Add("Source",908,456,81,30,Style.Link,delegate { Browse(ModStore.Source); },
                "Open the pinned author's source on GitHub", "\uE8A7");
            main=Add("",677,498,314,49,Style.Accent,Primary,"");
            update=Add("Update",677,559,95,36,Style.Normal,delegate { Apply(Change.Update); },
                "Available for the recognized earlier build.");
            repair=Add("Repair",780,559,95,36,Style.Normal,delegate { Apply(Change.Repair); },
                "Download and verify the pinned plugin again. Keep your settings.");
            uninstall=Add("Uninstall",883,559,108,36,Style.Danger,Uninstall,
                "Restore Lucia before removing Mandy Love.");
            if (preview) Populate(fixture);
            else
            {
                opening=new Opening(this,new Rectangle(580,62,W-580,Coast.Height));
                Reload(null);
            }
        }

        private Tile Add(string title,int x,int y,int w,int h,Style kind,Action action,string hint,string icon=null)
        {
            var tile=new Tile(title,x,y,w,h,kind,delegate {
                try { action(); }
                catch (Exception ex) { Warn(ex.Message); }
            });
            tile.BackColor=y<62 ? Coast.Ink : Coast.Card;
            tile.Glyph=icon;
            tips.SetToolTip(tile,hint);
            Controls.Add(tile);
            return tile;
        }

        private static void Browse(string url)
        {
            using (Process.Start(new ProcessStartInfo(url) { UseShellExecute=true })) { }
        }

        private static void OpenFolder(string path)
        {
            ModStore.CheckPath(path);
            if (!Directory.Exists(path)) throw new IOException("This folder hasn't been created yet.\n\n"+path);
            Browse(path);
        }

        private void Warn(string reason)
        {
            MessageBox.Show(this,reason,"Vice Visor Mods",MessageBoxButtons.OK,MessageBoxIcon.Warning);
        }

        private bool Ask(string question)
        {
            return MessageBox.Show(this,question,"Vice Visor Mods",MessageBoxButtons.YesNo,
                MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)==DialogResult.Yes;
        }

        private bool Dirty
        {
            get
            {
                var a=state.Settings;
                return a.Enabled!=draft.Enabled || a.Look!=draft.Look || a.SwapPlaces!=draft.SwapPlaces ||
                    a.LuciaClothes!=draft.LuciaClothes || a.Wardrobe!=draft.Wardrobe;
            }
        }

        private bool Discard() { return !Dirty || Ask("Discard your unsaved changes?"); }

        private void Reload(string message)
        {
            Populate(store.Scan());
            if (message!=null && state.Problem==null) Note(message,false);
        }

        private void Populate(Snapshot fresh)
        {
            state=fresh;
            var s=state.Settings;
            draft=new SwapSettings { Enabled=s.Enabled, Look=s.Look, Wardrobe=s.Wardrobe,
                LuciaClothes=s.LuciaClothes, SwapPlaces=s.SwapPlaces };
            ReadPhoto();
            Edited();
        }

        private void Note(string text, bool alert)
        {
            note=text;
            error=alert;
            Invalidate();
        }

        private void Edited()
        {
            Sync();
            if (state.Problem!=null) Note(state.Problem,true);
            else if (state.Playing) Note("VODKA is open. Try outfits in F10 → Player. Close the game and refresh to edit here.",false);
            else if (Dirty && state.Can(Change.Install))
                Note("Install Mandy Love to use these choices. The manager will back up your saves first.",false);
            else if (Dirty) Note("Your selection is ready. Save it before launching the game.",false);
            else if (state.Active) Note("To try a look in-game, open F10 → Player → Mandy outfit. Use a new save slot and reload once.",false);
            else if (state.Current && state.Ini!=null) Note("Lucia is selected. Before removing Mandy, save, reload and play as both leads once.",false);
            else Note("Use a new save slot after a character change. Reload that save once for wardrobe support.",false);
        }

        private void Pick(int index)
        {
            draft.Look=index;
            draft.LuciaClothes=false;
            ReadPhoto();
            Edited();
        }

        private void ShowGallery()
        {
            using(var view=new Gallery(gallery,draft.Look) { Icon=Icon }) view.ShowDialog(this);
            ReadPhoto();
        }

        private void ReadPhoto()
        {
            if (photo.Photo!=null) { photo.Photo.Dispose(); photo.Photo=null; }
            try { photo.Photo=gallery.Read(draft.Look); }
            catch (Exception) { /* An unreadable thumbnail can be replaced without losing the mod. */ }
            photo.AccessibleName=(photo.Photo==null ? "Add" : "View")+" photo for Outfit "+(draft.Look+1);
            photo.Invalidate();
        }

        private static void Mark(Tile tile, bool on, bool allowed)
        {
            tile.Enabled=allowed;
            tile.Selected=on;
            tile.AccessibleName=tile.Text+(tile.Kind==Style.Toggle ? (on ? ", on" : ", off") : (on ? ", selected" : ""));
            tile.Invalidate();
        }

        private void Sync()
        {
            bool first=state.Can(Change.Install);
            bool canEdit=!busy && (first || state.Can(Change.Save));
            bool outfit=canEdit && draft.Enabled;
            Mark(mandy,draft.Enabled,canEdit);
            Mark(lucia,!draft.Enabled,canEdit);
            for (int i=0;i<9;i++) Mark(slots[i],draft.Look==i,outfit);
            Mark(wardrobe,draft.Wardrobe,outfit);
            Mark(clothes,draft.Wardrobe && draft.LuciaClothes,outfit && draft.Wardrobe);
            Mark(story,draft.SwapPlaces,outfit);
            shuffle.Enabled=outfit;
            refresh.Enabled=photos.Enabled=photo.Enabled=source.Enabled=!busy;
            bool quiet=!busy && !Dirty;
            update.Enabled=quiet && state.Can(Change.Update);
            repair.Enabled=quiet && state.Can(Change.Repair);
            uninstall.Enabled=quiet && state.Can(Change.Save);
            main.Glyph=null;
            main.Enabled=!busy;
            if (busy) main.Text="Working…";
            else if (state.Problem!=null) main.Text="Review setup";
            else if (state.Playing) main.Text="Check again";
            else if (first) { main.Text="Install Mandy Love"; main.Glyph="\uE896"; }
            else if (state.Older) main.Text="Update Mandy Love";
            else if (!state.Current || state.Ini==null) main.Text="Repair Mandy Love";
            else if (Dirty) { main.Text="Save changes"; main.Glyph="\uE74E"; }
            else { main.Text="Play Vice Visor"; main.Glyph="\uE768"; main.Enabled=preview || File.Exists(launcher); }
            tips.SetToolTip(main,main.Enabled || busy ? main.Text : "Install the Vice Visor play shortcut first.");
            main.Invalidate();
            Invalidate();
        }

        private void Primary()
        {
            if (state.Problem!=null) { Warn(state.Problem); return; }
            if (state.Playing) { Reload(null); return; }
            if (state.Can(Change.Install)) Apply(Change.Install);
            else if (state.Older) Apply(Change.Update);
            else if (!state.Current || state.Ini==null) Apply(Change.Repair);
            else if (Dirty) Apply(Change.Save);
            else
            {
                var current=store.Scan();
                if (!current.Ready || current.Binary!=state.Binary || current.Ini!=state.Ini)
                {
                    Populate(current);
                    if (state.Ready) Note("The mod changed. Review your settings before playing.",true);
                    return;
                }
                ModStore.CheckPath(launcher);
                using (Process.Start(new ProcessStartInfo(launcher) {
                    WorkingDirectory=store.Runner,UseShellExecute=false,CreateNoWindow=true })) { }
                Close();
            }
        }

        private const string Restore =
            "With the mod switched off, start VODKA. Save in a new slot, reload that save, play as Lucia and Jason once each, save again and quit.";

        private void Uninstall()
        {
            if (state.Settings.ModOn)
            {
                if (Ask("First restore Lucia to protect her saved outfit.\n\n"+Restore+
                    "\n\nSwitch the mod off now and keep the plugin installed for this step?"))
                {
                    draft.Enabled=false;
                    Apply(Change.Save,true);
                }
                return;
            }
            if (Ask(Restore+"\n\nHave you completed these steps and want to remove the plugin and its settings now? "+
                "Vice Visor will back them up first. Your saves and photos stay in place."))
                Apply(Change.Remove);
        }

        private void Apply(Change action, bool restoring=false)
        {
            if (busy) return;
            busy=true;
            Sync();
            Note("Checking your setup…",false);
            var worker=new BackgroundWorker { WorkerReportsProgress=true };
            worker.DoWork+=delegate(object sender,DoWorkEventArgs args) {
                args.Result=store.Apply(state,action,draft,delegate(string msg) { worker.ReportProgress(0,msg); });
            };
            worker.ProgressChanged+=delegate(object sender,ProgressChangedEventArgs args) {
                Note((string)args.UserState,false);
            };
            worker.RunWorkerCompleted+=delegate(object sender,RunWorkerCompletedEventArgs args) {
                busy=false;
                worker.Dispose();
                if (args.Error!=null)
                {
                    string reason=args.Error.GetBaseException().Message;
                    Sync();
                    Note("Action stopped. Refresh to check your setup.",true);
                    Warn(reason);
                    return;
                }
                string message=action==Change.Remove ? "Mandy Love removed. Your backup is available under Backups." :
                    "Backup verified. "+(action==Change.Save ? "Changes saved." : "Mandy Love is ready.")+
                    " Save in a new slot, then reload once.";
                Reload(message);
                if (restoring) MessageBox.Show(this,Restore+"\n\nThen return here and select Uninstall.",
                    "Lucia restored in settings",MessageBoxButtons.OK,MessageBoxIcon.Information);
            };
            worker.RunWorkerAsync();
        }

        protected override void OnFormClosing(FormClosingEventArgs e)
        {
            if (e.CloseReason==CloseReason.UserClosing)
            {
                if (busy) { System.Media.SystemSounds.Beep.Play(); e.Cancel=true; }
                else if (!Discard()) e.Cancel=true;
            }
            base.OnFormClosing(e);
        }

        private static void Status(Graphics g,int x,int width,string name,Color color)
        {
            Coast.Panel(g,x,213,width,27,13,Coast.C(0x1B1930),Color.FromArgb(101,color));
            using (var brush=new SolidBrush(color)) g.FillEllipse(brush,x+11,223,7,7);
            Coast.Label(g,name,x+25,217,13,color);
        }

        private static void Info(Graphics g,int y,string label,string value,Color color)
        {
            Coast.Label(g,label,679,y,14,Coast.Soft,"Segoe UI");
            using(var font=new Font("Segoe UI Semibold",14,GraphicsUnit.Pixel))
            {
                float w=g.MeasureString(value,font,330,StringFormat.GenericTypographic).Width;
                Coast.Label(g,value,989-w,y,14,color);
            }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            if (state==null) return;
            var g=e.Graphics;
            g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
            Coast.Prep(g);
            int face=error || state.Problem!=null ? 3 : busy ? 2 : state.Active ? 1 : 0;
            Mascot.Draw(g,20,3,56,face);
            Coast.Label(g,"VICE VISOR",79,17,22,Coast.C(0xC9357A),"Segoe UI Black",false,FontStyle.Italic);
            Coast.Label(g,"VICE VISOR",79,15,22,Coast.Light,"Segoe UI Black",false,FontStyle.Italic);
            Coast.Label(g,"Mods Manager",244,18,18,Coast.Soft);
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(panorama,0,62,W,Coast.Height);
            if (opening!=null) opening.Draw(g);
            Coast.Label(g,"C H A R A C T E R   S W A P     /     D E A T H W E A V E R",32,83,12.5f,Coast.Mint);
            bool issue=state.Problem!=null;
            Status(g,31,119,issue ? "Check files" : state.Installed ? "Installed" : "Not installed",
                issue ? Coast.Peach : state.Installed ? Coast.Mint : Coast.Soft);
            if (!issue && state.Installed)
                Status(g,161,116,state.Older ? "Older build" : state.Ini==null ? "Needs INI" : state.Active ? "Enabled" : "Disabled",
                    state.Active ? Coast.Mint : Coast.Peach);
            if (!issue && Dirty) Status(g,state.Installed ? 288 : 161,101,"Unsaved",Coast.Peach);
            Coast.Panel(g,24,270,610,361,16,Coast.Card,Coast.Line);
            Coast.Panel(g,653,270,362,361,16,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Shades,49,302,2);
            Coast.Label(g,"Play as",92,291,21,Coast.Light);
            Coast.Label(g,"Outfit "+(draft.Look+1).ToString("00"),49,349,19,Coast.Light);
            Coast.Label(g,"/ 09",143,353,15,Coast.Soft,"Consolas");
            Arcade.Stamp(g,Arcade.Cartridge,677,296,2);
            Coast.Label(g,"Installation",713,291,21,Coast.Light);
            using(var p=new Pen(Coast.Line))
            {
                g.DrawLine(p,224,18,224,44);
                g.DrawLine(p,48,339,610,339);
                g.DrawLine(p,48,547,610,547);
                g.DrawLine(p,677,339,990,339);
                g.DrawLine(p,677,447,990,447);
            }
            string clothesHint=issue ? "Review your setup to check the selected character and outfit." :
                !draft.Enabled ? "Lucia will use her regular appearance." :
                draft.Wardrobe && draft.LuciaClothes ? "Story clothing is on. Pick an outfit to use Mandy’s own clothes." :
                draft.Wardrobe ? "Mandy wears her own outfit. Shops and wardrobe stay available." :
                "Mandy keeps the selected outfit, including during story scenes.";
            Coast.Label(g,clothesHint,49,595,13,Coast.Soft,"Segoe UI");
            Info(g,351,"Xbox build",state.Compatible ? "1.0.2.1  ✓" : "Check build",state.Compatible ? Coast.Mint : Coast.Peach);
            Info(g,381,"Mandy Love",issue ? "Needs review" : state.Current ? "Verified  ·  α 2.0" :
                state.Older ? "Update available" : "Available  ·  7.1 MB", issue || state.Older ? Coast.Peach : state.Current ? Coast.Mint : Coast.Light);
            Info(g,411,"Save backups","Automatic",Coast.Light);
            Coast.Label(g,"Third-party native code runs",678,455,13,Coast.Soft,"Segoe UI");
            Coast.Label(g,"on your PC at game launch.",678,472,13,Coast.Soft,"Segoe UI");
            Coast.Label(g,"Offline story mode only",775,602,12.5f,Coast.Soft,"Segoe UI");
            Coast.Label(g,error ? "\uE7BA" : "\uE946",28,653,17,error ? Coast.Peach : Coast.Mint,"Segoe MDL2 Assets");
            using (var font=new Font("Segoe UI",14,GraphicsUnit.Pixel))
            using (var brush=new SolidBrush(error ? Coast.Peach : Coast.Soft))
            using (var fmt=new StringFormat { Trimming=StringTrimming.EllipsisCharacter,FormatFlags=StringFormatFlags.NoWrap })
                g.DrawString(note??"",font,brush,new RectangleF(54,650,950,27),fmt);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                tips.Dispose();
                panorama.Dispose();
                if (photo!=null && photo.Photo!=null) photo.Photo.Dispose();
            }
            base.Dispose(disposing);
        }
    }

    internal static class App
    {
        [STAThread]
        internal static int Main(string[] args)
        {
            try
            {
                var store=new ModStore(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData));
                if (args.Length==1 && args[0]=="--check")
                {
                    Snapshot s=store.Scan();
                    Console.WriteLine(store.Runner);
                    if (s.Problem!=null) { Console.Error.WriteLine(s.Problem); return 1; }
                    Console.WriteLine("Xbox 1.0.2.1 | Mandy Love {0} | {1} | Outfit {2} | VODKA {3}",
                        s.Current ? "verified" : s.Older ? "update available" : "missing",
                        s.Active ? "enabled" : "inactive",s.Settings.Look+1,s.Playing ? "running" : "closed");
                    return 0;
                }
                if (args.Length!=0) return 2;
                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                Application.Run(new Manager(store));
                return 0;
            }
            catch (Exception ex)
            {
                if (args.Length==0) MessageBox.Show(ex.Message,"Vice Visor Mods",MessageBoxButtons.OK,MessageBoxIcon.Error);
                else Console.Error.WriteLine(ex.Message);
                return 1;
            }
        }
    }
}
