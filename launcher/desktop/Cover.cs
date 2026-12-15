using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // The game profile never sees the source path or the local poster.
    internal sealed class Cover : Button
    {
        private readonly string file;
        private readonly bool fixture;
        private Bitmap thumb;
        private bool hot;

        internal Cover(string folder,bool fixture)
        {
            this.fixture=fixture;
            file=Path.GetFullPath(Path.Combine(folder,"cover.png"));
            BackColor=Coast.Card;
            Size=new Size(146,210);
            AccessibleName="View or change cover art";
            Cursor=Cursors.Hand;
            FlatStyle=FlatStyle.Flat;
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint |
                ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw,true);
            LoadThumb();
        }

        private void LoadThumb()
        {
            string live=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "ViceVisor","cover.png");
            Bitmap next=null;
            try
            {
                if ((!fixture || !String.Equals(file,live,StringComparison.OrdinalIgnoreCase)) && Revision(file)!=null)
                    next=Artwork.Decode(file,420);
            }
            catch (Exception) { } // A bad local image must not block Play.
            if (next==null) next=Poster();
            if (thumb!=null) thumb.Dispose();
            thumb=next;
            Invalidate();
        }

        private static void Title(Graphics g,string label,int top,int width)
        {
            using (var letters=new GraphicsPath())
            using (var font=new Font("Impact",42,GraphicsUnit.Pixel))
            using (var border=new Pen(Coast.Ink,4))
            using (var shine=new LinearGradientBrush(new Point(0,top),new Point(0,top+31),Coast.Light,Coast.Mint))
            {
                letters.AddString(label,font.FontFamily,0,42,Point.Empty,StringFormat.GenericTypographic);
                var b=letters.GetBounds();
                using (var fit=new Matrix())
                {
                    fit.Translate((140-width)/2f+3,top);
                    fit.Shear(-.16f,0);
                    fit.Scale(width/b.Width,30/b.Height);
                    fit.Translate(-b.Left,-b.Top);
                    letters.Transform(fit);
                }
                shine.InterpolationColors=new ColorBlend { Colors=new[]{Coast.Light,Coast.C(0xCAFDFF),
                    Coast.C(0x3A99DF),Coast.C(0x78FFDE)},Positions=new float[]{0,.48f,.51f,1} };
                border.LineJoin=LineJoin.Round;
                var shadow=g.Save();
                g.TranslateTransform(1,3);
                using(var rim=new Pen(Coast.C(0xF12B83),5)) g.DrawPath(rim,letters);
                g.Restore(shadow);
                g.DrawPath(border,letters);
                g.FillPath(shine,letters);
            }
        }

        private static Bitmap Poster()
        {
            var art=new Bitmap(560,816);
            using (var g=Graphics.FromImage(art))
            using (var skyline=Coast.Panorama(false))
            {
                Coast.Prep(g);
                g.ScaleTransform(4,4);
                g.Clear(Coast.Ink);
                g.DrawImage(skyline,new Rectangle(0,0,140,161),1332,0,334,384,GraphicsUnit.Pixel);
                using (var floor=new LinearGradientBrush(new Point(0,153),new Point(0,204),
                    Coast.C(0x41215B),Coast.Ink)) g.FillRectangle(floor,0,153,140,52);
                using (var lines=new Pen(Coast.C(0x77479D),.6f))
                {
                    for(int i=-9;i<=9;i++) g.DrawLine(lines,70+8*i,153,70+66*i,204);
                    for(int i=0;i<=6;i++) g.DrawLine(lines,0,153+i*i,140,153+i*i);
                }
                Title(g,"VICE",10,88);
                Title(g,"VISOR",44,109);
                using(var shadow=new SolidBrush(Color.FromArgb(185,Coast.Ink))) g.FillEllipse(shadow,36,169,68,7);
                Mascot.Draw(g,22,79,96,0);
                using(var bar=new SolidBrush(Coast.Ink)) g.FillRectangle(bar,0,183,140,22);
                using(var stripe=new Pen(Coast.Pink,1)) g.DrawLine(stripe,0,183,140,183);
                Arcade.Stamp(g,Arcade.Cartridge,10,188,1);
                Coast.Label(g,"J O E   M A R T I N",30,188,8.7f,Coast.Light,"Segoe UI Black");
                for (int i=0;i<3;i++)
                    using(var stripe=new Pen(i==0 ? Coast.Mint : i==1 ? Coast.Pink : Coast.Peach,3))
                        g.DrawLine(stripe,113+i*6,205,121+i*6,183);
            }
            return art;
        }

        private static void DrawCover(Graphics g,Bitmap image,int width,int height,bool focus)
        {
            Coast.Prep(g);
            Coast.Panel(g,1,1,width-2,height-2,9,Coast.Ink,focus ? Coast.Mint : Coast.C(0x636087));
            float scale=Math.Min((width-6f)/image.Width,(height-6f)/image.Height);
            float w=image.Width*scale,h=image.Height*scale;
            var saved=g.Save();
            using(var clip=Coast.Box(3,3,width-6,height-6,7)) g.SetClip(clip,CombineMode.Intersect);
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(image,(width-w)/2,(height-h)/2,w,h);
            g.Restore(saved);
            if (focus)
            {
                Coast.Panel(g,width-36,8,28,28,6,Coast.Ink,Coast.Mint);
                Coast.Label(g,"\uE740",width-22,14,16,Coast.Light,"Segoe MDL2 Assets",true);
            }
        }

        protected override void OnMouseEnter(EventArgs e) { hot=true; base.OnMouseEnter(e); Invalidate(); }
        protected override void OnMouseLeave(EventArgs e) { hot=false; base.OnMouseLeave(e); Invalidate(); }

        protected override void OnPaint(PaintEventArgs e)
        {
            e.Graphics.Clear(BackColor);
            DrawCover(e.Graphics,thumb,Width,Height,hot || (Focused && ShowFocusCues));
        }

        protected override void OnClick(EventArgs e)
        {
            base.OnClick(e);
            if (fixture) return;
            try
            {
                using (var editor=new Editor(file)) editor.ShowDialog(FindForm());
                LoadThumb();
            }
            catch (Exception ex) { MessageBox.Show(this,ex.Message,"Cover art",MessageBoxButtons.OK,MessageBoxIcon.Warning); }
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing && thumb!=null) { thumb.Dispose(); thumb=null; }
            base.Dispose(disposing);
        }

        private static string Revision(string path)
        {
            for(string p=path;p!=null;p=Path.GetDirectoryName(p))
            {
                try
                {
                    if ((File.GetAttributes(p)&FileAttributes.ReparsePoint)!=0)
                        throw new IOException("Choose a local cover folder without links.");
                }
                catch (FileNotFoundException) { }
                catch (DirectoryNotFoundException) { }
            }
            var f=new FileInfo(path);
            return f.Exists ? f.Length+"/"+f.LastWriteTimeUtc.Ticks : null;
        }

        internal sealed class Editor : Form
        {
            private readonly string file,revision;
            private readonly Bitmap current;
            private readonly Tile preview,choose,reset,apply,back;
            private readonly bool unreadable;
            private Bitmap pending;
            private bool restoring;

            internal Editor(string file)
            {
                this.file=file;
                revision=Revision(file);
                if (revision!=null)
                    try { current=Artwork.Decode(file,2048); }
                    catch (IOException) { unreadable=true; }
                if (current==null) current=Poster();
                StartPosition=FormStartPosition.CenterParent;
                Text="Vice Visor   /   Cover art";
                BackColor=Coast.Ink;
                AutoScaleMode=AutoScaleMode.None;
                FormBorderStyle=FormBorderStyle.FixedSingle;
                MaximizeBox=MinimizeBox=false;
                DoubleBuffered=true;
                ClientSize=new Size(726,566);
                var screen=Screen.PrimaryScreen.WorkingArea;
                if (Width>screen.Width || Height>screen.Height)
                {
                    AutoScroll=true;
                    AutoScrollMinSize=ClientSize;
                    Size=new Size(Math.Min(Width+20,screen.Width),Math.Min(Height+20,screen.Height));
                }
                preview=Add("View at actual size",24,24,356,516,Style.Photo,View);
                preview.DrawArt=delegate(Graphics g,bool hover) {
                    DrawCover(g,pending??current,preview.Width,preview.Height,hover);
                };
                choose=Add("Choose image",412,255,284,46,Style.Accent,Pick);
                choose.Glyph="\uE8E5";
                Add("View full size",412,313,284,42,Style.Normal,View);
                reset=Add("Restore default",412,366,284,42,Style.Normal,delegate { Stage(Poster(),true); });
                apply=Add("Use cover",412,366,284,42,Style.Accent,Commit);
                back=Add("Done",412,499,284,41,Style.Quiet,Close);
                CancelButton=back;
                Sync();
            }

            private Tile Add(string text,int x,int y,int w,int h,Style style,Action action)
            {
                var tile=new Tile(text,x,y,w,h,style,delegate {
                    try { action(); }
                    catch(Exception e) { MessageBox.Show(this,e.Message,"Cover art",MessageBoxButtons.OK,MessageBoxIcon.Warning); }
                });
                tile.BackColor=BackColor;
                Controls.Add(tile);
                return tile;
            }

            private void Pick()
            {
                using(var picker=new OpenFileDialog { Title="Choose a local cover",RestoreDirectory=true,
                    Filter="Cover art (*.jpg, *.jpeg, *.png)|*.jpg;*.jpeg;*.png" })
                    if (picker.ShowDialog(this)==DialogResult.OK) PreviewFile(picker.FileName);
            }

            internal void PreviewFile(string source)
            {
                if (String.Equals(Path.GetFullPath(source),file,StringComparison.OrdinalIgnoreCase))
                    throw new IOException("This is already your cover. Choose another image.");
                Stage(Artwork.Decode(source,2048),false);
            }

            private void Stage(Bitmap image,bool restore)
            {
                if (pending!=null) pending.Dispose();
                pending=image;
                restoring=restore;
                Sync();
                back.Select();
            }

            private void Sync()
            {
                choose.Visible=reset.Visible=pending==null;
                reset.Enabled=revision!=null;
                apply.Visible=pending!=null;
                apply.Top=restoring ? 255 : 366;
                apply.Text=restoring ? "Confirm reset" : revision!=null ? "Replace cover" : "Use this cover";
                back.Text=pending==null ? "Done" : "Cancel";
                preview.Invalidate();
                Invalidate();
            }

            private void Commit()
            {
                if (pending==null) return;
                string folder=Path.GetDirectoryName(file);
                if (revision!=Revision(file)) throw new IOException("Cover changed. Reopen the preview and try again.");
                Directory.CreateDirectory(folder);
                string backup=null;
                if (revision!=null)
                {
                    backup=Path.Combine(folder,"backups","covers",Guid.NewGuid().ToString("N")+".png");
                    Revision(backup);
                    Directory.CreateDirectory(Path.GetDirectoryName(backup));
                }
                if (restoring) File.Move(file,backup);
                else
                {
                    string temp=file+"."+Guid.NewGuid().ToString("N")+".tmp";
                    try
                    {
                        using(var output=new FileStream(temp,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                            pending.Save(output,ImageFormat.Png);
                        if (revision==null) File.Move(temp,file);
                        else File.Replace(temp,file,backup);
                    }
                    finally { if (File.Exists(temp)) File.Delete(temp); }
                }
                Close();
            }

            private void View()
            {
                var art=pending??current;
                var bounds=Screen.FromControl(this).WorkingArea;
                using(var view=new Form { Text="Vice Visor   /   Cover at 100%",StartPosition=FormStartPosition.CenterParent,
                    AutoScroll=true,BackColor=Coast.Ink,KeyPreview=true,ClientSize=new Size(
                        Math.Min(art.Width,bounds.Width-72),Math.Min(art.Height,bounds.Height-96)) })
                {
                    view.Controls.Add(new PictureBox { Image=art,SizeMode=PictureBoxSizeMode.Normal,Size=art.Size });
                    view.KeyDown+=delegate(object sender,KeyEventArgs e) { if (e.KeyCode==Keys.Escape) view.Close(); };
                    view.ShowDialog(this);
                }
            }

            protected override void OnPaint(PaintEventArgs e)
            {
                base.OnPaint(e);
                var g=e.Graphics;
                g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
                Coast.Prep(g);
                Arcade.Stamp(g,Arcade.Camera,412,37,2);
                Coast.Label(g,"C O V E R   A R T",480,49,15,Coast.Mint,"Consolas");
                string title=pending!=null ? restoring ? "Restore default?" : "Preview cover" :
                    revision==null || unreadable ? "Arcade edition" : "Your cover";
                Coast.Label(g,title,412,96,28,Coast.Light);
                string note=pending!=null ? "The previous cover goes to backups." :
                    unreadable ? "The saved image could not be read." : "Choose a JPG or PNG up to 32 MB.";
                if (pending!=null && revision==null) note="Save a private copy on this PC.";
                Coast.Label(g,note,412,158,15,unreadable ? Coast.Peach : Coast.Soft,"Segoe UI");
                Coast.Label(g,"Your original file stays untouched.",412,184,15,Coast.Soft,"Segoe UI");
                Coast.Label(g,"This changes the launcher only.",412,446,14,Coast.Soft,"Segoe UI");
            }

            protected override void Dispose(bool disposing)
            {
                if (disposing)
                {
                    if (current!=null) current.Dispose();
                    if (pending!=null) pending.Dispose();
                }
                base.Dispose(disposing);
            }
        }
    }
}

