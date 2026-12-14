using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // Shared by the dashboard and Mods. Only the header is animated. No splash
    // form, delays or update checks, and no clock running between openings.
    internal sealed class Opening : IDisposable, IMessageFilter
    {
        private readonly Form owner;
        private readonly Rectangle area;
        private readonly Stopwatch clock=new Stopwatch();
        private Timer timer;
        internal const int Duration=2760;

        internal Opening(Form owner,Rectangle area)
        {
            this.owner=owner;
            this.area=area;
            owner.Shown+=Start;
            owner.Disposed+=Stop;
            owner.Deactivate+=Stop;
            owner.FormClosed+=Stop;
        }

        [DllImport("user32.dll",EntryPoint="SystemParametersInfoW")]
        private static extern bool SystemParametersInfo(uint action,uint param,out int enabled,uint flags);

        private void Start(object sender,EventArgs e)
        {
            owner.Shown-=Start;
            const uint SPI_GETCLIENTAREAANIMATION=0x1042;
            int enabled;
            if (SystemInformation.HighContrast ||
                !SystemParametersInfo(SPI_GETCLIENTAREAANIMATION,0,out enabled,0) || enabled==0)
            {
                Dispose();
                return;
            }
            timer=new Timer { Interval=33 };
            timer.Tick+=Tick;
            Application.AddMessageFilter(this);
            clock.Start();
            timer.Start();
        }

        // The thread filter also sees input over child controls. Always pass
        // through the same input, including the very first click on Play.
        public bool PreFilterMessage(ref Message m)
        {
            switch (m.Msg)
            {
                case 0x100: case 0x104: // key down
                case 0x201: case 0x204: case 0x207: case 0x20B: // mouse down
                case 0x20A: case 0x20E: // wheel
                case 0xA1: case 0xA4: case 0x246: // title bar or touch
                    Dispose();
                    break;
            }
            return false;
        }

        private void Tick(object sender,EventArgs e)
        {
            if (clock.ElapsedMilliseconds>=Duration || !owner.Visible) Dispose();
            else owner.Invalidate(area);
        }

        private void Stop(object sender,EventArgs e) { Dispose(); }

        public void Dispose()
        {
            owner.Shown-=Start;
            owner.Disposed-=Stop;
            owner.Deactivate-=Stop;
            owner.FormClosed-=Stop;
            if (timer==null) return;
            Application.RemoveMessageFilter(this);
            timer.Stop();
            timer.Dispose();
            timer=null;
            clock.Stop();
            if (!owner.IsDisposed && !owner.Disposing) owner.Invalidate(area);
        }

        internal void Draw(Graphics g)
        {
            if (timer!=null) DrawFrame(g,area,(int)clock.ElapsedMilliseconds);
        }

        // All coordinates below are pixel cells around a ground-level pivot.
        // The moving helmet is the original atlas used in F9 and F10.
        private static readonly string[] Jacket={
            "..##########..",
            ".#aaahhhhaaa#.",
            "#cm#p####p#mc#",
            "#cm#whrrhw#mc#",
            ".#bb#wppw#bb#.",
            ".#bv#cwwc#vb#.",
            ".#bbv#gg#vbb#.",
            ".#mvvbggbvvh#.",
            ".#accmggmpph#.",
            "..##########.."
        };
        private static readonly string[] Boot={
            ".#####....",
            "#mwwaw##..",
            "#mpwhppa#.",
            "#rhhhhwww#",
            "#agggggga#",
            ".########."
        };
        private static readonly string[] Mitten={
            "..####..",
            ".#wwwa#.",
            "#wwawwa#",
            "#awwwaa#",
            ".#aaccc#",
            "..#mmm#.",
            "...###.."
        };
        private static readonly string[] Wave={
            "...##.....",
            ".##ww###..",
            "#wwaawa#..",
            "#awawaaw#.",
            "#awwwwww##",
            "#awwwwaaw#",
            ".#aawwwac#",
            ".#caaccc#.",
            "..#mmmm#..",
            "...####..."
        };
        private static readonly string[] Glint={
            "..g..",
            "..w..",
            "gwwwg",
            "..w..",
            "..g.."
        };

        private static void Limb(Graphics g,int x,int y,int endX,int endY,Color color)
        {
            // Stamp overlapping cells so elbows and knees stay pixel-aligned.
            int count=Math.Max(1,Math.Max(Math.Abs(endX-x),Math.Abs(endY-y)));
            using (var ink=new SolidBrush(Coast.Ink))
            for (int pass=0;pass<2;pass++)
            {
                int r=3-pass;
                if (pass==1) ink.Color=color;
                for (int n=0;n<=count;n++)
                    g.FillRectangle(ink,x+(endX-x)*n/count-r,y+(endY-y)*n/count-r,2*r,2*r);
            }
        }

        private static int Round(double v) { return (int)Math.Round(v); }

        internal static void DrawFrame(Graphics g,Rectangle area,int ms)
        {
            if (ms<0 || ms>=Duration) return;
            const int greeting=1000, leap=1660, landing=2160, sprint=2280;
            int scale=Math.Max(1,area.Height/57);
            bool walking=ms<greeting || ms>=sprint, waving=ms>=greeting && ms<leap;
            double u=Math.Max(0,Math.Min(1,(ms-leap)/(double)(landing-leap)));
            int lift=Round(8*4*u*(1-u));
            double dash=Math.Max(0,(ms-sprint)/(double)(Duration-sprint));
            int mid=area.Width/2, edge=mid+23*scale;
            int x=mid-Round(edge*Math.Max(0,1-ms/(double)greeting))+Round(edge*dash);
            double step=ms<greeting ? ms*Math.PI*8/greeting : dash*Math.PI*6;
            int stride=walking ? Round(Math.Sin(step)*(dash>0 ? 6 : 4)) : 0;
            int bob=walking ? Round(2*Math.Abs(Math.Cos(step))) : 0;
            int crouch=ms>=landing && ms<sprint ? Round(3*Math.Sin((ms-landing)*Math.PI/(sprint-landing))) : 0;
            int waist=-lift-bob+crouch;
            int face=waving || lift>0 ? 1 : crouch>0 ? 3 : dash>0 ? 2 : 0;
            var state=g.Save();
            g.SetClip(area,CombineMode.Intersect);
            g.SmoothingMode=SmoothingMode.None;
            g.PixelOffsetMode=PixelOffsetMode.None;
            g.TranslateTransform(area.Left+x,area.Bottom-scale*3);
            g.ScaleTransform(scale,scale);

            int radius=16-lift/2;
            using (var shade=new SolidBrush(Color.FromArgb(168,Coast.Ink)))
                g.FillEllipse(shade,-radius,-2,2*radius,4);
            if (dash>0)
            {
                using (var trail=new SolidBrush(Coast.Mint))
                {
                    g.FillRectangle(trail,-34,-18,21,1);
                    trail.Color=Coast.Pink;
                    g.FillRectangle(trail,-44,-15,31,2);
                    g.FillRectangle(trail,-29,-11,14,1);
                }
                Arcade.Stamp(g,Glint,-42,-10-bob,1);
            }
            for (int side=-1;side<=1;side+=2)
            {
                int ankle=side*(5+stride+lift/3);
                int foot=-lift-(walking ? Math.Max(0,Round(side*5*Math.Cos(step))) : 0);
                Limb(g,side*3,waist-10,ankle,foot-4,Coast.C(0x514292));
                Arcade.Stamp(g,Boot,ankle-4,foot-6,1);
            }
            int wave=Round(4*Math.Sin((ms-greeting)*Math.PI/160));
            int handX=waving ? 21+wave : 11+lift-stride;
            int handY=waving ? -24+wave : -10-lift*2;
            int leftX=-11-lift-stride;
            Limb(g,-5,waist-15,leftX,waist+(-10-lift*2),Coast.C(0x21ACBE));
            Limb(g,5,waist-15,handX,waist+handY,Coast.C(0xCA398A));
            Arcade.Stamp(g,Jacket,-7,waist-18,1);
            Mascot.Draw(g,-16+(dash>0 ? 3 : 0),waist-45,32,face);
            Arcade.Stamp(g,Mitten,leftX-4,waist-13-lift*2,1);
            if (waving)
            {
                Arcade.Stamp(g,Wave,handX-5,waist+handY-6,1);
                Arcade.Stamp(g,Glint,handX-1,waist-37,1);
            }
            else Arcade.Stamp(g,Mitten,handX-4,waist+handY-3,1);
            if (ms>=leap && ms<sprint)
            {
                int heartY=-30-(ms-leap)/36;
                Arcade.Stamp(g,Arcade.Heart,-29,heartY-2,1);
                Arcade.Stamp(g,Glint,17,heartY+1,1);
            }
            g.Restore(state);
        }
    }
}
