using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Reflection;
using System.Windows.Forms;

#if !VICE_DASHBOARD
[assembly: AssemblyTitle("Vice Visor Mods")]
[assembly: AssemblyDescription("Offline story Mods Manager")]
[assembly: AssemblyProduct("Vice Visor")]
[assembly: AssemblyCompany("Joe Martin")]
[assembly: AssemblyVersion("1.0.0.0")]
#endif

namespace ViceVisorMods
{
    internal sealed class Manager : Form
    {
        // The hosted page handles amounts, identity and checkout in the browser.
        internal const string CoffeeLink="https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6";
        private const int W=1040, H=690;
        private readonly ModStore store;
        private readonly Lookbook gallery;
        private Bitmap panorama;
        private readonly ToolTip tips=new ToolTip { InitialDelay=350, AutoPopDelay=12000 };
        private readonly Random random=new Random();
        private readonly Tile[] slots=new Tile[9];
        private readonly Tile[] beachSlots=new Tile[Outfits.Beach.Length];
        private readonly Tile all, beach;
        private bool beachOnly;
        private readonly Tile mandy, lucia, wardrobe, clothes, story, shuffle, photos, photo, main, refresh,
            repair, update, uninstall, source;
        private readonly string launcher;
        private Snapshot state;
        private SwapSettings draft;
        private string note;
        private bool busy, error;
        private readonly bool preview;
        private readonly Tile categories;
        private readonly Tile playChoice,otherInstall;
        private Snapshot other;
        private bool? pointerChoice;
        private const string SaveRule="Lucia keeps your regular saves. The first switch to Mandy copies your saves and settings once. After that, each character resumes her own progress.";
        private const string ClothesRoute="F10 → Life → Change clothes";
        private const string SwitchKeys="Left selects Lucia. Right selects Mandy. Space or Enter switches characters.";

