using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;

namespace ViceVisorMods
{
    internal enum Album { Mandy, Lucia, Jason }

    // User imports are local overrides. The nine read-only Mandy examples
    // stay in the assembly and never occupy or overwrite a user's slot.
    internal sealed class Lookbook
    {
        private readonly string folder,mandyFolder;
        internal readonly Album Character;
        internal Lookbook(string folderPath,Album character=Album.Mandy)
        {
            mandyFolder=folderPath;
            Character=character;
            folder=character==Album.Mandy ? folderPath :
                Path.Combine(Path.GetDirectoryName(folderPath),character.ToString());
        }

        internal Lookbook For(Album character) { return new Lookbook(mandyFolder,character); }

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

        internal Bitmap Preview(int index,int edge,out bool included)
        {
            included=false;
            var local=Read(index,edge);
            if(local!=null || Character!=Album.Mandy) return local;
            using(var stream=typeof(Lookbook).Assembly.GetManifestResourceStream("mandy-0"+(index+1)+".jpg"))
            {
                if(stream==null) return null;
                using(var image=Image.FromStream(stream))
                {
                    var preview=Artwork.Screenshot(image,edge);
                    included=true;
                    return preview;
                }
            }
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