namespace ViceVisorMods
{
    // Read the same book as settings/menu/life.rs. A partial book is locked
    // in game, so never show a balance from just the first readable record.
    internal sealed class LifeSummary
    {
        internal string Name="RESIDENT";
        internal int Day, Cash;
        internal bool Started, Unknown;

        internal static LifeSummary Read(string studioRoot)
        {
            try
            {
                // Never fall back to the regular story or preview profile.
                if(String.IsNullOrWhiteSpace(studioRoot) || Path.GetPathRoot(studioRoot).Length!=3 ||
                    studioRoot[1]!=':')
                    throw new FormatException();
                string path=Path.Combine(Path.GetFullPath(studioRoot),@"data\7952987A\ram-assist\vice-life.txt");
                var chain=new System.Collections.Generic.Stack<string>();
                for(string p=path;p!=null;p=Path.GetDirectoryName(p)) chain.Push(p);
                foreach(string p in chain)
                {
                    var flags=File.GetAttributes(p);
                    if((flags&FileAttributes.ReparsePoint)!=0) throw new FormatException();
                    bool folder=(flags&FileAttributes.Directory)!=0;
                    if(p==path ? folder : !folder) throw new FormatException();
                }

                using(var input=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read|FileShare.Delete))
                using(var reader=new BinaryReader(input))
                {
                    byte[] bytes=reader.ReadBytes(4097);
                    if(bytes.Length>4096) throw new FormatException();
                    return Decode(new System.Text.UTF8Encoding(false,true).GetString(bytes));
                }
            }
            catch(FileNotFoundException) { return new LifeSummary(); }
            catch(DirectoryNotFoundException) { return new LifeSummary(); }
            catch(IOException) { }
            catch(UnauthorizedAccessException) { }
            catch(System.Security.SecurityException) { }
            catch(ArgumentException) { }
            catch(NotSupportedException) { }
            catch(FormatException) { }
            return new LifeSummary { Unknown=true };
        }

