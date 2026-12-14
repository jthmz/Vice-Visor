using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // Optional, user-selected screen captures only. Never scan the user's
    // Pictures directory or include photos in the game, backups or releases.
    internal sealed class Lookbook
    {
        private readonly string folder;
        internal Lookbook(string folderPath) { folder=folderPath; }

        private string Slot(int index)
        {
            if (index<0 || index>8) throw new ArgumentOutOfRangeException("index");
            string file=Path.Combine(folder,"outfit-0"+(index+1)+".png");
            ModStore.CheckPath(file);
            return file;
        }

        private static Bitmap Decode(string file)
        {
            if (new FileInfo(file).Length>32*1024*1024) throw new IOException("Choose a photo under 32 MB.");
            using (var stream=File.OpenRead(file))
            using (var source=Image.FromStream(stream,false,true))
            {
                Guid type=source.RawFormat.Guid;
                if (type!=ImageFormat.Jpeg.Guid && type!=ImageFormat.Png.Guid)
                    throw new IOException("Choose a JPG or PNG screenshot.");
                if (source.Width>10000 || source.Height>10000 || (long)source.Width*source.Height>40000000)
                    throw new IOException("Choose a smaller screenshot.");
                double scale=Math.Min(1,1600.0/Math.Max(source.Width,source.Height));
                var img=new Bitmap(Math.Max(1,(int)(source.Width*scale)),Math.Max(1,(int)(source.Height*scale)));
                using (var draw=Graphics.FromImage(img))
                {
                    draw.InterpolationMode=InterpolationMode.HighQualityBicubic;
                    draw.DrawImage(source,0,0,img.Width,img.Height);
                }
                return img;
            }
        }

        internal Bitmap Read(int index)
        {
            string file=Slot(index);
            return File.Exists(file) ? Decode(file) : null;
        }

        internal void Set(int index, string path)
        {
            string file=Slot(index);
            using (var image=Decode(path))
            {
                Directory.CreateDirectory(folder);
                string temp=file+"."+Guid.NewGuid().ToString("N")+".tmp";
                try
                {
                    image.Save(temp,ImageFormat.Png);
                    if (File.Exists(file)) File.Replace(temp,file,null);
                    else File.Move(temp,file);
                }
                finally { if (File.Exists(temp)) File.Delete(temp); }
            }
        }

        internal void Open(Form parent, int index, Bitmap current)
        {
            string title="Outfit "+(index+1);
            if (current!=null)
            using (var view=new Form())
            {
                view.Text="Vice Visor   /   "+title;
                view.Icon=parent.Icon;
                view.BackColor=Coast.Ink;
                view.StartPosition=FormStartPosition.CenterParent;
                view.ClientSize=new Size(Math.Min(parent.Width,900),Math.Min(parent.Height-60,580));
                view.MinimumSize=new Size(370,270);
                var bottom = new Panel { Dock=DockStyle.Bottom,Height=56 };
                bottom.Controls.Add(new Tile("Replace photo",14,9,150,37,Style.Normal,
                    delegate { view.DialogResult=DialogResult.Retry; }));
                bottom.Controls.Add(new Tile("Remove photo",176,9,145,37,Style.Danger,
                    delegate { view.DialogResult=DialogResult.No; }));
                view.Controls.Add(new PictureBox { Image=current, Dock=DockStyle.Fill,SizeMode=PictureBoxSizeMode.Zoom });
                view.Controls.Add(bottom);
                var response=view.ShowDialog(parent);
                if (response==DialogResult.No)
                {
                    if (MessageBox.Show(parent,"Remove this copy from your gallery? Your original stays in place.",
                        title,MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)==DialogResult.Yes)
                        File.Delete(Slot(index));
                    return;
                }
                if (response!=DialogResult.Retry) return;
            }
            using(var picker=new OpenFileDialog { Title="Add your screenshot for "+title,
                Filter="Screenshots (*.jpg, *.jpeg, *.png)|*.jpg;*.jpeg;*.png", RestoreDirectory=true })
                if (picker.ShowDialog(parent)==DialogResult.OK) Set(index,picker.FileName);
        }
    }
}
