using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;

namespace ViceVisorMods
{
    // The same hand-drawn visor appears on the shortcut and in the app header.
    internal static class Coast
    {
        internal const int Width = 1040, Height = 192;
        internal static Color Ink = C(0x0B0D18), Card = C(0x131728), Line = C(0x2B3046),
            Light = C(0xF6F7FF), Soft = C(0xABB3CC), Mint = C(0x5EEFCD),
            Pink = C(0xFF68B2), Peach = C(0xFFB877);

        internal static Color C(int rgb) { return Color.FromArgb(255, Color.FromArgb(rgb)); }

        internal static GraphicsPath Box(float x, float y, float w, float h, float r)
        {
            var p = new GraphicsPath();
            float d = 2 * r;
            p.AddArc(x, y, d, d, 180, 90);
            p.AddArc(x+w-d, y, d, d, 270, 90);
            p.AddArc(x+w-d, y+h-d, d, d, 0, 90);
            p.AddArc(x, y+h-d, d, d, 90, 90);
            p.CloseFigure();
            return p;
        }

        internal static void Panel(Graphics g, float x, float y, float w, float h, float r, Color bg, Color border)
        {
            using (var path = Box(x, y, w, h, r))
            using (var brush = new SolidBrush(bg))
            using (var pen = new Pen(border))
            {
                g.FillPath(brush, path);
                g.DrawPath(pen, path);
            }
        }

        internal static void Label(Graphics g, string text, float x, float y, float size, Color color,
            string face = "Segoe UI Semibold", bool center = false, FontStyle style = FontStyle.Regular)
        {
            using (var font = new Font(face, size, style, GraphicsUnit.Pixel))
            using (var brush = new SolidBrush(color))
            using (var fmt = new StringFormat(StringFormat.GenericTypographic))
            {
                if (center) fmt.Alignment = StringAlignment.Center;
                g.DrawString(text, font, brush, x, y, fmt);
            }
        }

        internal static void Prep(Graphics g)
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
        }

        private static void Poly(Graphics g, Brush b, params int[] coords)
        {
            var pts = new Point[coords.Length/2];
            for (int i = 0; i < pts.Length; ++i) pts[i] = new Point(coords[2*i], coords[2*i+1]);
            g.FillPolygon(b, pts);
        }

        internal static void Helmet(Graphics g, float x, float y, float size)
        {
            var saved = g.Save();
            g.TranslateTransform(x, y);
            g.ScaleTransform(size/100f, size/100f);
            using (var edge = new LinearGradientBrush(new Point(16,10), new Point(83,87), Mint, Pink))
            using (var shell = new SolidBrush(C(0x111427)))
            using (var lens = new LinearGradientBrush(new Point(21,40),new Point(79,54),C(0xFF3F9F),C(0xFFB864)))
            {
                Poly(g, edge, 3,39, 14,20, 36,7, 64,7, 86,20, 97,39, 93,63, 79,81, 56,96, 44,96, 21,81, 7,63);
                Poly(g, shell, 9,40, 19,24, 38,13, 62,13, 81,24, 91,40, 88,61, 74,78, 54,90, 46,90, 26,78, 12,61);
                Poly(g, edge, 23,29, 39,17, 61,17, 77,29, 55,23, 45,23);
                Poly(g, lens, 13,37, 34,32, 66,32, 87,37, 81,55, 65,60, 35,60, 19,55);
                Poly(g, Brushes.White, 17,39, 36,36, 62,36, 31,41, 20,47);
                Poly(g, edge, 20,60, 38,67, 46,83, 29,73);
                Poly(g, edge, 80,60, 62,67, 54,83, 71,73);
            }
            g.Restore(saved);
        }

