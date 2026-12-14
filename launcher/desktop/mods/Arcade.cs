using System.Drawing;
using System.Drawing.Drawing2D;

namespace ViceVisorMods
{
    // Hand-drawn sprites. Runs of the same color are painted as a single
    // rectangle at integer coordinates so small highlights remain sharp.
    internal static class Arcade
    {
        internal static readonly string[] Shades = {
            "################",
            "#wwaaac##wwaaac#",
            ".#wpaac##wpaaa#.",
            ".#ppbbc##ppbbc#.",
            "..#rvv#..#rvv#..",
            "...###....###..."
        };
        internal static readonly string[] Cartridge = {
            "..#########..",
            ".#aawwwwwaa#.",
            "#ac#ppppp#ca#",
            "#ac#ggggg#ca#",
            "#ac#mmmmm#ca#",
            "#ac#bbvvv#ca#",
            "#ac#######ca#",
            "#ammmmmmmmmc#",
            "#cmaaamaaamc#",
            "#cc#######cc#",
            ".##gygygyg##.",
            "...#######..."
        };
        internal static readonly string[] Heart = {
            ".##...##.",
            "#wph.hpp#",
            "#whhhhhh#",
            "#phhhhhp#",
            ".#phhhr#.",
            "..#phr#..",
            "...#r#...",
            "....#...."
        };
        internal static readonly string[] Cup = {
            "..g..y.....",
            ".g..g......",
            "..y..g.....",
            "...........",
            "wwwwwwwwgg.",
            "aggggggy..g",
            "apphhppy..g",
            ".phhhprygg.",
            ".rppprr....",
            "..rrrr.....",
            "...........",
            "ggggggggg.."
        };
        internal static readonly string[] Camera = {
            "........#########.........",
            "...####.#wwwwwwa#..####...",
            "..#gggy#awaaaaccm##hhhhr#.",
            ".########################.",
            "#wwwwwwwwwwwwwwwwwwwwwwaw#",
            "#ahhhhaaaa#######aa#####a#",
            "#arrrraaa#wwwwwwa#a#ggg#a#",
            "#aaaaaaa#wacccccca#####aa#",
            "#mmmmmm#wc#######cm#mmmmc#",
            "#pppppp#w#bbwwwvb#c#pppph#",
            "#hhhhph#a#bww##pb#c#hhhhr#",
            "#hhhhph#a#vw###pb#c#hrhrr#",
            "#rrrhhp#a#b###mvv#c#rrrvr#",
            "#rrrhhp#c#vbmmmvv#m#rrrvr#",
            "#vvvrrv#mc#######cm#vvvvv#",
            "#bbbbbbb#mccaaaccm#bbbbbb#",
            "#vvvvvvvv#mmmmmmm#vvvvvvv#",
            ".#########v#####v########.",
            "..######################.."
        };
        private static Color Pixel(char c)
        {
            switch(c)
            {
                case 'w': return Coast.Light;
                case 'a': return Coast.C(0xB1FFF5);
                case 'c': return Coast.Mint;
                case 'm': return Coast.C(0x27A3BF);
                case 'b': return Coast.C(0x323379);
                case 'v': return Coast.C(0x633791);
                case 'p': return Coast.C(0xFFB2DB);
                case 'h': return Coast.Pink;
                case 'r': return Coast.C(0xD63383);
                case 'R': return Coast.C(0xC92A45);
                case 'F': return Coast.C(0xFF6253);
                case 'g': return Coast.C(0xFFE89F);
                case 'y': return Coast.Peach;
                default: return Coast.Ink;
            }
        }

        internal static void Stamp(Graphics g,string[] art,int x,int y,int scale)
        {
            var state=g.Save();
            g.SmoothingMode=SmoothingMode.None;
            g.PixelOffsetMode=PixelOffsetMode.None;
            using (var brush=new SolidBrush(Coast.Ink))
            {
                foreach (string row in art)
                {
                    for(int i=0;i<row.Length;)
                    {
                        int start=i;
                        char color=row[i++];
                        while(i<row.Length && row[i]==color) i++;
                        if (color=='.') continue;
                        brush.Color=Pixel(color);
                        g.FillRectangle(brush,x+start*scale,y,(i-start)*scale,scale);
                    }
                    y+=scale;
                }
            }
            g.Restore(state);
        }

        private static void Sparkle(Graphics g,int x,int y,int n,Color glow)
        {
            using(var b=new SolidBrush(glow))
            {
                g.FillRectangle(b,x-n,y-n*3,2*n,6*n);
                g.FillRectangle(b,x-n*3,y-n,6*n,2*n);
                g.FillRectangle(b,x-n*2,y-n*2,4*n,4*n);
                b.Color=Coast.Light;
                g.FillRectangle(b,x-n,y-n,2*n,2*n);
            }
        }

        internal static void Photo(Graphics g,int mid,int height,bool hot)
        {
            int horizon=77;
            using(var glow=new LinearGradientBrush(new Point(0,8),new Point(0,horizon),
                Coast.C(0xFFCA80),Coast.C(0xF0439D)))
            using (var disk=new GraphicsPath())
            {
                var sky=g.Save();
                disk.AddEllipse(mid-52,15,104,104);
                g.SetClip(disk,CombineMode.Intersect);
                g.FillRectangle(glow,0,14,mid*2,25);
                for(int y=40;y<horizon;y+=8)
                    g.FillRectangle(glow,0,y,mid*2,7-(y-40)/10);
                g.Restore(sky);
            }
            using (var grid=new Pen(Color.FromArgb(hot ? 98 : 70,117,138,255)))
            {
                for(int i=-7;i<=7;i++)
                    g.DrawLine(grid,mid+9*i,horizon,mid+67*i,height);
                for(int i=0;i<9;i++) g.DrawLine(grid,0,horizon+i*i*2,mid*2+2,horizon+i*i*2);
            }
            using(var shade=new LinearGradientBrush(new Point(0,horizon),new Point(0,height+1),
                Color.FromArgb(0,Coast.Ink),Coast.C(0x17192D)))
            {
                shade.InterpolationColors=new ColorBlend {
                    Colors=new[]{Color.FromArgb(0,Coast.Ink),Color.FromArgb(206,Coast.C(0x191B33)),Coast.C(0x17192D)},
                    Positions=new float[]{0,.38f,1} };
                g.FillRectangle(shade,0,horizon,mid*2+2,height-horizon);
            }
            int lift=hot ? 3 : 0;
            Stamp(g,Camera,mid-39,38-lift,3);
            Sparkle(g,mid-57,36,2,Coast.Mint);
            Sparkle(g,mid+63,56,hot ? 3 : 2,Coast.Pink);
            Sparkle(g,mid-70,60,1,Coast.Peach);
            if(hot) Sparkle(g,mid+31,46-lift,3,Coast.C(0xFFECCA));
            Coast.Label(g,"+  Add photo",mid,112,15,Coast.Light,"Segoe UI Semibold",true);
            Coast.Label(g,"Your screenshot",mid,136,12,Coast.Soft,"Segoe UI",true);
        }
    }
}
