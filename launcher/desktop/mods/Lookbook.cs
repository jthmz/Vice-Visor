using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;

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

        internal Bitmap Read(int index, int edge=1600)
        {
            string file=Slot(index);
            return File.Exists(file) ? Artwork.Decode(file,edge) : null;
        }

        internal void Remove(int index) { File.Delete(Slot(index)); }

        internal void Save(int index, Bitmap image, bool replace)
        {
            string file=Slot(index);
            Directory.CreateDirectory(folder);
            string temp=file+"."+Guid.NewGuid().ToString("N")+".tmp";
            try
            {
                image.Save(temp,ImageFormat.Png);
                // An add cannot silently replace a photo created in the meantime.
                if (replace) File.Replace(temp,file,null);
                else File.Move(temp,file);
            }
            finally { if (File.Exists(temp)) File.Delete(temp); }
        }
    }
}