        private static void Palm(Graphics g, int x, int y, float scale, float angle, Color tone)
        {
            var saved = g.Save();
            g.TranslateTransform(x,y);
            g.RotateTransform(angle);
            g.ScaleTransform(scale,scale);
            using (var b = new SolidBrush(tone))
            using (var trunk = new GraphicsPath())
            {
                trunk.AddBezier(-2,0,-1,54,-17,105,-34,166);
                trunk.AddBezier(-21,166,-9,112,6,53,2,0);
                g.FillPath(b,trunk);
                int[] angles = { -163,-128,-90,-54,-18,13,47,78,117,151 };
                foreach (int a in angles)
                {
                    var state = g.Save();
                    g.RotateTransform(a);
                    float len = 41 + Math.Abs(a*13)%23;
                    float curve = (Math.Abs(a) > 90 ? -1 : 1) * (12 + Math.Abs(a)%19);
                    using (var stem = new Pen(tone,1.4f))
                        g.DrawBezier(stem,0,0,len*.36f,-curve*.24f,len*.74f,-curve*.18f,len,curve);
                    for (int j=0; j<24; j++)
                    {
                        double t=j/24.0;
                        int px=(int)(len*t);
                        int py=(int)(curve*(1.55*t*t-.55*t));
                        int dy=(int)((curve < 0 ? -1 : 1)*(4+Math.Sin(Math.PI*t)*10)*(1.1-t*.48));
                        Poly(g,b, px,py, px+5,py, px+6+j%4,py+dy);
                        Poly(g,b, px,py, px+5,py, px+6,py-dy/2);
                    }
                    g.Restore(state);
                }
                g.FillEllipse(b,-6,-6,12,14);
            }
            g.Restore(saved);
        }

        private static void Spark(Graphics g, int x, int y, int r)
        {
            using (var fill = new SolidBrush(Color.FromArgb(215,255,244,223)))
                Poly(g,fill,x,y-r,x+1,y-1,x+r*2/3,y,x+1,y+1,x,y+r,x-1,y+1,x-r*2/3,y,x-1,y-1);
        }

        private static void City(Graphics g, Random rng, int horizon, int height, Color color)
        {
            using (var b = new SolidBrush(color))
            using (var windows = new SolidBrush(Color.FromArgb(147,255,163,172)))
            using (var light = new Pen(Pink,1))
            {
                for (int x=333; x<Width; )
                {
                    int w = rng.Next(8,23);
                    int h = rng.Next(6,height);
                    if (x>655 && x<825) h=h/3;
                    if (x>550 && x<640) h=(int)(h*1.45);
                    int y=horizon-h;
                    g.FillRectangle(b,x,y,w,h);
                    if (rng.Next(3)==0)
                    {
                        g.FillRectangle(b,x+3,y-6,w-6,6);
                        g.FillRectangle(b,x+w/2,y-17,1,16);
                        g.DrawLine(light,x+w/2,y-17,x+w/2,y-16);
                    }
                    if (rng.Next(4)==0) g.DrawLine(light,x,y,x+w,y);
                    for (int yy=y+4; yy<horizon-1; yy+=4)
                        for (int i=x+2; i<x+w-1; i+=4)
                            if (rng.Next(5)==0) g.FillRectangle(windows,i,yy,2,1);
                    x+=w+rng.Next(0,5);
                }
            }
        }

