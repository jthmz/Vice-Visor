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
        private readonly string backups;
        private readonly Tile backupTile,folderTile;
        private readonly Bitmap panorama=Coast.Panorama(false);
        private readonly Opening opening;
        private bool playing;

        internal ModsHome(ModStore storage,bool fixture=false)
        {
            store=storage;
            preview=fixture;
            backups=Path.Combine(store.Home,"backups");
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
            Category(0,"Characters","Choose who you play as",Coast.Mint,Characters);
            Category(1,"Outfit gallery","Browse three albums",Coast.Pink,Photos);
            backupTile=Category(2,"Backups","Find your restore copies",Coast.C(0xC0A4FF),
                delegate { Manager.OpenFolder(backups); });
            folderTile=Category(3,"Mods folder","Open in File Explorer",Coast.Peach,
                delegate { Manager.OpenFolder(store.Mods); });
            Controls.Add(new Tile("Buy Joe a coffee",840,12,173,38,Style.Coffee,
                delegate { TryOpen(delegate { Manager.Browse(Manager.CoffeeLink); }); }) { BackColor=Coast.Ink });
            RefreshState();
            if (!preview && !playing)
                opening=new Opening(this,new Rectangle(580,62,W-580,Coast.Height));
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
            playing=store.Scan().Playing;
            if (playing && opening!=null) opening.Dispose();
            RefreshFolders();
            Invalidate();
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

        private void Characters()
        {
            using(var page=new Manager(store,preview ? store.Scan() : null) { ShowInTaskbar=false })
            {
                if (preview) page.Opacity=0;
                if (page.ShowDialog(this)==DialogResult.OK) { Close(); return; }
            }
        }

        private void Photos()
        {
            var current=store.Scan();
            using(var page=new Gallery(new Lookbook(store.Gallery),current.Settings.Look) { Icon=Icon })
            {
                if (preview) page.Opacity=0;
                page.ShowDialog(this);
            }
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
                Coast.Label(g,tile.Enabled ? detail : tile.AccessibleDescription,19,191,14,Coast.Soft,"Segoe UI");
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
            Coast.Label(g,"Choose a category",32,199,18,Coast.Light);
            using(var dot=new SolidBrush(playing ? Coast.Peach : Coast.Mint)) g.FillEllipse(dot,30,538,8,8);
            Coast.Label(g,playing ? "VODKA is open. Close it to change mods." : "VODKA is closed. Changes apply on your next launch.",
                49,531,14,Coast.Soft,"Segoe UI");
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
