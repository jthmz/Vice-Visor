using System;
using System.Drawing;
using System.Drawing.Drawing2D;

namespace ViceVisorMods
{
    // Mandy Love stores zero-based slots. Filtering never renumbers a slot,
    // changes its gallery path or sends a second kind of setting to the mod.
    internal static class Outfits
    {
        private static readonly string[] Names={
            "Knotted tank + denim", "Leopard bikini", "Ribbed tank + orange shorts",
            "Clay tee + bike shorts", "Red wrap + shorts", "Blue hoodie",
            "Grey cami + denim", "Pink bikini top + shorts", "Orange tie tee + shorts"
        };
        internal static readonly int[] Beach={1,4,7};
        internal static string Name(int index) { return Names[index]; }

        internal static int Shuffle(int current,bool beach,Random rng)
        {
            if(!beach) return (current+1+rng.Next(Names.Length-1))%Names.Length;
            int at=Array.IndexOf(Beach,current);
            return Beach[at<0 ? rng.Next(Beach.Length) : (at+1+rng.Next(Beach.Length-1))%Beach.Length];
        }

        // Viewports in the 2560 x 1440 gameplay captures. Keep the full frame
        // available in the viewer and never reframe a player's own import.
        private static readonly Rectangle[] Portraits={
            new Rectangle(608,440,605,983),new Rectangle(605,452,585,940),
            new Rectangle(706,455,559,899),new Rectangle(607,407,615,991),
            new Rectangle(736,477,488,783),new Rectangle(690,487,539,864),
            new Rectangle(605,382,655,1058),new Rectangle(686,478,525,844),
            new Rectangle(717,465,513,824)
        };

        internal static void DrawPortrait(Graphics g,Image image,int index,Rectangle box)
        {
            Rectangle rect=Portraits[index];
            float scale=image.Width/2560f;
            var state=g.Save();
            using(var mask=Coast.Box(box.X,box.Y,box.Width,box.Height,8)) g.SetClip(mask,CombineMode.Intersect);
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(image,box,rect.X*scale,rect.Y*scale,rect.Width*scale,rect.Height*scale,GraphicsUnit.Pixel);
            g.Restore(state);
        }

        internal static void DrawCard(Graphics g,Tile tile,int index,bool hot)
        {
            int w=tile.Width,h=tile.Height;
            Color edge=tile.Selected ? Coast.Pink : hot ? Coast.Mint : Coast.Line;
            Coast.Panel(g,1,1,w-2,h-2,11,tile.Selected ? Coast.C(0x381E37) : Coast.Card,edge);
            int photoWidth=(h-12)*62/100;
            DrawPortrait(g,tile.Photo,index,new Rectangle(6,6,photoWidth,h-12));
            int x=photoWidth+17;
            Coast.Label(g,(index+1).ToString("00"),x,13,22,tile.Selected ? Coast.Pink : Coast.Mint,"Consolas",false,FontStyle.Bold);
            if(tile.Selected) Arcade.Stamp(g,Arcade.Heart,w-33,19,2);
            using(var font=new Font("Segoe UI Semibold",13,GraphicsUnit.Pixel))
            using(var b=new SolidBrush(Coast.Light))
                g.DrawString(Names[index],font,b,new RectangleF(x-2,44,w-x-4,h-76));
            Coast.Label(g,"Included",x,h-29,12,Coast.Soft,"Segoe UI");
        }

        // Fabric swatches remain available for slots without a user photo.
        private static readonly string[][] Fabrics={
            new[]{
                "ggkkggkkkgggkkgggg", "gkgkygggggkggkggkk", "gkkyggkkggkkkggggk",
                "gggggkgykggggggkkg", "kggggkkkgggkkgggkk", "gkkgggggggkgykgggg",
                "kgykgggkkggkkggkkg", "kkkgggkgkgggggkgyg", "ggggggkkgggkkggkkg",
                "ggkkggggggkkyggggg"
            },
            new[]{
                "RRRRRRRFFyyFRRRRRR", "RRRRFFyyFFRRRRRRRR", "RFFyyFFRRRRRRRRRRR",
                "yFFFRRRRRRRFFyyRRR", "RRRRRRRRFFFyFFRRRR", "RRRRRFFyyFFRRRRRRR",
                "RRFFyyFFRRRRRRRRRF", "FFFFRRRRRRRRRFFyyF", "RRRRRRRRRRFFyyFFRR",
                "RRRRRRRFFyyFFRRRRR"
            },
            new[]{
                "hhphhhhhhhphhhhhhh", "hpwphhhhhpwphhhhhp", "hhphhhhhhhphhhhhhh",
                "hhhhhhhhhhhhhhhhhh", "hhhhhhphhhhhhhphhh", "hhhhhpwphhhhhpwphh",
                "hhhhhhphhhhhhhphhh", "hhhhhhhhhhhhhhhhhh", "hhphhhhhhhphhhhhhh",
                "hpwphhhhhpwphhhhhp"
            }
        };

        internal static void DrawBeach(Graphics g,Tile tile,int row,bool hot)
        {
            bool selected=tile.Selected;
            Color text=tile.Enabled ? Coast.Light : Coast.Soft;
            Color edge=selected ? Coast.Pink : hot ? Coast.Mint : Coast.C(0x333A54);
            Color bg=Coast.C(selected ? 0x402038 : hot ? 0x282E46 : 0x1C2135);
            Coast.Panel(g,1,1,tile.Width-2,tile.Height-2,8,bg,edge);
            var state=g.Save();
            using(var mask=Coast.Box(9,7,54,30,5)) g.SetClip(mask,CombineMode.Intersect);
            if(tile.Photo==null) Arcade.Stamp(g,Fabrics[row],9,7,3);
            else
            {
                float scale=Math.Max(54f/tile.Photo.Width,30f/tile.Photo.Height);
                float w=tile.Photo.Width*scale, h=tile.Photo.Height*scale;
                g.InterpolationMode=InterpolationMode.HighQualityBicubic;
                g.DrawImage(tile.Photo,36-w/2,22-h/2,w,h);
            }
            g.Restore(state);
            Coast.Label(g,(Beach[row]+1).ToString("00"),76,12,15,selected ? Coast.Pink : Coast.Mint,
                "Consolas",false,FontStyle.Bold);
            Coast.Label(g,tile.Text,110,11,15,text);
            if(selected) Arcade.Stamp(g,Arcade.Heart,tile.Width-34,14,2);
        }
    }
}