        internal static Bitmap Panorama()
        {
            var img = new Bitmap(Width*2,Height*2);
            using (var g=Graphics.FromImage(img))
            {
                Prep(g);
                g.ScaleTransform(2,2);
                int horizon=137;
                var rng=new Random(74);
                using (var sky=new LinearGradientBrush(new Point(0,-1),new Point(0,140),C(0x23104A),C(0xFF9E79)))
                {
                    sky.InterpolationColors=new ColorBlend { Colors=new[]{ C(0x21164B),C(0x94317C),C(0xF75988),C(0xFFA683) },
                        Positions=new float[]{0,.48f,.83f,1} };
                    g.FillRectangle(sky,0,0,Width,Height);
                }
                for(int i=0;i<120;i++)
                    using(var b=new SolidBrush(Color.FromArgb(rng.Next(70,230),255,218,206)))
                        g.FillEllipse(b,rng.Next(Width),rng.Next(84),1.3f,1.3f);
                for (int r=245;r>65;r-=4)
                    using(var b=new SolidBrush(Color.FromArgb(6,255,104,97))) g.FillEllipse(b,744-r,91-r,r*2,r*2);
                using(var sun = new LinearGradientBrush(new Point(0,12),new Point(0,142),C(0xFFF8B0),C(0xFF725B)))
                using(var circle = new GraphicsPath())
                {
                    var state=g.Save();
                    circle.AddEllipse(668,14,152,152);
                    g.SetClip(circle);
                    g.FillRectangle(sun,668,12,154,46);
                    for(int y=59;y<horizon;y+=10) g.FillRectangle(sun,668,y,154,9-(y-59)/16);
                    g.Restore(state);
                }
                for(int i=0;i<24;i++)
                {
                    int x=rng.Next(450,1050), y=rng.Next(27,112);
                    using(var b=new SolidBrush(Color.FromArgb(48,255,184,195)))
                        Poly(g,b,x-55,y,x+51,y-2,x+85,y,x+16,y+1);
                }
                City(g,rng,horizon,68,C(0x743068));
                City(g,rng,horizon,52,C(0x30194F));
                City(g,rng,horizon,32,C(0x171432));
                using (var sea=new LinearGradientBrush(new Point(0,135),new Point(0,194),C(0xBF3E83),C(0x15152F)))
                    g.FillRectangle(sea,0,horizon,Width,Height-horizon);
                for (int i=0;i<510;i++)
                {
                    int x=rng.Next(390,Width),y=rng.Next(horizon,Height);
                    Color color = Math.Abs(x-744)<rng.Next(16,108) ? C(0xFFCE92) : (i%4==0 ? Mint : Pink);
                    using (var pen=new Pen(Color.FromArgb(rng.Next(25,165),color),rng.Next(1,3)*.55f))
                        g.DrawLine(pen,x,y,x+rng.Next(2,28),y);
                }
                using(var shade=new LinearGradientBrush(new Point(0,0),new Point(623,0),Ink,Color.Transparent))
                {
                    shade.InterpolationColors=new ColorBlend { Colors=new[]{C(0x14112A),C(0x19132E),Color.FromArgb(207,35,17,52),Color.FromArgb(0,26,18,50)},
                        Positions=new float[]{0,.34f,.64f,1} };
                    g.FillRectangle(shade,0,0,623,Height);
                }
                Palm(g,489,79,.82f,-2,C(0x1C1534));
                Palm(g,553,41,1.0f,14,C(0x101129));
                Palm(g,897,67,.87f,-24,C(0x191130));
                Palm(g,972,19,1.42f,-16,C(0x0B0D20));
                Palm(g,1032,100,1.08f,20,C(0x0F112C));
                Spark(g,609,22,5); Spark(g,850,39,7); Spark(g,414,59,6);
                using(var wave=new SolidBrush(C(0x0F1127)))
                    Poly(g,wave,832,Height,900,180,955,174,Width,163,Width,Height);
                var title=g.Save();
                using (var skew=new Matrix(1,0,-.15f,1,13,0))
                {
                    g.MultiplyTransform(skew);
                    Label(g,"MANDY",31,38,78,Light,"Impact");
                }
                g.Restore(title);
                // A continuous neon pen stroke for the Love wordmark.
                var lettering=g.Save();
                g.TranslateTransform(226,76);
                g.RotateTransform(-10);
                using (var sign=new GraphicsPath())
                {
                    sign.AddBezier(3,33,17,28,58,0,41,-4);
                    sign.AddBezier(41,-4,25,-9,28,49,4,57);
                    sign.AddBezier(4,57,-9,61,3,44,16,50);
                    sign.AddBezier(16,50,29,56,45,65,65,52);
                    sign.StartFigure();
                    sign.AddBezier(58,32,45,35,39,58,53,55);
                    sign.AddBezier(53,55,61,53,69,31,60,31);
                    sign.AddBezier(60,31,51,32,63,44,77,31);
                    sign.AddBezier(77,31,73,41,72,50,75,54);
                    sign.AddBezier(75,54,87,47,99,31,92,29);
                    sign.AddBezier(92,29,85,27,90,45,101,45);
                    sign.AddBezier(101,45,114,45,126,27,115,30);
                    sign.AddBezier(115,30,105,32,92,54,109,55);
                    sign.AddBezier(109,55,119,56,128,48,139,41);
                    sign.StartFigure();
                    sign.AddBezier(18,75,52,63,104,61,148,66);
                    foreach(int w in new[]{23,15,10,6,3})
                    using(var pen=new Pen(w==3 ? C(0xFFE4FA) : Color.FromArgb(w==6 ? 255 : 49,255,36,142),w))
                    {
                        pen.StartCap=pen.EndCap=LineCap.Round;
                        pen.LineJoin=LineJoin.Round;
                        g.DrawPath(pen,sign);
                    }
                }
                g.Restore(lettering);
                Spark(g,369,81,11);
            }
            return img;
        }
    }
}
