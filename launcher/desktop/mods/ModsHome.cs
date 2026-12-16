using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // Keep the landing screen independent of the selected mod, its artwork
    // and any personal photos. Open the editors only on explicit selection.
    internal sealed class ModsHome : Form
    {
        private const int W=Coast.Width,H=574;
        private readonly ModStore store;
        private readonly bool preview;
        private readonly string backups,hideCharacter;
        private readonly Tile backupTile,folderTile,characterTile,photosTile,visibility,uninstall,americas;
        private readonly Bitmap panorama=Coast.Panorama(false);
        private readonly Opening opening;
        private bool playing;

        internal ModsHome(ModStore storage,bool fixture=false,bool openCharacter=false)
        {
            store=storage;
            preview=fixture;
            backups=Path.Combine(store.Home,"backups");
            hideCharacter=Path.Combine(store.Home,"hide-character-mod");
            Text="Vice Visor Mods";
            Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            StartPosition=FormStartPosition.CenterScreen;
            AutoScaleMode=AutoScaleMode.None;
            FormBorderStyle=FormBorderStyle.FixedSingle;
            MaximizeBox=false;
            DoubleBuffered=true;
            BackColor=Coast.Ink;
            ClientSize=new Size(W,H);
            var area=Screen.PrimaryScreen.WorkingArea;
            if (!preview && (Width>area.Width || Height>area.Height))
            {
                AutoScroll=true;
                AutoScrollMinSize=new Size(W,H);
                Size=new Size(Math.Min(Width+20,area.Width),Math.Min(Height+20,area.Height));
            }
            characterTile=Category(0,"Characters","Choose who you play as",Coast.Mint,delegate { Characters(false); });
            photosTile=Category(1,"Outfit gallery","Browse three albums",Coast.Pink,Photos);
            backupTile=Category(2,"Backups","Find your restore copies",Coast.C(0xC0A4FF),
                delegate { Manager.OpenFolder(backups); });
            folderTile=Category(3,"Mods folder","Open in File Explorer",Coast.Peach,
                delegate { Manager.OpenFolder(store.Mods); });
            uninstall=new Tile("Uninstall…",460,12,139,38,Style.Danger,
                delegate { TryOpen(delegate { Characters(true); }); }) {
                BackColor=Coast.Ink, AccessibleName="Review character mod removal",
                AccessibleDescription="Open Characters at Uninstall. Review the save restoration steps before confirming."
            };
            visibility=new Tile("Hide character mod",611,12,216,38,Style.Option,
                delegate { TryOpen(ToggleCharacter); }) { BackColor=Coast.Ink };
            americas=new Tile("Americas Launcher mod…",239,190,246,42,Style.Normal,
                delegate { TryOpen(delegate {
                    var other=store.ExistingAmericas();
                    if(other==null) { RefreshState(); return; }
                    Characters(false,other);
                }); }) {
                BackColor=Coast.Ink, AccessibleName="Manage the Americas Launcher character mod",
                AccessibleDescription="Change or remove the existing swap in Americas Launcher. Regular Play stays separate."
            };
            Controls.Add(americas);
            Controls.Add(uninstall);
            Controls.Add(visibility);
            Controls.Add(new Tile("Buy Joe a coffee",840,12,173,38,Style.Coffee,
                delegate { TryOpen(delegate { Manager.Browse(Manager.CoffeeLink); }); }) { BackColor=Coast.Ink });
            RefreshState();
            if (!preview && !playing && !openCharacter)
                opening=new Opening(this,new Rectangle(580,62,W-580,Coast.Height));
            // A dashboard shortcut is navigation only. Keep a hidden category
            // hidden and never open a secondary install by default.
            if(openCharacter) Shown+=delegate { TryOpen(delegate { Characters(false); }); };
            // Recheck on focus changes only. No background poll while gaming.
            Activated+=delegate { RefreshState(); };
        }

        private void RefreshFolders()
        {
            backupTile.Enabled=Directory.Exists(backups);
            folderTile.Enabled=Directory.Exists(store.Mods);
            backupTile.AccessibleDescription=backupTile.Enabled ? "Open local backup copies" : "No backups yet";
            folderTile.AccessibleDescription=folderTile.Enabled ? "Open the active mods folder" : "No mods folder yet";
        }

        private void RefreshState()
        {
            var current=store.Scan();
            playing=current.Playing;
            bool hidden=File.Exists(hideCharacter);
            visibility.Text=hidden ? "Show character mod" : "Hide character mod";
            visibility.AccessibleName=visibility.Text;
            visibility.AccessibleDescription="Changes only the visible categories and albums. No mods or saved files change.";
            visibility.Selected=hidden;
            characterTile.Visible=!hidden;
            americas.Visible=!hidden && store.ExistingAmericas()!=null;
            characterTile.TabStop=!hidden;
            characterTile.AccessibleDescription=current.WardrobeProtected ?
                (current.MandyInPlay ? "Play as Mandy · Own saves" : "Play as Lucia · Regular saves") :
                current.Current && current.Ini!=null ?
                "Manage or uninstall" : "Choose who you play as";
            uninstall.Visible=!hidden && current.Current && current.Ini!=null;
            uninstall.Enabled=!hidden && current.Can(Change.Save);
            photosTile.AccessibleDescription=hidden ? "Lucia and Jason albums" : "Browse three albums";
            int offset=AutoScrollPosition.X+(hidden ? -126 : 0);
            photosTile.Left=276+offset;
            backupTile.Left=528+offset;
            folderTile.Left=780+offset;
            if (playing && opening!=null) opening.Dispose();
            RefreshFolders();
            Invalidate(true);
        }

        private void ToggleCharacter()
        {
            ModStore.CheckPath(hideCharacter);
            if(File.Exists(hideCharacter)) {
                if(new FileInfo(hideCharacter).Length!=0)
                    throw new IOException("Check the custom hide-character-mod file before restoring the category.");
                File.Delete(hideCharacter);
            } else {
                Directory.CreateDirectory(store.Home);
                using(File.Open(hideCharacter,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {}
            }
            RefreshState();
        }

        private void TryOpen(Action action)
        {
            if (opening!=null) opening.Dispose();
            try { action(); }
            catch (Exception ex)
            {
                if (preview) throw;
                MessageBox.Show(this,ex.Message,Text,MessageBoxButtons.OK,MessageBoxIcon.Warning);
            }
        }

        private void Characters(bool reviewRemoval,ModStore selected=null)
        {
            if(File.Exists(hideCharacter)) { RefreshState(); return; }
            var target=selected ?? store;
            bool openOther=false;
            using(var page=new Manager(target,preview ? target.Scan() : null) { ShowInTaskbar=false })
            {
                if (preview) page.Opacity=0;
                // Navigation only. The existing editor owns consent, backup,
                // restoration and removal, including all compatibility checks.
                if(reviewRemoval) page.Shown+=delegate {
                    foreach(Control button in page.Controls)
                        if(button.Text=="Uninstall" && button.Enabled) { button.Select(); break; }
                };
                DialogResult result=page.ShowDialog(this);
                if (result==DialogResult.OK) { Close(); return; }
                openOther=result==DialogResult.Retry && selected==null;
            }
            RefreshState();
            if(openOther && americas.Visible) americas.PerformClick();
        }

        private void Photos()
        {
            bool hidden=File.Exists(hideCharacter);
            var book=new Lookbook(store.Gallery,hidden ? Album.Lucia : Album.Mandy);
            using(var page=new Gallery(book,hidden ? 0 : store.Scan().Settings.Look) { Icon=Icon })
            {
                if(hidden) {
                    foreach(Control button in page.Controls) {
                        if(button.Text==Album.Mandy.ToString()) {
                            button.Visible=button.TabStop=false;
                        } else if(button.Text==Album.Lucia.ToString() || button.Text==Album.Jason.ToString()) {
                            button.Left-=56;
                        }
                    }
                }
                if (preview) page.Opacity=0;
                page.ShowDialog(this);
            }
            // Another instance can change category visibility while this
            // dialog is open. Returning from it needn't raise Activated.
            RefreshState();
        }

        private Tile Category(int index,string name,string detail,Color accent,Action action)
        {
            var tile=new Tile(name,24+index*252,275,236,234,Style.Normal,delegate { TryOpen(action); });
            tile.BackColor=Coast.Ink;
            tile.AccessibleName=name;
            tile.AccessibleDescription=detail;
            tile.DrawArt=delegate(Graphics g,bool hot) {
                bool active=hot || tile.Focused;
                var tint=tile.Enabled ? accent : Coast.Soft;
                Coast.Panel(g,1,1,233,231,15,active ? Coast.C(0x21253C) : Coast.Card,active ? tint : Coast.Line);
                using(var box=Coast.Box(2,2,231,229,14))
                {
                    var save=g.Save();
                    g.SetClip(box,CombineMode.Intersect);
                    DrawScene(g,index,tint,active);
                    g.Restore(save);
                }
                Coast.Label(g,name,19,155,21,tile.Enabled ? Coast.Light : Coast.Soft);
                Coast.Label(g,tile.AccessibleDescription,19,191,14,Coast.Soft,"Segoe UI");
                if (tile.Enabled)
                    Coast.Label(g,"\uE76C",207,166,15,tint,"Segoe MDL2 Assets",true);
            };
            Controls.Add(tile);
            return tile;
        }

        // Hand-drawn directory badge, paired with the built-in arcade sprites.
        private static readonly string[] Folder={
            "..#######.................",
            ".#wwwwwww#................",
            "#wgggggggg############....",
            "#gyyyyyyyyyggggggggggg#...",
            "#gyy###############yyy#...",
            "#gyy#wwwwwwwwwwwww#yyy#...",
            "#gyy#aammmmmmaaaaa#yyy#...",
            "#gyy#aaaaaaaaaaaaa#yyy#...",
            "#gy######################.",
            "#gy#wwwwwwwwwwwwwwwwwwwww#",
            "#gy#wggggggggggggggggggg#.",
            "#g#wgggggggggggggggggggg#.",
            "#g#wgggggggggggggggggggy#.",
            "##wggggggggggggggggggyy#..",
            "##wgggggggggggggggggyyy#..",
            "#wyyyyyyyyyyyyyyyyyyyy#...",
            ".#####################...."
        };

        private static void DrawScene(Graphics g,int index,Color accent,bool hot)
        {
            using(var sky=new LinearGradientBrush(new Point(0,0),new Point(0,106),
                Coast.C(0x171A36),Color.FromArgb(115,accent)))
                g.FillRectangle(sky,1,1,234,106);
            using(var sea=new LinearGradientBrush(new Point(0,104),new Point(0,145),
                Coast.C(0x252447),Coast.Card)) g.FillRectangle(sea,1,104,234,42);
            using(var grid=new Pen(Color.FromArgb(hot ? 110 : 66,accent)))
            {
                for(int i=-7;i<=7;i++) g.DrawLine(grid,118+i*17,104,118+i*52,145);
                for(int i=0;i<5;i++) g.DrawLine(grid,1,104+i*i*2,235,104+i*i*2);
            }
            using(var hole=new SolidBrush(Color.FromArgb(160,Coast.Ink)))
                g.FillEllipse(hole,62,112,112,10);
            int lift=hot ? 5 : 0;
            if (index==0) Mascot.Draw(g,65,10-lift,106,hot ? 1 : 0);
            if (index==1) Arcade.Stamp(g,Arcade.Camera,66,32-lift,4);
            if (index==2) Arcade.Stamp(g,Arcade.Cartridge,72,23-lift,7);
            if (index==3) Arcade.Stamp(g,Folder,66,34-lift,4);
            using(var pen=new Pen(Coast.Light,2))
            {
                int x=hot ? 188 : 183;
                g.DrawLine(pen,x-5,41,x+5,41); g.DrawLine(pen,x,35,x,47);
                g.DrawLine(pen,43,78,49,78); g.DrawLine(pen,46,74,46,82);
            }
            Coast.Label(g,"0"+(index+1),18,14,14,accent,"Consolas");
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
            Coast.Prep(g);
            Mascot.Draw(g,20,3,56,1);
            Coast.Label(g,"VICE VISOR",79,17,22,Coast.C(0xC9357A),"Segoe UI Black",false,FontStyle.Italic);
            Coast.Label(g,"VICE VISOR",79,15,22,Coast.Light,"Segoe UI Black",false,FontStyle.Italic);
            using(var p=new Pen(Coast.Line)) g.DrawLine(p,224,18,224,44);
            Coast.Label(g,"Story mode",244,18,18,Coast.Soft);
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(panorama,0,62,W,Coast.Height);
            if (opening!=null) opening.Draw(g);
            Coast.Label(g,"M O D   L I B R A R Y",34,90,13,Coast.Mint);
            var title=g.Save();
            g.TranslateTransform(36,113);
            using(var skew=new Matrix(1,0,-.13f,1,0,0)) g.MultiplyTransform(skew);
            Coast.Label(g,"MODS MANAGER",2,3,60,Coast.C(0xCC307A),"Impact");
            Coast.Label(g,"MODS MANAGER",0,0,60,Coast.Light,"Impact");
            g.Restore(title);
            Coast.Label(g,visibility.Selected ? "Character mod hidden" : "Choose a category",32,199,18,Coast.Light);
            using(var dot=new SolidBrush(playing ? Coast.Peach : Coast.Mint)) g.FillEllipse(dot,30,538,8,8);
            Coast.Label(g,playing ? "VODKA is open. Close it to change mods." : "VODKA is closed. Changes apply on your next launch.",
                49,531,14,Coast.Soft,"Segoe UI");
            Coast.Label(g,"Hiding a mod leaves its current settings in place.",645,531,14,Coast.Soft,"Segoe UI");
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                if (opening!=null) opening.Dispose();
                panorama.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
