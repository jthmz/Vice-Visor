using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // Browsing a contact sheet never changes the outfit selected in the manager.
    internal sealed class Gallery : Form
    {
        private const int W=992, H=610;
        private Lookbook book;
        private readonly Tile[] albums=new Tile[3];
        private readonly int[] positions=new int[3];
        private readonly Tile[] slots=new Tile[9];
        private readonly bool[] unreadable=new bool[9];
        private readonly bool[] included=new bool[9];
        private readonly Tile preview, file, paste, zoom, remove, confirm, cancel, done;
        private readonly string photoFolder;
        private int selected;
        private Bitmap current, incoming;
        private bool removing;
        private bool Pending { get { return incoming!=null || removing; } }
        private bool Occupied { get { return (current!=null && !included[selected]) || unreadable[selected]; } }
        private static string Outfit(int index) { return "Outfit "+(index+1).ToString("00"); }
        private string Description(int index)
        {
            return book.Character==Album.Mandy ? Outfits.Name(index) : book.Character+"  /  Local photo";
        }

        internal Gallery(Lookbook gallery, int initial, Func<Image> readClipboard=null)
        {
            book=gallery;
            string local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            if (!String.IsNullOrEmpty(local))
            {
                string path=Path.Combine(local,@"ViceVisor\Photos");
                if (Directory.Exists(path)) photoFolder=path;
            }
            Text="Vice Visor   /   Outfit Gallery";
            StartPosition=FormStartPosition.CenterParent;
            BackColor=Coast.Ink;
            FormBorderStyle=FormBorderStyle.FixedSingle;
            MaximizeBox=MinimizeBox=false;
            AutoScaleMode=AutoScaleMode.None;
            DoubleBuffered=true;
            ClientSize=new Size(W,H);
            var area=Screen.PrimaryScreen.WorkingArea;
            if (Width>area.Width || Height>area.Height)
            {
                AutoScroll=true;
                AutoScrollMinSize=new Size(W,H);
                Size=new Size(Math.Min(Width+20,area.Width),Math.Min(Height+20,area.Height));
            }
            for(int i=0;i<albums.Length;i++)
            {
                var character=(Album)i;
                albums[i]=Add(character.ToString(),362+i*112,27,104,39,Style.Option,delegate { ChangeAlbum(character); });
                albums[i].BackColor=Coast.Ink;
            }
            for (int i=0;i<slots.Length;i++)
            {
                int index=i;
                var tile=Add(Outfit(i),24+202*(i%3),97+158*(i/3),190,146,Style.Photo,delegate { Pick(index); });
                tile.BackColor=Coast.Ink;
                tile.DrawArt=delegate(Graphics g,bool hot) { DrawSlot(g,index,hot); };
                slots[i]=tile;
                if (i!=initial) LoadPhoto(i,false);
            }
            preview=Add("Preview",654,158,294,186,Style.Photo,delegate {
                if (incoming!=null || current!=null) View();
                else if (!Pending) ChooseFile();
            });
            preview.DrawArt=DrawPreview;
            file=Add("Choose file",654,419,142,42,Style.Accent,ChooseFile);
            file.Glyph="\uE8E5";
            paste=Add("Paste",804,419,144,42,Style.Normal,delegate {
                using(var image=readClipboard!=null ? readClipboard() :
                    Clipboard.ContainsImage() ? Clipboard.GetImage() : null)
                    Stage(Artwork.Screenshot(image));
            });
            paste.Glyph="\uE77F";
            paste.AccessibleName="Paste screenshot from the clipboard";
            zoom=Add("View full size",654,478,142,39,Style.Normal,View);
            remove=Add("Remove copy",804,478,144,39,Style.Danger,delegate {
                removing=true;
                Sync();
                cancel.Select();
            });
            // A double-click on Remove must never land on the confirmation.
            confirm=Add("",654,478,142,42,Style.Accent,Commit);
            cancel=Add("Cancel",804,478,144,42,Style.Normal,CancelEdit);
            done=Add("Done",857,27,111,39,Style.Normal,Close);
            done.BackColor=Coast.Ink;
            Pick(initial);
        }

        private void ChangeAlbum(Album next)
        {
            if(Pending || next==book.Character) return;
            book=book.For(next);
            int index=positions[(int)next];
            for(int i=0;i<slots.Length;i++)
                if(i!=index) LoadPhoto(i,false);
            Pick(index);
        }

        private Tile Add(string title,int x,int y,int w,int h,Style style,Action action)
        {
            var button=new Tile(title,x,y,w,h,style,delegate {
                try { action(); }
                catch (Exception e) {
                    MessageBox.Show(this,e.Message,"Outfit Gallery",MessageBoxButtons.OK,MessageBoxIcon.Warning);
                }
            });
            button.BackColor=Coast.Card;
            Controls.Add(button);
            return button;
        }

        private void LoadPhoto(int index,bool large)
        {
            var tile=slots[index];
            if (tile.Photo!=null) { tile.Photo.Dispose(); tile.Photo=null; }
            unreadable[index]=false;
            included[index]=false;
            try
            {
                if (large)
                {
                    current=book.Preview(index,1600,out included[index]);
                    if (current!=null) tile.Photo=Artwork.Screenshot(current,560);
                }
                else tile.Photo=book.Preview(index,560,out included[index]);
            }
            catch (Exception) { unreadable[index]=true; }
            tile.Invalidate();
        }

        private void Pick(int index)
        {
            if (Pending) return;
            selected=index;
            positions[(int)book.Character]=index;
            if (current!=null) { current.Dispose(); current=null; }
            LoadPhoto(index,true);
            Sync();
        }

        private void Sync()
        {
            for(int i=0;i<albums.Length;i++)
            {
                albums[i].Selected=i==(int)book.Character;
                albums[i].Enabled=!Pending;
                albums[i].AccessibleName=albums[i].Text+" album"+(albums[i].Selected ? ", selected" : "");
                albums[i].Invalidate();
            }
            for(int i=0;i<slots.Length;i++)
            {
                var tile=slots[i];
                tile.Enabled=!Pending;
                tile.Selected=i==selected;
                tile.AccessibleName=book.Character+", "+tile.Text+", "+Description(i)+(unreadable[i] ? ", unreadable" :
                    tile.Photo==null ? ", empty" : included[i] ? ", included" : ", saved")
                    +(tile.Selected ? ", selected" : "");
                tile.Invalidate();
            }
            file.Visible=paste.Visible=zoom.Visible=remove.Visible=done.Visible=!Pending;
            zoom.Enabled=current!=null;
            remove.Enabled=Occupied;
            confirm.Visible=cancel.Visible=Pending;
            confirm.Kind=removing ? Style.Danger : Style.Accent;
            confirm.Text=removing ? "Remove copy" : Occupied ? "Replace photo" : "Save photo";
            confirm.AccessibleName=confirm.Text+" for "+book.Character+" "+Outfit(selected);
            preview.Enabled=!removing || current!=null;
            preview.AccessibleName=(incoming!=null ? "Preview new photo for " : current!=null ? "View photo for " :
                "Add photo for ")+Outfit(selected);
            preview.Invalidate();
            Invalidate();
        }

        private void ChooseFile()
        {
            using (var picker=new OpenFileDialog { Title="Choose a photo for "+Outfit(selected),
                Filter="Screenshots (*.jpg, *.jpeg, *.png)|*.jpg;*.jpeg;*.png",RestoreDirectory=true })
            {
                if (photoFolder!=null) picker.InitialDirectory=photoFolder;
                if (picker.ShowDialog(this)==DialogResult.OK) PreviewFile(picker.FileName);
            }
        }

        internal void PreviewFile(string path)
        {
            if (!Pending) Stage(Artwork.Decode(path));
        }

        private void Stage(Bitmap photo)
        {
            incoming=photo;
            Sync();
            cancel.Select();
        }

        private void CancelEdit()
        {
            if (incoming!=null) { incoming.Dispose(); incoming=null; }
            removing=false;
            Pick(selected);
            slots[selected].Select();
        }

        private void Commit()
        {
            if (removing) book.Remove(selected);
            else if (incoming!=null) book.Save(selected,incoming,Occupied);
            CancelEdit();
        }

        protected override bool ProcessCmdKey(ref Message msg,Keys keyData)
        {
            if (keyData!=Keys.Escape) return base.ProcessCmdKey(ref msg,keyData);
            if (Pending) CancelEdit(); else Close();
            return true;
        }

        private void View()
        {
            using(var view=new Form { Text="Vice Visor   /   "+book.Character+"   /   "+Outfit(selected),Icon=Icon,
                StartPosition=FormStartPosition.CenterParent,BackColor=Coast.Ink,ClientSize=ClientSize })
            {
                view.Controls.Add(new PictureBox { Image=incoming??current,Dock=DockStyle.Fill,SizeMode=PictureBoxSizeMode.Zoom });
                view.KeyPreview=true;
                view.KeyDown+=delegate(object sender,KeyEventArgs e) { if (e.KeyCode==Keys.Escape) view.Close(); };
                view.ShowDialog(this);
            }
        }

        private static void Fit(Graphics g,Image photo,int w,int h)
        {
            float scale=Math.Min((float)w/photo.Width,(float)h/photo.Height);
            float x=photo.Width*scale,y=photo.Height*scale;
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(photo,(w-x)/2,(h-y)/2,x,y);
        }

        private void DrawSlot(Graphics g,int index,bool hot)
        {
            var t=slots[index];
            if(included[index] && t.Photo!=null)
            {
                Outfits.DrawCard(g,t,index,hot);
                return;
            }
            Color accent=t.Selected ? Coast.Pink : hot ? Coast.Mint : Coast.Line;
            Coast.Panel(g,1,1,188,144,11,t.Selected ? Coast.C(0x381E37) : Coast.Card,accent);
            var state=g.Save();
            g.TranslateTransform(6,6);
            using(var clip=Coast.Box(0,0,178,100,7)) g.SetClip(clip);
            if (t.Photo!=null) Fit(g,t.Photo,178,100);
            else
            {
                using(var bg=new LinearGradientBrush(new Point(0,0),new Point(178,100),
                    Coast.C(t.Selected ? 0x54264F : 0x272244),Coast.C(0x161D34)))
                    g.FillRectangle(bg,0,0,178,100);
                Color tint=unreadable[index] ? Coast.Peach : hot || t.Selected ? accent : Coast.C(0x8383AC);
                using(var pen=new Pen(tint,1.5f))
                    foreach(int x in new[]{-1,1}) foreach(int y in new[]{-1,1})
                    {
                        int a=89+x*35,b=50+y*27;
                        g.DrawLine(pen,a,b,a-10*x,b);
                        g.DrawLine(pen,a,b,a,b-10*y);
                    }
                Coast.Label(g,unreadable[index] ? "!" : (index+1).ToString("00"),89,30,30,tint,"Consolas",true,FontStyle.Bold);
            }
            g.Restore(state);
            Coast.Label(g,t.Text,15,114,14,t.Selected ? Coast.Pink : Coast.Light);
            if (t.Selected) Arcade.Stamp(g,Arcade.Heart,155,116,2);
            else Coast.Label(g,unreadable[index] ? "Unreadable" : t.Photo==null ? "Empty" : "Saved",
                143,116,12,unreadable[index] ? Coast.Peach : t.Photo==null ? Coast.Soft : Coast.Mint,"Segoe UI",true);
        }

        private void DrawPreview(Graphics g,bool hot)
        {
            var image=incoming??current;
            Coast.Panel(g,1,1,292,184,10,Coast.Ink,hot ? Coast.Pink : Coast.Line);
            var state=g.Save();
            using(var clip=Coast.Box(2,2,290,182,9)) g.SetClip(clip);
            if (image!=null) Fit(g,image,294,186);
            else if (unreadable[selected])
            {
                Arcade.Stamp(g,Arcade.Camera,121,51,2);
                Coast.Label(g,"Can’t open this photo",147,105,15,Coast.Peach,"Segoe UI Semibold",true);
            }
            else Arcade.Photo(g,147,186,hot);
            g.Restore(state);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
            Coast.Prep(g);
            Arcade.Stamp(g,Arcade.Camera,25,19,3);
            Coast.Label(g,"V I C E   V I S O R",123,15,12,Coast.Mint);
            Coast.Label(g,"Outfit Gallery",122,32,30,Coast.Light,"Segoe UI Black",false,FontStyle.Italic);
            int count=0;
            for(int i=0;i<9;i++)
            {
                bool saved=slots[i].Photo!=null;
                if (saved) count++;
                using(var bar=new SolidBrush(saved ? Coast.Mint : Coast.Line)) g.FillRectangle(bar,728+i*12,54,9,5);
            }
            Coast.Label(g,count+" of 9 photos",728,26,14,Coast.Soft);
            Coast.Panel(g,634,97,334,462,16,Coast.Card,Coast.Line);
            Coast.Label(g,Outfit(selected),654,106,23,Coast.Light);
            Coast.Label(g,Description(selected),654,136,13,Coast.Soft);
            string label=removing ? "REMOVE" : Pending ? "PREVIEW" : unreadable[selected] ? "ERROR" :
                included[selected] ? "INCLUDED" : Occupied ? "SAVED" : "EMPTY";
            Color color=removing ? Coast.Peach : Pending ? Coast.Mint : unreadable[selected] ? Coast.Peach :
                included[selected] ? Coast.Pink : Occupied ? Coast.Mint : Coast.Soft;
            Coast.Panel(g,858,117,89,25,12,Coast.Ink,Coast.Line);
            Coast.Label(g,label,902,121,13,color,"Consolas",true);
            string hint=removing ? "Remove the copy for "+Outfit(selected)+"?" :
                Pending ? (Occupied ? "Replace the photo for " : "Save this photo to ")+Outfit(selected)+"?" :
                unreadable[selected] ? "Choose a new photo or remove this copy." :
                included[selected] ? "Add a photo to use yours instead." :
                "Choose a JPG or PNG, or paste a screenshot.";
            Coast.Label(g,hint,654,359,14,Coast.Light);
            Coast.Label(g,removing && book.Character==Album.Mandy ? "The included photo will return." :
                Pending ? "Only this gallery slot will change." :
                photoFolder!=null ? "Choose file opens your Photo Mode folder." : "Use Win + Shift + S, then choose Paste.",
                654,382,13,Coast.Soft,"Segoe UI");
            if (Pending) Coast.Label(g,"Esc cancels this change.",654,431,13,Coast.Soft,"Segoe UI");
            Coast.Label(g,"\uE72E",25,579,15,Coast.Mint,"Segoe MDL2 Assets");
            Coast.Label(g,"Your photos stay on this PC. Browsing keeps your outfit and saves intact.",51,577,14,Coast.Soft,"Segoe UI");
            if(book.Character==Album.Mandy)
                Coast.Label(g,"Mandy Love by DeathWeaver",654,577,14,Coast.Mint,"Segoe UI");
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                foreach(var tile in slots) if (tile!=null && tile.Photo!=null) tile.Photo.Dispose();
                if (current!=null) current.Dispose();
                if (incoming!=null) incoming.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