        private const int Cap=99999999;
        // Appearance, cash/day, needs, career, shifts, home, upgrades.
        private static readonly int[] Limits={
            5,2,5,4,5,3,3,2,3,2,2, Cap,Cap, 100,100,100, 2, Cap,Cap,Cap, 2, 1,1,1
        };

        private static int Number(string text,int max)
        {
            int value;
            if(text.StartsWith("+",StringComparison.Ordinal)) text=text.Substring(1);
            if(!Int32.TryParse(text,System.Globalization.NumberStyles.None,
                System.Globalization.CultureInfo.InvariantCulture,out value) || value>max)
                throw new FormatException();
            return value;
        }

        private static float[] PointOrNone(string line)
        {
            if(line=="-") return null;
            return ParsePoint(line.Split((char[])null,StringSplitOptions.RemoveEmptyEntries),0);
        }

        private static float[] ParsePoint(string[] fields,int start)
        {
            if(fields.Length!=start+3) throw new FormatException();
            float[] point=new float[3];
            for(int i=0;i<3;i++)
                if(!Single.TryParse(fields[start+i],System.Globalization.NumberStyles.Float,
                    System.Globalization.CultureInfo.InvariantCulture,out point[i]) ||
                    Single.IsNaN(point[i]) || Math.Abs(point[i])>100000f) throw new FormatException();
            return point;
        }

