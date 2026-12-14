using System;
using System.Drawing;
using System.IO;
using System.Reflection;

namespace ViceVisorMods
{
    // Same RGBA atlas as F9/F10. Snap cell edges to pixels at fractional sizes.
    internal static class Mascot
    {
        private static readonly byte[] Sheet = ReadSheet();

        private static byte[] ReadSheet()
        {
            using (var stream = Assembly.GetExecutingAssembly().GetManifestResourceStream("mascot.rgba"))
            {
                if (stream == null || stream.Length != 16384)
                    throw new InvalidDataException("Missing Vice Visor character art.");
                using (var reader = new BinaryReader(stream)) return reader.ReadBytes(16384);
            }
        }

        internal static void Draw(Graphics g, float x, float y, float size, int face)
        {
            var state = g.Save();
            g.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.None;
            g.PixelOffsetMode = System.Drawing.Drawing2D.PixelOffsetMode.None;
            using (var ink = new SolidBrush(Color.Black))
            for (int i=0;i<1024;i++)
            {
                int offset=4096*face+i*4;
                if (Sheet[offset+3]==0) continue;
                ink.Color=Color.FromArgb(Sheet[offset],Sheet[offset+1],Sheet[offset+2]);
                int col=i%32,row=i/32;
                int left=(int)Math.Round(x+size*col/32),top=(int)Math.Round(y+size*row/32);
                g.FillRectangle(ink,left,top,(int)Math.Round(x+size*(col+1)/32)-left,
                    (int)Math.Round(y+size*(row+1)/32)-top);
            }
            g.Restore(state);
        }
    }
}