        internal Manager(ModStore storage, Snapshot fixture=null)
        {
            store=storage;
            gallery=new Lookbook(store.Gallery);
            launcher=Path.Combine(store.Home,"ViceVisor-Launch.exe");
            preview=fixture!=null;
            Text=store.SeparateAmericas ? "Vice Visor Mods   /   Americas Launcher" : "Vice Visor Mods   /   Characters";
            BackColor=Coast.Ink;
            Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            StartPosition=FormStartPosition.CenterParent;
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
            categories=Add("Categories",240,13,128,36,Style.Quiet,Close,
                "Return to Mods Manager", "\uE72B");
            CancelButton=categories;
            // Let Close run the normal unsaved-changes and busy checks on Esc.
            categories.DialogResult=DialogResult.None;
            Add("Mods folder",574,13,130,36,Style.Quiet,delegate { OpenFolder(store.Mods); },
                "Open the active mods folder", "\uED25");
            Add("Backups",708,13,110,36,Style.Quiet,delegate {
                string backup=Directory.Exists(store.Backups) ? store.Backups : Path.Combine(store.Home,"backups");
                OpenFolder(backup);
            },"Open local backups", "\uE81C");
            Add("Buy Joe a coffee",840,12,173,38,Style.Coffee,delegate { Browse(CoffeeLink); },
                "Optional support for Joe Martin. Opens PayPal in your browser.");
            mandy=Add("Mandy",310,289,148,38,Style.Option,delegate { draft.Enabled=true; ReadPhoto(); Edited(); },
                "Play as Mandy in Lucia's place. Jason stays himself.");
            lucia=Add("Lucia",464,289,147,38,Style.Option,delegate { draft.Enabled=false; ReadPhoto(); Edited(); },
                "Switch off the mod and restore Lucia.");
            all=Add("All 9",48,347,61,33,Style.Option,delegate { Filter(false); },
                "Show all nine Mandy outfits. Browsing keeps your selection.");
            beach=Add("Beachwear",113,347,99,33,Style.Option,delegate { Filter(true); },
                "Browse outfits 02, 05 and 08. Pick one to preview it before saving.");
            photos=Add("Gallery",216,347,91,33,Style.Quiet,ShowGallery,
                "Browse the three albums and add your screenshots.", "\uE722");
            shuffle=Add("Shuffle",310,347,94,33,Style.Quiet,delegate {
                Pick(Outfits.Shuffle(draft.Look,beachOnly,random));
            },"Pick a different outfit. Save changes when you're ready.", "\uE8B1");
            for (int i=0;i<slots.Length;i++)
            {
                int slot=i;
                slots[i]=Add((i+1).ToString("00"),48+((i%3)*119),389+(i/3)*52,111,44,
                    Style.Slot,delegate { Pick(slot); },"Outfit "+(i+1).ToString("00")+"   /   "+Outfits.Name(i));
            }
            for (int i=0;i<beachSlots.Length;i++)
            {
                int row=i, slot=Outfits.Beach[i];
                var tile=Add(Outfits.Name(slot),48,389+row*52,349,44,Style.Slot,delegate { Pick(slot); },
                    "Choose outfit "+(slot+1).ToString("00")+" for Mandy. Save when you're ready.");
                tile.DrawArt=delegate(Graphics g,bool hot) { Outfits.DrawBeach(g,tile,row,hot); };
                beachSlots[i]=tile;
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
            playChoice=Add("Lucia / Mandy",48,340,562,72,Style.Option,delegate {
                SwitchCharacter(pointerChoice ?? !state.MandyInPlay);
            },SwitchKeys);
            playChoice.DrawArt=DrawChoice;
            playChoice.MouseDown+=delegate(object sender,MouseEventArgs e) {
                if(e.Button==MouseButtons.Left)
                    pointerChoice=e.X<220 ? (bool?)false : e.X>342 ? (bool?)true : null;
            };
            playChoice.MouseUp+=delegate { pointerChoice=null; };
            playChoice.LostFocus+=delegate { pointerChoice=null; };
            playChoice.PreviewKeyDown+=delegate(object sender,PreviewKeyDownEventArgs e) {
                if(e.KeyCode==Keys.Left || e.KeyCode==Keys.Right) e.IsInputKey=true;
            };
            playChoice.KeyDown+=delegate(object sender,KeyEventArgs e) {
                if(e.KeyCode!=Keys.Left && e.KeyCode!=Keys.Right) return;
                e.SuppressKeyPress=true;
                SwitchCharacter(e.KeyCode==Keys.Right);
            };
            otherInstall=Add("Americas Launcher settings",677,440,314,43,Style.Normal,delegate {
                if(!busy && state.WardrobeProtected && !store.SeparateAmericas)
                    DialogResult=DialogResult.Retry;
            },"Manage the existing Mandy Love installation in Americas Launcher.", "\uE713");
            otherInstall.AccessibleDescription="Manage or remove Mandy Love in Americas Launcher. This does not select a character for Play.";
            if (preview) Populate(fixture);
            else Reload(null);
            Shown+=delegate {
                if(state.WardrobeProtected) {
                    if(playChoice.Enabled) playChoice.Select();
                    else main.Select();
                }
            };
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

        internal static void Browse(string url)
        {
            using (Process.Start(new ProcessStartInfo(url) { UseShellExecute=true })) { }
        }

        internal static void OpenFolder(string path)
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
            if(state==null || state.WardrobeProtected!=fresh.WardrobeProtected) {
                if(panorama!=null) panorama.Dispose();
                panorama=Coast.Panorama(!fresh.WardrobeProtected);
            }
            state=fresh;
            other=null;
            if(fresh.WardrobeProtected) {
                var secondary=store.ExistingAmericas();
                if(secondary!=null) other=secondary.Scan();
            }
            var s=state.Settings;
            draft=new SwapSettings { Enabled=s.Enabled, Look=s.Look, Wardrobe=s.Wardrobe,
                LuciaClothes=s.LuciaClothes, SwapPlaces=s.SwapPlaces };
            if(!fresh.WardrobeProtected) {
                ReadPhoto();
                if(beachOnly) BeachPhotos();
            }
            Edited();
        }

        private void Note(string text, bool alert)
        {
            note=text;
            error=alert;
            if(state.WardrobeProtected && !String.IsNullOrEmpty(text))
                main.AccessibleDescription=AccessibleDescription+" "+text+" Close Mods without starting the game.";
            Invalidate();
        }

        private void Edited()
        {
            Sync();
            if (state.WardrobeProtected) Note(state.MandyInPlay ?
                "Choose Lucia to return to your regular story and full clothes editor." :
                "In Play, press F5 to open the full clothes editor or choose "+ClothesRoute+".",false);
            else if (state.Problem!=null) Note(state.Problem,true);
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

        private void Filter(bool showBeach)
        {
            if(beachOnly==showBeach) return;
            beachOnly=showBeach;
            BeachPhotos();
            tips.SetToolTip(shuffle,showBeach ? "Pick another beach look. Save when you're ready." :
                "Pick a different outfit. Save changes when you're ready.");
            Sync();
        }

        private void BeachPhotos()
        {
            for(int i=0;i<beachSlots.Length;i++)
            {
                var tile=beachSlots[i];
                if(tile.Photo!=null) { tile.Photo.Dispose(); tile.Photo=null; }
                if(beachOnly)
                {
                    try { tile.Photo=gallery.Read(Outfits.Beach[i],160); }
                    catch(Exception) { /* Keep the swatch. Gallery can repair a bad copy. */ }
                }
                tile.Invalidate();
            }
        }

        private void ShowGallery()
        {
            using(var view=new Gallery(draft.Enabled ? gallery : gallery.For(Album.Lucia),
                draft.Enabled ? draft.Look : 0) { Icon=Icon }) view.ShowDialog(this);
            ReadPhoto();
            if(beachOnly) BeachPhotos();
        }

        private void ReadPhoto()
        {
            if (photo.Photo!=null) { photo.Photo.Dispose(); photo.Photo=null; }
            photo.DrawArt=null;
            try
            {
                if(draft.Enabled)
                {
                    bool included;
                    photo.Photo=gallery.Preview(draft.Look,880,out included);
                    if(included) photo.DrawArt=delegate(Graphics g,bool hot) { Outfits.DrawCard(g,photo,draft.Look,hot); };
                }
                else photo.Photo=gallery.For(Album.Lucia).Read(0,880);
            }
            catch (Exception) { /* An unreadable thumbnail can be replaced without losing the mod. */ }
            photo.Text=photo.Photo==null ? "Add photo" : "View photo";
            photo.AccessibleName=photo.Text+" for "+(draft.Enabled ? "Outfit "+(draft.Look+1) : "Lucia’s album");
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
            bool choosing=state.WardrobeProtected;
            foreach(var tile in new[]{mandy,lucia,all,beach,shuffle,photos,photo,wardrobe,clothes,story,update,repair,uninstall})
                tile.Visible=!choosing;
            source.Location=new Point((choosing ? 525 : 908)+AutoScrollPosition.X,
                (choosing ? 289 : 456)+AutoScrollPosition.Y);
            source.Enabled=!busy;
            source.AccessibleName="Mandy Love source on GitHub";
            playChoice.Visible=choosing;
            otherInstall.Visible=choosing && other!=null;
            otherInstall.Enabled=!busy && choosing && other!=null;
            main.Top=(choosing ? 553 : 498)+AutoScrollPosition.Y;
            AccessibleDescription=null;
            main.AccessibleDescription=null;
            if(choosing) {
                foreach(var tile in slots) tile.Visible=false;
                foreach(var tile in beachSlots) tile.Visible=false;
                playChoice.Selected=state.MandyInPlay;
                playChoice.Enabled=!busy && state.CanSwitch && !state.Playing;
                playChoice.AccessibleName="Lucia / Mandy, "+(state.MandyInPlay ? "Mandy" : "Lucia")+" selected for Play";
                string route=state.MandyInPlay ? "The full clothes editor stays with Lucia." :
                    "Mandy is off in Play. Press F5 in game or choose "+ClothesRoute+".";
                AccessibleDescription=playChoice.AccessibleName+". "+route+" "+SaveRule+" "+SwitchHint;
                playChoice.AccessibleDescription=route+" "+SaveRule+
                    " The first switch may download the verified Mandy Love mod. "+SwitchHint;
                tips.SetToolTip(playChoice,SwitchHint);
                playChoice.Invalidate();
                categories.Enabled=refresh.Enabled=main.Enabled=!busy;
                main.Text=busy ? "Preparing Play…" : "Close Mods";
                main.Glyph=busy ? null : "\uE8BB";
                main.AccessibleDescription=AccessibleDescription+" Close Mods without starting the game.";
                tips.SetToolTip(main,"Close Mods without starting the game.");
                Invalidate(true);
                return;
            }
            bool first=state.Can(Change.Install);
            bool canEdit=!busy && (first || state.Can(Change.Save));
            bool outfit=canEdit && draft.Enabled;
            Mark(mandy,draft.Enabled,canEdit);
            Mark(lucia,!draft.Enabled,canEdit);
            Mark(all,!beachOnly,!busy);
            Mark(beach,beachOnly,!busy);
            for (int i=0;i<slots.Length;i++)
            {
                slots[i].Visible=!beachOnly;
                Mark(slots[i],draft.Look==i,outfit && !beachOnly);
                slots[i].AccessibleName+=" "+Outfits.Name(i);
            }
            for(int i=0;i<beachSlots.Length;i++)
            {
                int slot=Outfits.Beach[i];
                var tile=beachSlots[i];
                tile.Visible=beachOnly;
                Mark(tile,draft.Look==slot,outfit && beachOnly);
                tile.AccessibleName="Outfit "+(slot+1).ToString("00")+", "+tile.AccessibleName;
            }
            Mark(wardrobe,draft.Wardrobe,outfit);
            Mark(clothes,draft.Wardrobe && draft.LuciaClothes,outfit && draft.Wardrobe);
            Mark(story,draft.SwapPlaces,outfit);
            shuffle.Enabled=outfit;
            categories.Enabled=refresh.Enabled=photos.Enabled=photo.Enabled=source.Enabled=!busy;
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
            else if (store.SeparateAmericas) main.Text="Done";
            else { main.Text="Play Vice Visor"; main.Glyph="\uE768"; main.Enabled=preview || File.Exists(launcher); }
            tips.SetToolTip(main,main.Enabled || busy ? main.Text : "Install the Vice Visor play shortcut first.");
            main.Invalidate();
            Invalidate();
        }

        private void Primary()
        {
            if (state.WardrobeProtected) { if(!busy) DialogResult=DialogResult.OK; return; }
            if (state.Problem!=null) { Warn(state.Problem); return; }
            if (state.Playing) { Reload(null); return; }
            if (state.Can(Change.Install)) Apply(Change.Install);
            else if (state.Older) Apply(Change.Update);
            else if (!state.Current || state.Ini==null) Apply(Change.Repair);
            else if (Dirty) Apply(Change.Save);
            else if (store.SeparateAmericas) Close();
            else
            {
                var current=store.Scan();
                if (!current.Ready || current.Binary!=state.Binary || current.Ini!=state.Ini)
                {
                    Populate(current);
                    if (state.Ready) Note("The mod changed. Review your settings before playing.",true);
                    return;
                }
                if (!preview)
                {
                    ModStore.CheckPath(launcher);
                    using (Process.Start(new ProcessStartInfo(launcher) {
                        WorkingDirectory=store.Runner,UseShellExecute=false,CreateNoWindow=true })) { }
                }
                // Return to the caller after launching the selected regular game.
                DialogResult=DialogResult.OK;
            }
        }

        private string SwitchHint {
            get {
                if(busy) return "Preparing the selected character. Please keep Mods open.";
                if(state.Playing) return "Close the game, then choose Refresh to switch characters.";
                if(!state.CanSwitch) return state.SwitchReason ?? "Character switching is unavailable in this setup.";
                return SwitchKeys;
            }
        }

        private void SwitchCharacter(bool useMandy)
        {
            if(busy || !state.WardrobeProtected || !state.CanSwitch || state.Playing ||
                state.MandyInPlay==useMandy) return;
            var before=state;
            busy=true;
            Sync();
            Note(SwitchHint,false);
            var worker=new BackgroundWorker { WorkerReportsProgress=true };
            worker.DoWork+=delegate(object sender,DoWorkEventArgs e) {
                e.Result=store.SwitchPlay(before,useMandy,delegate(string msg) { worker.ReportProgress(0,msg); });
            };
            worker.ProgressChanged+=delegate(object sender,ProgressChangedEventArgs e) {
                Note((string)e.UserState,false);
            };
            worker.RunWorkerCompleted+=delegate(object sender,RunWorkerCompletedEventArgs e) {
                busy=false;
                worker.Dispose();
                Reload(null);
                if(e.Error!=null) Note(e.Error.GetBaseException().Message,true);
                else if(state.Problem==null) Note((string)e.Result,false);
                if(playChoice.Enabled && playChoice.Visible) playChoice.Select();
            };
            worker.RunWorkerAsync();
        }

        private string Restore {
            get {
                return (store.SeparateAmericas
                    ? "With the mod switched off, start VODKA from Americas Launcher. "
                    : "With the mod switched off, start VODKA from Play Vice Visor. ")+
                    "Save in a new slot, reload that save, play as Lucia and Jason once each, save again and quit.";
            }
        }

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
                if(store.SeparateAmericas && action==Change.Remove) {
                    if(!preview) MessageBox.Show(this,message,Text,MessageBoxButtons.OK,MessageBoxIcon.Information);
                    Close();
                    return;
                }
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

        private void DrawChoice(Graphics g,bool hot)
        {
            bool right=playChoice.Selected;
            Color tint=right ? Coast.Pink : Coast.Mint;
            Color selected=playChoice.Enabled ? tint : Coast.Soft;
            Coast.Panel(g,1,1,559,69,15,Coast.Ink,hot ? selected : Coast.Line);
            Coast.Panel(g,228,12,106,46,23,Color.FromArgb(54,selected),selected);
            using(var brush=new SolidBrush(selected)) g.FillEllipse(brush,right ? 294 : 234,18,34,34);
            Coast.Label(g,"Lucia",113,11,22,right ? Coast.Soft : selected,"Segoe UI Semibold",true);
            Coast.Label(g,"Mandy",448,11,22,right ? selected : Coast.Soft,"Segoe UI Semibold",true);
            Coast.Label(g,right ? "Regular saves" : "Selected",113,41,13,Coast.Light,"Segoe UI",true);
            Coast.Label(g,right ? "Selected" : "Separate saves",448,41,13,Coast.Light,"Segoe UI",true);
        }

        private void DrawPlay(Graphics g)
        {
            bool useMandy=state.MandyInPlay;
            Color accent=useMandy ? Coast.Pink : Coast.Mint;
            Coast.Label(g,"S T O R Y    /    P L A Y   V I C E   V I S O R",32,86,13,Coast.Mint);
            Coast.Label(g,"PLAY AS",34,112,57,Coast.C(0xB13370),"Impact");
            Coast.Label(g,"PLAY AS",32,109,57,Coast.Light,"Impact");
            Coast.Label(g,useMandy ? "MANDY" : "LUCIA",234,109,57,accent,"Impact");
            Status(g,31,157,useMandy ? "Separate saves" : "Regular saves",accent);
            Status(g,198,157,state.Playing ? "Game open" : "Next launch",state.Playing ? Coast.Peach : Coast.Light);
            Coast.Panel(g,24,270,610,361,16,Coast.Card,Coast.Line);
            Coast.Panel(g,653,270,362,361,16,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Shades,49,301,2);
            Coast.Label(g,"Choose your character",92,289,22,Coast.Light);
            Coast.Label(g,useMandy ? "Mandy Love  /  Separate saves" : "Lucia  /  Full clothes editor",49,426,19,accent);
            Coast.Label(g,useMandy ? "Mandy replaces Lucia. Switch back to use the full clothes editor." :
                "Mandy is off. Press F5 in the game to change Lucia’s clothes.",49,456,14,Coast.Light,"Segoe UI");
            Coast.Label(g,"Your progress",49,497,15,Coast.Light);
            bool prepared=state.MandyPrepared || state.MandyInPlay;
            Coast.Label(g,prepared ?
                "Switch back anytime to pick up where you left off." :
                "Your first switch to Mandy copies your saves and settings once.",49,520,14,Coast.Soft,"Segoe UI");
            Coast.Label(g,prepared ?
                "Lucia keeps your regular saves. Mandy keeps a separate copy." :
                "Setup may download Mandy Love. Each story saves separately.",49,542,14,Coast.Soft,"Segoe UI");
            using(var font=new Font("Segoe UI Semibold",14,GraphicsUnit.Pixel))
            using(var brush=new SolidBrush(playChoice.Enabled ? Coast.Mint : Coast.Peach))
                g.DrawString(SwitchHint,font,brush,new RectangleF(49,573,560,50));
            Arcade.Stamp(g,Arcade.Cartridge,677,296,2);
            Coast.Label(g,"When you press Play",715,292,20,Coast.Light);
            Coast.Label(g,useMandy ? "Mandy takes Lucia’s place." : "Lucia stays in your story.",677,349,18,accent);
            Coast.Label(g,"Jason stays Jason.",677,381,14,Coast.Light,"Segoe UI");
            if(other!=null) Coast.Label(g,"Americas Launcher is separate.",677,405,14,Coast.Soft,"Segoe UI");
            using(var p=new Pen(Coast.Line)) {
                g.DrawLine(p,48,488,610,488);
                g.DrawLine(p,677,337,990,337);
                g.DrawLine(p,677,503,990,503);
            }
            Coast.Label(g,"Close this window, then press Play.",677,519,14,Coast.Light);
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
            Coast.Label(g,store.SeparateAmericas ? "Americas Launcher" : "Characters",383,19,17,Coast.Soft);
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(panorama,0,62,W,Coast.Height);
            if(state.WardrobeProtected) {
                DrawPlay(g);
                DrawNote(g);
                return;
            }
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
            Coast.Label(g,"Play as",92,282,21,Coast.Light);
            string choice=!draft.Enabled ? "Lucia’s regular appearance" :
                draft.Wardrobe && draft.LuciaClothes ? "Mandy in story clothing" :
                (draft.Look+1).ToString("00")+"   /   "+Outfits.Name(draft.Look);
            Coast.Label(g,choice,92,310,12.5f,Coast.Soft);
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
            DrawNote(g);
        }

        private void DrawNote(Graphics g)
        {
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
                foreach(var tile in beachSlots) if(tile!=null && tile.Photo!=null) tile.Photo.Dispose();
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
                    if (s.WardrobeProtected) {
                        Console.WriteLine("Play | "+(s.MandyInPlay ? "Mandy, separate saves" : "Lucia, regular saves")+
                            " | "+(s.CanSwitch ? "switch available" : s.SwitchReason));
                        return 0;
                    }
                    Console.WriteLine("Xbox 1.0.2.1 | Mandy Love {0} | {1} | Outfit {2} | VODKA {3}",
                        s.Current ? "verified" : s.Older ? "update available" : "missing",
                        s.Active ? "enabled" : "inactive",s.Settings.Look+1,s.Playing ? "running" : "closed");
                    return 0;
                }
                bool character=args.Length==1 && args[0]=="--character";
                if (args.Length!=0 && !character) return 2;
                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                Application.Run(new ModsHome(store,false,character));
                return 0;
            }
            catch (Exception ex)
            {
                if (args.Length==0 || (args.Length==1 && args[0]=="--character")) MessageBox.Show(ex.Message,"Vice Visor Mods",MessageBoxButtons.OK,MessageBoxIcon.Error);
                else Console.Error.WriteLine(ex.Message);
                return 1;
            }
        }
    }
}
