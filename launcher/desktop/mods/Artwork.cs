using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;

namespace ViceVisorMods
{
    // Shared, bounded imports for local cover art and outfit shots.
    internal static class Artwork
    {
        // Flatten a private copy at preview resolution. The caller owns it.
        // Commit this very bitmap, even if the file or clipboard changes.
        internal static Bitmap Screenshot(Image source, int edge=1600)
        {
            if (source==null) throw new IOException("Copy a screenshot first, then choose Paste.");
            if (source.Width>10000 || source.Height>10000 || (long)source.Width*source.Height>40000000)
                throw new IOException("Choose a smaller screenshot.");
            double scale=Math.Min(1,(double)edge/Math.Max(source.Width,source.Height));
            var img=new Bitmap(Math.Max(1,(int)(source.Width*scale)),Math.Max(1,(int)(source.Height*scale)));
            try
            {
                using (var draw=Graphics.FromImage(img))
                using (var edges=new ImageAttributes())
                {
                    edges.SetWrapMode(WrapMode.TileFlipXY);
                    draw.InterpolationMode=InterpolationMode.HighQualityBicubic;
                    draw.DrawImage(source,new Rectangle(0,0,img.Width,img.Height),
                        0,0,source.Width,source.Height,GraphicsUnit.Pixel,edges);
                }
                return img;
            }
            catch { img.Dispose(); throw; }
        }

        internal static Bitmap Decode(string file, int edge=1600)
        {
            using (var stream=File.OpenRead(file))
            {
                if (stream.Length>32*1024*1024) throw new IOException("Choose a photo under 32 MB.");
                try
                {
                    using (var source=Image.FromStream(stream,false,false))
                    {
                        Guid type=source.RawFormat.Guid;
                        if (type!=ImageFormat.Jpeg.Guid && type!=ImageFormat.Png.Guid)
                            throw new IOException("Choose a JPG or PNG screenshot.");
                        return Screenshot(source,edge);
                    }
                }
                catch (ArgumentException) { throw new IOException("Choose a readable JPG or PNG screenshot."); }
                catch (OutOfMemoryException) { throw new IOException("Choose a smaller, readable screenshot."); }
            }
        }
    }
}