        // Match life/gigs.rs Record::read for every resident, including inactive slots.
        private static bool ActiveGig(string line)
        {
            var fields=line.Split((char[])null,StringSplitOptions.RemoveEmptyEntries);
            if(fields.Length<3) throw new FormatException();
            Number(fields[0],Cap);
            Number(fields[1],Cap);
            if(fields[2]=="-" && fields.Length==3) return false;
            if(fields[2]!="market" && fields[2]!="race") throw new FormatException();
            ParsePoint(fields,3);
            return true;
        }

        private static bool Doorway(float[] door,float[] room)
        {
            if(room==null) return false;
            double x=door[0]-room[0], y=door[1]-room[1];
            return (float)Math.Sqrt(x*x+y*y)<=25f && Math.Abs(door[2]-room[2])<=6f;
        }

        private static LifeSummary Decode(string text)
        {
            if(text.IndexOf('\0')>=0) throw new FormatException();
            string[] lines=text.Replace("\r\n","\n").Split('\n');
            bool legacy=lines[0].StartsWith("VV-LIFE-1 ",StringComparison.Ordinal);
            bool gigs=lines[0].StartsWith("VV-LIFE-3 ",StringComparison.Ordinal);
            if(!legacy && !gigs && !lines[0].StartsWith("VV-LIFE-2 ",StringComparison.Ordinal))
                throw new FormatException();
            int active=Number(lines[0].Substring(10),2);
            int count=lines.Length-(lines[lines.Length-1]=="" ? 1 : 0);
            if(count!=1+3*(legacy ? 6 : gigs ? 11 : 10)) throw new FormatException();

            var result=new LifeSummary();
            int line=1;
            for(int slot=0;slot<3;slot++)
            {
                string name=lines[line++];
                if(name.Length>12 || String.IsNullOrWhiteSpace(name)) throw new FormatException();
                foreach(char c in name)
                    if(" ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-'".IndexOf(c)<0)
                        throw new FormatException();

                string[] fields=lines[line++].Split((char[])null,StringSplitOptions.RemoveEmptyEntries);
                if(fields.Length!=Limits.Length) throw new FormatException();
                int[] values=new int[Limits.Length];
                for(int i=0;i<values.Length;i++) values[i]=Number(fields[i],Limits[i]);
                if(values[12]==0) throw new FormatException();
                if(!legacy) Number(lines[line++],9); // Outfit, zero means none.
                bool activeGig=gigs && ActiveGig(lines[line++]);
                var shift=PointOrNone(lines[line++]);
                if(activeGig && shift!=null) throw new FormatException();
                var homes=new float[3][];
                for(int i=0;i<3;i++) homes[i]=PointOrNone(lines[line++]);
                for(int i=0;i<3;i++)
                {
                    var door=legacy ? null : PointOrNone(lines[line++]);
                    if((door!=null && !Doorway(door,homes[i])) ||
                        (values[21+i]!=0 && homes[i]==null) ||
                        (homes[i]!=null && homes[values[20]]==null)) throw new FormatException();
                }
                if(slot==active)
                {
                    result.Name=name.Trim().ToUpperInvariant();
                    result.Cash=values[11];
                    result.Day=values[12];
                    result.Started=true;
                }
            }
            return result;
        }
    }
}
