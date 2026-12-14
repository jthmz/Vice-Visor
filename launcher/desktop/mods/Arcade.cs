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

    // A two-pixel grid keeps the roof lines, palms and water perfectly crisp.
    internal static class LifePostcard
    {
        private static readonly int[] Dusk={
            0x453386,0x593D96,0x754197,0x984898,0xB94D95,0xD55490,
            0xEF608B,0xFF7685,0xFF8B80,0xFFA37D,0xFFB67C,0xFFC781
        };
        private static readonly int[] BlueHour={
            0x141946,0x1F2258,0x282767,0x36317D,0x47368B,0x5E3E98,
            0x754499,0x994998,0xBB4F98,0xDA5894,0xEB6887,0xFF8D85
        };
        private static readonly string[] Fronds={
            "....###...........##.......",
            ".......###......##...###...",
            ".....#...##..#.##..##......",
            "........#.##.###.###.......",
            "....########.######..###...",
            "..###.#..#########.###..##.",
            ".##..#..###########..#....#",
            "#.....###.####.#.####......",
            "....###..##.#..##.#.###....",
            "...##.#.##..#...##..#.##...",
            "..#..#..##...#..##...#..#..",
            ".....#.#.#...#...##.....#..",
            ".......#.........#.#.......",
            "......#...........#........"
        };
        private static readonly string[] Coupe={
            "..........pppppppppp..........",
            "........ph#waamm#mm#h.........",
            "......phh#aammbb#bmm#hp.......",
            "..ppppph##########hhhhhpppp...",
            ".hhhhhhhhhhhhhpppppppppppppp..",
            ".rFFh###hhhhrrrhhhhhh###hgggw.",
            "#rrr#bbb#rrrrrrrrrrr#bbb#yyyh#",
            ".###bawa############bawa######",
            "....#bbb#...........#bbb#.....",
            ".....###.............###......"
        };

        internal static void Draw(Graphics g,int x,int y,bool evening)
        {
            var state=g.Save();
            try
            {
                g.TranslateTransform(x,y);
                g.SetClip(new Rectangle(0,0,178,188),CombineMode.Intersect);
                g.SmoothingMode=SmoothingMode.None;
                g.PixelOffsetMode=PixelOffsetMode.None;
                using(var brush=new SolidBrush(Coast.Ink))
                {
                    System.Action<int,int,int,int,int> r=delegate(int u,int v,int w,int h,int color) {
                        brush.Color=Coast.C(color);
                        g.FillRectangle(brush,2*u,2*v,2*w,2*h);
                    };
                    int ink=0x101029,shade=evening ? 0x373379 : 0x643B84;
                    int light=evening ? 0xFFCF71 : 0xFFF5CA, aqua=0x6FFFF0;
                    int wall=evening ? 0xAC82C9 : 0xFFB6AA, trim=evening ? 0xFF94C2 : 0xFFE5BB;
                    var sky=evening ? BlueHour : Dusk;
                    for(int i=0;i<sky.Length;i++) r(0,3*i,89,3,sky[i]);
                    r(0,36,89,34,sky[11]);
                    for(int i=0;i<(evening ? 41 : 13);i++)
                        r((i*37+7)%89,(i*i*7+i*13+3)%22,1,1,i%3==0 ? 0xFFF9E2 : 0xFFABCB);
                    foreach(int u in new[]{24,65}) {
                        int v=u==24 ? 9 : 5;
                        r(u-1,v,3,1,trim); r(u,v-1,1,3,0xFFFFED);
                    }
                    // A striped sun drops behind the roof at blue hour.
                    for(int i=-12;i<=12;i++) {
                        if(i==3 || i==7 || i>=10) continue;
                        int radius=(int)System.Math.Sqrt(153-i*i);
                        r(47-radius,(evening ? 27 : 20)+i,2*radius+1,1,
                            i<-3 ? (evening ? 0xFFB591 : 0xFFF3B6) : i<4 ? 0xFFD47D : 0xFFA377);
                    }
                    r(4,18,22,1,0xFF92AA); r(17,17,11,1,0xFF92AA);
                    r(56,23,18,1,0xFFB698); r(63,22,14,1,0xFFB698);
                    for(int i=0;i<18;i++) {
                        int u=i*5, v=30+(i*17)%11;
                        r(u,v,5,51-v,shade);
                        r(u+1,v-1,2,1,shade);
                        for(int j=0;j<3;j++) r(u+1+j%2*2,v+2+3*j,1,1,trim);
                    }
                    r(0,44,89,26,0x272052);
                    for(int i=0;i<35;i++) {
                        r(8+i*i/160,25+i,2,1,ink);
                        r(74+(i*4)/15,14+i,2,1,ink);
                    }
                    Arcade.Stamp(g,Fronds,-10,38,2);
                    Arcade.Stamp(g,Fronds,122,16,2);

                    // Cantilevered stucco, shaded return wall and upper terrace.
                    r(12,46,68,19,ink); r(14,47,63,16,wall); r(69,47,10,16,shade);
                    r(20,30,45,17,ink); r(21,31,35,15,wall); r(56,31,8,15,shade);
                    r(17,29,50,4,ink); r(17,29,50,1,trim); r(18,30,48,1,wall);
                    r(22,33,34,1,0xE56883); r(59,33,2,13,0x382059);
                    r(10,46,73,4,ink); r(10,45,73,2,trim); r(10,47,73,1,0xF95D99);
                    r(14,50,55,1,0xDE5D86);
                    for(int i=0;i<2;i++) {
                        int u=i==0 ? 24 : 18,v=i==0 ? 35 : 52,n=i==0 ? 5 : 8;
                        r(u-1,v-1,6*n+1,12,ink);
                        for(int j=0;j<n;j++) {
                            int a=u+6*j;
                            bool warm=(j+2*i)%4<2;
                            r(a,v,5,10,warm ? 0xFF865E : 0x3B5597);
                            r(a,v,5,6,warm ? light : 0x5499BD);
                            r(a,v,1,10,warm ? 0xFFEA9C : aqua);
                            r(a+3,v+1,1,8,warm ? 0xFFB26C : 0x6084BE);
                            r(a,v+8,2+j%3,2,shade);
                        }
                    }
                    r(20,41,46,1,ink);
                    for(int i=20;i<66;i+=4) r(i,42,1,3,ink);
                    r(41,51,10,12,ink); r(42,52,8,11,0x85365D);
                    r(43,52,5,10,0xC45967); r(47,56,1,3,light);
                    r(44,50,4,1,light); r(72,52,3,7,ink); r(73,53,1,5,aqua);
                    for(int i=0;i<3;i++) {
                        r(37-i*3,63+i*2,18+i*6,2,shade);
                        r(37-i*3,63+i*2,18+i*6,1,trim);
                    }
                    for(int i=0;i<11;i++) {
                        int u=66+2*i,v=58+(i*9)%5;
                        r(u,v,4,66-v,0x173550); r(u,v,3,2,0x117E88);
                        r(u,v,2,1,0x4AD7AF);
                    }
                    r(0,69,89,2,trim); r(0,71,89,2,ink);
                    r(2,68,34,1,0x14112A);
                    Arcade.Stamp(g,Coupe,8,118,2);

                    // Pool lights stretch into broken reflections under the glass.
                    r(0,73,89,21,evening ? 0x163C76 : 0x146E94);
                    r(0,73,89,1,aqua);
                    r(0,78,89,5,evening ? 0x195688 : 0x1598A7);
                    r(0,83,89,11,evening ? 0x156A91 : 0x17B1B6);
                    for(int i=0;i<104;i++) {
                        int u=(i*37+9)%89,v=75+(i*29)%19;
                        r(u,v,1+(i*17)%6,1,i%4==0 ? aqua : i%3==0 ? 0x297496 : 0x25CBC7);
                    }
                    for(int i=0;i<12;i++) {
                        int drift=i*7%5;
                        r(30+drift,74+i,6-i/3,1,i%2==0 ? trim : 0xEC74A4);
                        r(42+drift,74+i,7-i/2,1,i%2==0 ? light : 0xFA819F);
                        r(57-drift,74+i,4-i/4,1,i%3==0 ? 0xFFE6A0 : 0x86ECE7);
                    }
                    for(int i=0;i<20;i++) {
                        r(0,74+i,6+i,1,ink); r(5+i,74+i,2,1,wall);
                        r(84-i,74+i,22,1,ink); r(83-i,74+i,2,1,trim);
                    }
                    Arcade.Stamp(g,Fronds,-1,163,2);
                    Arcade.Stamp(g,Fronds,126,158,2);
                }
            }
            finally { g.Restore(state); }
        }
    }
}
