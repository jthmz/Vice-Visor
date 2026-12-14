using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // Shared pixel palette, native button focus and one illustration per destination.
    internal static class Deck
    {
        internal static readonly string[] Chip={
            "...a.a.a.a...",".#acccccccm#.","..c#######m..","aac#aawwa#mmm",
            "..c#wwaac#m..","aac#waacm#mmm","..c#cacmm#m..","aac#cmmm#mmmm",
            "..c#######m..",".#mmmmmmmmb#.","...m.m.m.m..."
        };
        internal static readonly string[] Download={
            ".....wwa.....",".....aac.....",".....aac.....",".....acc.....",
            "..aaaccccmc..","...accccmm...","....accmm....",".....cmm.....",
            "pp....m....pp","ph.........ph","phhhhhhhhhhhh",".rrrrrrrrrrr."
        };
        internal static readonly string[] Folder={
            ".####........","#gggg#######.","#gyyyyyyyyyy#","#y###########",
            "#y#wwwwwwwww#","#ygggggggggg#","#ggggggggggy#","#gyyyyyyyyyy#",
            "#yyyyyyyyyyy#",".###########."
        };
        internal static readonly string[] Meter={
            "..........aa.",".....w....ac.","....gag...cc.","....gag...cc.",
            "....yyy...cm.",".pp.yyy.aaam.",".hh.yyy.accm.",".hr.ryy.cccm.",
            ".rr.rrr.mmmm.",".............","mmmmmmmmmmmmm"
        };
        internal static readonly string[] Mods={
            "...........###...........",
            ".......####waa####.......",
            "....###wwwwwaccccc###....",
            ".###wwwwwaccaaacccmmm###.",
            "#wwwwwacaa######accmmmmc#",
            "#aawwac###phhhhh###cmmmb#",
            "#a#cccaaa###ph###cccaaa##",
            "#ac###cccaaa##cccaaa###m#",
            "#acccc###caaacaaa###ccmm#",
            "#aacccccc###ac###cccmmmb#",
            "#accccccccc#c#cmmmmmmmmb#",
            "#accccccccc#c#mmmmmmmmmb#",
            "#acccaaaccc#c#mmmmmmmmmb#",
            "#acccaaaccc#c#mmmmmmmmmb#",
            "#accccccccc#c#mmmmmmmmmb#",
            ".##mmcccccc#c#mmmmmmmm##.",
            "...###mmccc#c#mmmmmm##...",
            "......###mm#c#mmm###.....",
            ".........###c####........",
            "............#............"
        };
        internal static readonly string[] House={
            "....g......pppp..........",
            "...ggg...pppppppp........",
            "....g...ppggggggpp.......",
            ".......ppgyyyyyygpp......",
            "......phyyyyyyyyyyhp.....",
            "......hhhhhhhhhhhhhh.....",
            "..........#####..........",
            ".....hh.##wwwpp##hh......",
            ".......#wwwp#hppp#.......",
            ".....##wwp#hhh#hph##.....",
            "....#wwp#hhhhhhh#hhp#....",
            "..##wp#hrrrvvvrrrh#hh##..",
            ".#wp#hrrrvv###vvrrrh#hh#.",
            ".###hrrrv#gyyyg#vrrrh###.",
            "...#rvvvv#yy#yy#vvvvv#...",
            "...#v###v#yy#yy#v###v#...",
            "...#v#ac#v####v#ggg#v#...",
            "...#v#cm#v#cm#v#yyy#v#...",
            "...#v###v#cmg#v#yyy#v#...",
            "...#bbbbbb#mmm#bbbbbb#...",
            ".###mmmmmaaaaaaammmmm###.",
            ".accccccccccccccccccccc.."
        };
        internal static readonly string[] Car={
            ".........#########..........",
            ".......##wgggggggy##........",
            "......#ggaaaac#accyy#.......",
            "####.#ggacmmbb#cmmbyy#......",
            ".##.#wwcmmmbbb#mbbbbyy####..",
            ".##ggggggggggggggggggggggg#.",
            "#hhyyyyyyyyyyyyyyyyywwwwwwg#",
            "#rrry#####yy###yyyyy#####yg#",
            "#yyy#bbbbb#yyyyyyyy#bbbbb#y#",
            "#ryy#baawb#yyyyyyyy#baawb#r#",
            "#rrr#bwmwb#hhhhhhhh#bwmwb#r#",
            ".####bbwwb##########bbwwb##.",
            "....#bbbbb#........#bbbbb#..",
            ".....#####..........#####..."
        };
        internal static readonly string[] Pad={
            "....#######........#######....",
            "...#mmmmmmm########mmmmmmm#...",
            "..#wwwwwwwwwwwwwwwwwwwwwwww#..",
            "..#waaaaaaaaaaaaaaaaaaaaaac#..",
            ".#waaa##aaaaaa##aaaaayyaaacm#.",
            ".#waa####aaaa#cc#aaaaFFaaacm#.",
            ".#wa######aaa#mm#aa##aahhacm#.",
            "#waa######aaaaaaaaavvaahhaccm#",
            "#waa##bb##a######aaaaccaaaccm#",
            "#waaabbbbaa#mm#mm#aaammaaaccm#",
            "#waaccccaaa######aaccccccccm#.",
            "#waaccc####cccccccc####ccccm#.",
            "#waccc#vvbb#cccccc#vvbb#cccm#.",
            "#waccm#vbbb#mmmmmm#vbbb#cccm#.",
            "#waccm#bbbb########bbbb#cccm#.",
            "#wccmm#####........#####cccm#.",
            "#accmm#................#ccmm#.",
            ".#cmm#..................#mm#..",
            "..###....................##..."
        };
        internal static Color Mix(Color tint,int strength)
        {
            var ink=Coast.Ink;
            return Color.FromArgb(ink.R+(tint.R-ink.R)*strength/100,
                ink.G+(tint.G-ink.G)*strength/100,ink.B+(tint.B-ink.B)*strength/100);
        }

        internal static void Surface(Graphics g,int w,int h,Color accent,bool hot)
        {
            using(var shape=Coast.Box(1,1,w-2,h-2,15))
            using(var brush=new LinearGradientBrush(new Point(0,0),new Point(w,h),
                Mix(accent,hot?32:19),Coast.Card))
            using(var grid=new Pen(Color.FromArgb(hot?42:22,accent)))
            using(var edge=new Pen(hot?accent:Mix(accent,32),1.2f))
            {
                var state=g.Save();
                g.SetClip(shape);
                g.FillRectangle(brush,0,0,w,h);
                for(int i=-4;i<=4;i++) g.DrawLine(grid,50+10*i,78,50+27*i,h);
                foreach(int y in new[]{78,83,91,103,117}) g.DrawLine(grid,0,y,156,y);
                g.Restore(state);
                g.DrawPath(edge,shape);
            }
            int x=w-(hot?23:26);
            using(var p=new Pen(accent,1.7f))
            {
                g.DrawLine(p,x,25,x+9,16);
                g.DrawLines(p,new[]{new Point(x,16),new Point(x+9,16),new Point(x+9,25)});
            }
        }
    }

    // Local reference only. The runner owns the garage and Vice Life save.
    internal sealed class Handbook : Form
    {
        private readonly Tile garage,controller,life;
        private readonly Tile[] tours=new Tile[5];
        private bool shortcuts,showLife;
        private Bitmap coast;
        private int lineup;
        // Keep names and order together with garage/midnight.rs SHOWS.
        private static readonly string[,] Shows={
            {"Neon coast","Violet Hour","Fire Escape","Blue Note"},
            {"Ocean Drive","Radio Crush","Cafe Racer","Palm Reader"},
            {"Burnout club","Night Ferry","Sun King","High Voltage"},
            {"The night shift","Pink Noise","Ice Machine","Biscayne Blue"},
            {"Supermoto club","Manchez","Blue Note","Sanchez"}
        };
        private static readonly string[,] Models={
            {"Itali RSX","Dominator GT","FCR 1000"},
            {"Cheetah (1995)","Mamba GT (1964)","Windsor Drop"},
            {"Gauntlet Hellfire","Coquette D10","Sultan"},
            {"Nightblade","Thrax","Comet S2"},
            {"Supermoto","FCR 1000","Supermoto"}
        };
        // One-based paint numbers, primary followed by accent. The game
        // controls which panels actually use the second color.
        private static readonly int[,] Finishes={
            {78,28,53},{86,23,41},{57,35,47},{85,16,61},{53,53,61}
        };
        private static readonly int[] Paints={
            0,0xB9C7D7,0x8C3621,0xFFC52A,0x8FD573,0x24355F,0x188CFF,0x9B4BF0,0xB31B37,0x163E94
        };
        private static readonly string[,] KeysGuide={
            {"Hold to open, tap to close","Menu","Options"},
            {"Hold in game for first person","View","Create / Share"},
            {"Live stats in Vice Visor","View","Create / Share"},
            {"Choose a row or adjust a value","D-pad or left stick","D-pad or left stick"},
            {"Switch tabs","LB / RB","L1 / R1"},
            {"Confirm / cancel","A / B","Cross / Circle"},
            {"Spawn / pin","X / Y","Square / Triangle"},
            {"Garage / edit a vehicle","LT / RT","L2 / R2"},
            {"First-person FOV / RAM Assist","Click LS / RS","L3 / R3"}
        };

        internal Handbook(bool pad)
        {
            ClientSize=new Size(800,522);
            AutoScaleMode=AutoScaleMode.None;
            BackColor=Coast.Ink;
            DoubleBuffered=true;
            ShowInTaskbar=false;
            FormBorderStyle=FormBorderStyle.FixedDialog;
            StartPosition=FormStartPosition.CenterParent;
            MinimizeBox=MaximizeBox=false;
            Text="Vice Visor";
            garage=Button("Dream Garage",24,20,166,Style.Option,delegate { Page(false); });
            controller=Button("Controller",200,20,146,Style.Option,delegate { Page(true); });
            life=Button("Vice Life",356,20,136,Style.Option,LifePage);
            CancelButton=Button("Close",679,20,97,Style.Quiet,Close);
            for(int i=0;i<tours.Length;i++)
            {
                int row=i;
                tours[i]=Button(Shows[i,0],24+152*i,149,144,Style.Option,delegate { SelectTour(row); });
            }
            SelectTour(0);
            Page(pad);
        }
        private Tile Button(string name,int x,int y,int width,Style style,Action click)
        {
            var b=new Tile(name,x,y,width,40,style,click) { BackColor=Coast.Ink };
            Controls.Add(b);
            return b;
        }
        private void Mark(Tile b,bool selected)
        {
            b.Selected=selected;
            b.AccessibleName=b.Text+(selected ? ", selected" : "");
            b.Invalidate();
        }
        private void SelectTour(int row)
        {
            lineup=row;
            for(int i=0;i<tours.Length;i++) Mark(tours[i],i==lineup);
            Invalidate();
        }
        internal void Page(bool pad) { SelectPage(pad,false); }
        internal void LifePage() { SelectPage(false,true); }
        private void SelectPage(bool pad,bool guide)
        {
            shortcuts=pad;
            showLife=guide;
            Mark(garage,!pad && !guide);
            Mark(controller,pad);
            Mark(life,guide);
            foreach(Tile b in tours) b.Visible=!pad && !guide;
            AccessibleDescription=guide ? "In story mode press F10 and choose Life between Player and Favorites. "+
                "Choose a nickname, portrait colors and career. Start a shift, travel and check back in for pay. "+
                "Stand on foot at your chosen address to buy a home. Buying a home does not unlock interiors. "+
                "Eat, rest and socialize. Vice Life uses a separate save and wallet." :
                pad ? "Xbox and PlayStation controls" : "Preview the five Dream Garage lineups without editing saved bays";
            Invalidate();
        }

        private void DrawLife(Graphics g)
        {
            if(coast==null) coast=Coast.Panorama(false);
            using(var frame=Coast.Box(24,78,752,142,15))
            {
                var saved=g.Save();
                g.SetClip(frame,CombineMode.Intersect);
                g.InterpolationMode=InterpolationMode.HighQualityBicubic;
                g.DrawImage(coast,24,78,752,142);
                g.Restore(saved);
            }
            Coast.Label(g,"S T O R Y   M O D E",47,96,14,Coast.Mint,"Consolas");
            Coast.Label(g,"VICE",46,111,52,Coast.Light,"Impact");
            Coast.Label(g,"LIFE",149,111,52,Coast.Pink,"Impact");
            Coast.Panel(g,47,177,100,28,7,Coast.Mint,Coast.Mint);
            Coast.Label(g,"F10 → Life",97,181,15,Coast.Ink,"Segoe UI Semibold",true);
            Coast.Label(g,"Between Player and Favorites",160,181,15,Coast.Light);

            LifeStep(g,24,Coast.Mint,1,"Make your mark",
                "Pick a nickname and portrait","colors. Choose a career for","your first shift.");
            LifeStep(g,278,Coast.Peach,2,"Earn your first pay",
                "Start a shift. Travel the listed","distance in the city, then check","back in to collect your pay.");
            LifeStep(g,532,Coast.Pink,3,"Pick your address",
                "Walk to a spot you love and","buy a home there. This won’t","unlock new interiors.");
            Arcade.Stamp(g,Arcade.Heart,29,456,2);
            Coast.Label(g,"Keep up your energy, eat and make time for friends.",62,451,16,Coast.Light);
            Arcade.Stamp(g,Arcade.Cartridge,25,484,2);
            Coast.Label(g,"Vice Life uses its own save and wallet. Your story money stays separate.",62,483,15,Coast.Soft,"Segoe UI");
        }

        private static void LifeStep(Graphics g,int x,Color tint,int number,string title,string a,string b,string c)
        {
            Coast.Panel(g,x,235,244,195,14,Deck.Mix(tint,9),Deck.Mix(tint,32));
            Coast.Label(g,"0"+number,x+18,252,16,tint,"Consolas");
            if(number==1) Mascot.Draw(g,x+89,244,66,1);
            else if(number==2) Arcade.Stamp(g,Deck.Car,x+80,258,3);
            else Arcade.Stamp(g,Deck.House,x+85,244,3);
            Coast.Label(g,title,x+17,314,20,tint);
            Coast.Label(g,a,x+17,349,15,Coast.Light,"Segoe UI");
            Coast.Label(g,b,x+17,371,15,Coast.Light,"Segoe UI");
            Coast.Label(g,c,x+17,393,15,Coast.Light,"Segoe UI");
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing && coast!=null) coast.Dispose();
            base.Dispose(disposing);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            Coast.Prep(g);
            if(showLife) { DrawLife(g); return; }
            Arcade.Stamp(g,shortcuts ? Deck.Pad : Deck.Car,25,shortcuts ? 83:89,2);
            if(shortcuts)
            {
                Coast.Label(g,"Controller shortcuts",105,74,23,Coast.Light);
                Coast.Label(g,"Hold for 0.6 seconds. A shorter tap reaches the game on release.",105,108,15,Coast.Soft);
                Coast.Label(g,"ACTION",40,151,14,Coast.Soft,"Consolas");
                Coast.Label(g,"XBOX",374,151,14,Coast.Mint,"Consolas");
                Coast.Label(g,"PLAYSTATION",577,151,14,Coast.Pink,"Consolas");
                for(int i=0;i<KeysGuide.GetLength(0);i++)
                {
                    int y=178+32*i;
                    if(i%2==0) Coast.Panel(g,24,y,752,32,7,Coast.Card,Coast.Card);
                    Coast.Label(g,KeysGuide[i,0],40,y+5,15,Coast.Light);
                    Coast.Label(g,KeysGuide[i,1],374,y+5,15,Coast.Mint);
                    Coast.Label(g,KeysGuide[i,2],577,y+5,15,Coast.Pink);
                }
                Coast.Label(g,"FOV     Left / Right to preview     ·     Down to reset     ·     A / Cross to save     ·     B / Circle to cancel",
                    32,481,14,Coast.Soft);
                return;
            }
            Coast.Label(g,"Dream Garage",105,74,23,Coast.Light);
            Coast.Label(g,"Explore a lineup here. Your saved bays only change when you confirm in F10.",105,108,15,Coast.Soft);
            for(int i=0;i<3;i++)
            {
                int x=24+i*254;
                Color tint=i==0?Coast.Mint:i==1?Coast.Pink:Coast.Peach;
                Coast.Panel(g,x,210,244,119,12,Deck.Mix(tint,10),Deck.Mix(tint,30));
                Coast.Label(g,new[]{"LEFT","CENTER","RIGHT"}[i],x+18,226,14,tint,"Consolas");
                Coast.Label(g,Shows[lineup,i+1],x+18,250,21,Coast.Light);
                Coast.Label(g,Models[lineup,i],x+18,284,15,Coast.Soft);
                int mix=Finishes[lineup,i];
                Coast.Panel(g,x+176,227,22,14,4,Coast.C(Paints[mix/10]),Coast.Soft);
                Coast.Panel(g,x+203,227,22,14,4,Coast.C(Paints[mix%10]),Coast.Soft);
            }
            string[] steps={
                "Open F10 and press G for Garage. On a controller use LT or L2.",
                "Open Dream Garage, select Choose lineup and confirm "+Shows[lineup,0]+".",
                "Stand on foot facing a flat, empty lot at least 16 m wide.",
                "Select Open showroom and confirm. Stay still until all three rides arrive."
            };
            for(int i=0;i<steps.Length;i++)
            {
                Coast.Label(g,"0"+(i+1),29,355+36*i,16,Coast.Peach,"Consolas");
                Coast.Label(g,steps[i],68,353+36*i,16,Coast.Light);
            }
        }
    }

    // Match settings/file.rs. Values are global, the last valid value wins,
    // and new entries go after the last setting under [picture]. Keep every
    // other byte, including comments, whitespace, BOM and mixed line endings.
    internal sealed class DualProfile
    {
        private static readonly UTF8Encoding Utf8=new UTF8Encoding(false,true);
        private const int Limit=1048576;
        internal const string LaunchLock=@"Local\ViceVisor.OfflineLaunch";
        internal readonly string Text,Mode;
        private readonly string path;
        private readonly int start=-1,end,insert=-1;

        internal static DualProfile Read(string path)
        {
            SourceBuild.CheckPath(path);
            if(!File.Exists(path))
                throw new IOException("Start VODKA once and quit to create your settings. Then open Dual GPU again.");
            using(var file=File.OpenRead(path))
            using(var reader=new BinaryReader(file))
            {
                if(file.Length==0 || file.Length>Limit) throw new InvalidDataException("Check the size of settings.ini.");
                string text=Utf8.GetString(reader.ReadBytes((int)file.Length));
                if(String.IsNullOrWhiteSpace(text.TrimStart('\uFEFF')) || text.Contains("\0") ||
                    text.Replace("\r\n","").Contains("\r"))
                    throw new InvalidDataException("Check the contents of settings.ini. No changes were made.");
                return new DualProfile(path,text);
            }
        }

        private DualProfile(string file,string text)
        {
            path=file;
            Text=text;
            Mode="Off";
            bool picture=false;
            int offset=text[0]=='\uFEFF' ? 1 : 0;
            foreach(var line in text.Substring(offset).Split('\n'))
            {
                int next=Math.Min(text.Length,offset+line.Length+1);
                string trimmed=line.Trim();
                if(trimmed.StartsWith("[",StringComparison.Ordinal))
                {
                    picture=insert<0 && trimmed=="[picture]";
                    if(picture) insert=next;
                }
                else if(trimmed.Length!=0 && trimmed[0]!=';' && trimmed[0]!='#' && line.Contains("="))
                {
                    if(picture) insert=next;
                    int eq=line.IndexOf('=');
                    if(line.Substring(0,eq).Trim()=="dual_gpu")
                    {
                        int a=eq+1,b=line.IndexOfAny(new[]{';','#'},a);
                        if(b<0) b=line.TrimEnd('\r').Length;
                        while(a<b && Char.IsWhiteSpace(line[a])) a++;
                        while(b>a && Char.IsWhiteSpace(line[b-1])) b--;
                        start=offset+a;
                        end=offset+b;
                        string value=line.Substring(a,b-a).ToLowerInvariant();
                        if(value=="default" || value=="off") Mode="Off";
                        else if(value=="test") Mode="Test";
                        else if(value=="auto") Mode="Auto";
                        else
                        {
                            double n;
                            if(Double.TryParse(value,System.Globalization.NumberStyles.Float,
                                System.Globalization.CultureInfo.InvariantCulture,out n))
                            {
                                if(Math.Abs(n)<0.0001) Mode="Off";
                                else if(Math.Abs(n-1)<0.0001) Mode="Test";
                                else if(Math.Abs(n-2)<0.0001) Mode="Auto";
                            }
                        }
                    }
                }
                offset=next;
            }
        }

        private string Render(string value)
        {
            if(start>=0) return Text.Substring(0,start)+value+Text.Substring(end);
            string newline=Text.Contains("\r\n") ? "\r\n" : "\n";
            int at=insert<0 ? Text.Length : insert;
            bool terminated=Text[at-1]=='\n';
            return Text.Insert(at,(terminated ? "" : newline)+(insert<0 ? "[picture]"+newline : "")+
                "dual_gpu = "+value+(terminated ? newline : ""));
        }

        internal void Save(string mode,Func<bool> playing,string mutex)
        {
            if(mode!="Off" && mode!="Test" && mode!="Auto") throw new InvalidDataException("Unknown Dual GPU mode.");
            if(mode==Mode) return;
            bool acquired;
            using(var guard=new Mutex(true,mutex,out acquired))
            {
                if(!acquired) throw new IOException("Wait for the game or another installation to finish.");
                string temp=path+"."+Guid.NewGuid().ToString("N")+".new";
                try
                {
                    if(playing()) throw new IOException("VODKA is running. Use F10 → R → ↓ in game.");
                    var latest=Read(path);
                    if(latest.Mode!=Mode) throw new IOException("Dual GPU changed. Reopen this panel to see the current mode.");
                    byte[] data=Utf8.GetBytes(latest.Render(mode.ToLowerInvariant()));
                    if(data.Length>Limit) throw new IOException("settings.ini would exceed 1 MiB.");
                    using(var output=new FileStream(temp,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                    {
                        output.Write(data,0,data.Length);
                        output.Flush(true);
                    }
                    if(playing() || Read(path).Text!=latest.Text)
                        throw new IOException("The game started or settings changed. Reopen Dual GPU and try again.");
                    File.Replace(temp,path,null);
                }
                finally
                {
                    guard.ReleaseMutex();
                    if(File.Exists(temp)) File.Delete(temp);
                }
            }
        }
    }

    internal sealed class DualPicker : Form
    {
        private readonly Bitmap sky=Coast.Panorama(false);
        private readonly Tile[] modes=new Tile[3];
        private readonly Tile save;
        private readonly Label note;
        private readonly DualProfile profile;
        private readonly string[] meaning={
            "Keep texture work on the normal path. The second card stays idle.",
            "Compare CPU and GPU times in F9. Keep using the CPU’s result.",
            "Use the second card only when it gives the same result faster."
        };
        private string selection;

        internal DualPicker(string path,Func<bool> playing,string mutex=DualProfile.LaunchLock)
        {
            Text="Vice Visor   /   Dual GPU";
            AutoScaleMode=AutoScaleMode.None;
            ClientSize=new Size(552,370);
            FormBorderStyle=FormBorderStyle.None;
            StartPosition=FormStartPosition.CenterParent;
            BackColor=Coast.Card;
            ShowInTaskbar=false;
            DoubleBuffered=true;
            using(var frame=Coast.Box(0,0,Width,Height,16)) Region=new Region(frame);
            note=new Label { Bounds=new Rectangle(28,196,496,49),UseMnemonic=false,
                Font=new Font("Segoe UI",15,GraphicsUnit.Pixel),ForeColor=Coast.Light };
            Controls.Add(note);
            int slot=0;
            foreach(string value in new[]{"Off","Test","Auto"})
            {
                int i=slot++;
                modes[i]=new Tile(value,28+i*169,134,158,45,Style.Option,delegate { Choose(i); })
                    { BackColor=Coast.Card,TabIndex=i+1,AccessibleDescription=meaning[i] };
                Controls.Add(modes[i]);
            }
            var cancel=new Tile("Cancel",224,303,114,44,Style.Normal,delegate { })
                { BackColor=Coast.Card,DialogResult=DialogResult.Cancel,TabIndex=0 };
            save=new Tile("Save mode",350,303,174,44,Style.Accent,delegate {
                try { profile.Save(selection,playing,mutex); DialogResult=DialogResult.OK; }
                catch(Exception e) { Block(e.Message); }
            }) { BackColor=Coast.Card,TabIndex=4 };
            Controls.Add(cancel);
            Controls.Add(save);
            CancelButton=AcceptButton=cancel;
            ActiveControl=cancel;
            try
            {
                if(playing()) throw new IOException("Use F10 → R → ↓ to change Dual GPU while playing.");
                profile=DualProfile.Read(path);
                for(int i=0;i<modes.Length;i++) if(modes[i].Text==profile.Mode) Choose(i);
            }
            catch(Exception e) { Block(e.Message); }
        }

        private void Block(string reason)
        {
            foreach(var mode in modes) mode.Enabled=false;
            save.Enabled=false;
            note.ForeColor=Coast.Peach;
            note.Text=reason;
        }

        private void Choose(int index)
        {
            foreach(var mode in modes)
            {
                mode.Selected=mode==modes[index];
                mode.AccessibleName=mode.Text+(mode.Selected ? ", selected" : "");
                mode.Invalidate();
            }
            selection=modes[index].Text;
            note.Text=meaning[index];
            save.Text="Save "+selection;
            save.Enabled=selection!=profile.Mode;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            Coast.Prep(g);
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(sky,0,0,Width,108);
            Coast.Label(g,"V I C E   V I S O R",29,19,14,Coast.Mint,"Consolas");
            Coast.Label(g,"Dual GPU",27,39,30,Coast.Light);
            Arcade.Stamp(g,Deck.Chip,462,37,4);
            Coast.Label(g,"You can choose a mode with one GPU. Sharing work takes two supported cards.",
                30,248,13.5f,Coast.Soft,"Segoe UI");
            using(var line=new Pen(Coast.Line)) g.DrawLine(line,29,282,523,282);
            Coast.Label(g,"Works in Life preview",30,305,14,Coast.Mint);
            Coast.Label(g,"Stable 0.3.1 ignores this setting.",30,326,13,Coast.Soft,"Segoe UI");
            using(var box=Coast.Box(1,1,Width-2,Height-2,16))
            using(var pen=new Pen(Coast.C(0x4D526E),1.5f)) g.DrawPath(pen,box);
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing) sky.Dispose();
            base.Dispose(disposing);
        }
    }

    // An optional entry point. Play starts the existing no-argument launcher
    // and exits the UI. Only the original command owns updates and game logs.
    internal sealed class Home : Form
    {
        internal const int W=1040, H=672;
        private const string Support="https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6";
        private const string Guide="https://github.com/jthmz/Vice-Visor#low-fps-or-stutter-start-here";
        private const string Credits="https://github.com/jthmz/Vice-Visor#credits";
        private readonly string directory;
        private readonly Bitmap panorama=Coast.Panorama(false);
        private readonly Opening opening;
        private readonly Tile play,mods,logs,localPlay;
        private readonly Tile dualStatus;
        private readonly ToolTip hints=new ToolTip { InitialDelay=360, AutoPopDelay=10000 };
        private readonly bool fixture;
        private Status state;

        [StructLayout(LayoutKind.Sequential)]
        private struct Memory
        {
            internal uint size,load;
            internal ulong total,available,page,availablePage,virtualSize,availableVirtual,extended;
        }

        [DllImport("kernel32.dll")]
        private static extern bool GlobalMemoryStatusEx(ref Memory memory);

        internal sealed class Status
        {
            internal string Ram="Off", Dual="Off";
            internal double Total,Available;
            internal bool Playing,HasMods,HasLogs;
            internal Version Preview;
            internal static readonly string SettingsPath=Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"larp\data\7952987A\settings.ini");

            internal static bool Running()
            {
                var active=Process.GetProcessesByName("vodka");
                foreach(var proc in active) proc.Dispose();
                return active.Length!=0;
            }

            internal void ReadSettings(string path)
            {
                try
                {
                    if(!File.Exists(path)) return;
                    var profile=DualProfile.Read(path);
                    Dual=profile.Mode;
                    foreach(string line in profile.Text.TrimStart('\uFEFF').Split('\n'))
                    {
                        int i=line.IndexOf('=');
                        if(i<0) continue;
                        string key=line.Substring(0,i).Trim().ToLowerInvariant();
                        if(key!="ram_assist") continue;
                        string value=line.Substring(i+1).Split(';','#')[0].Trim();
                        if(value.Equals("default",StringComparison.OrdinalIgnoreCase)) value="off";
                        if(value.Length==0 || value.Length>16 || value.IndexOfAny(new[]{'\t','\0'})>=0)
                            value="Check F10";
                        value=char.ToUpperInvariant(value[0])+value.Substring(1);
                        Ram=value;
                    }
                }
                catch(Exception) { Ram=Dual="Unavailable"; }
            }

            internal static Status Read(string folder)
            {
                var s=new Status();
                s.HasMods=File.Exists(Path.Combine(folder,"ViceVisor-Mods.exe"));
                string local=Path.Combine(folder,"preview");
                if(File.Exists(Path.Combine(local,@"mods\ViceHook.dll")))
                    s.Preview=SourceChoice.ActiveEngine(local,Path.Combine(local,"vodka.exe"));
                s.HasLogs=Directory.Exists(Path.Combine(folder,"logs"));
                s.Playing=Running();
                var m=new Memory();
                m.size=(uint)Marshal.SizeOf(m);
                if(GlobalMemoryStatusEx(ref m))
                {
                    s.Total=m.total/1073741824.0;
                    s.Available=m.available/1073741824.0;
                }
                s.ReadSettings(SettingsPath);
                return s;
            }
        }

        internal static int ShowDashboard(string directory)
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            using(var window=new Home(directory)) Application.Run(window);
            return 0;
        }

        internal Home(string folder,Status sample=null)
        {
            directory=folder;
            fixture=sample!=null;
            state=sample??Status.Read(directory);
            Text="Vice Visor";
            Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            BackColor=Coast.Ink;
            ClientSize=new Size(W,H);
            AutoScaleMode=AutoScaleMode.None;
            DoubleBuffered=true;
            StartPosition=FormStartPosition.CenterScreen;
            FormBorderStyle=FormBorderStyle.FixedSingle;
            MaximizeBox=false;
            var area=Screen.PrimaryScreen.WorkingArea;
            if(!fixture && (area.Width<Width || area.Height<Height))
            {
                AutoScroll=true;
                AutoScrollMinSize=new Size(W,H);
                Size=new Size(Math.Min(Width+20,area.Width),Math.Min(Height+20,area.Height));
            }
            play=Add("Play Vice Visor",207,341,242,51,Style.Accent,"\uE768",delegate {
                StartApp(Application.ExecutablePath);
                Close();
            });
            AcceptButton=play;
            localPlay=Add("Play Life preview",207,404,242,42,Style.Normal,"\uE8B2",delegate {
                StartApp(Application.ExecutablePath,"--preview");
                Close();
            });
            hints.SetToolTip(localPlay,"Local test build with Vice Life. Uses your story saves. The regular Play button checks GitHub for signed updates.");
            mods=Feature("Mods Manager","Browse your mods",484,270,Deck.Mods,0x53F4D3,
                delegate { StartApp(Path.Combine(directory,"ViceVisor-Mods.exe")); });
            Feature("Vice Life","F10 → Life · Quick guide",756,270,Deck.House,0xFF79B9,delegate {
                using(var guide=new Handbook(false)) {
                    guide.LifePage();
                    guide.ShowDialog(this);
                }
            });
            Feature("Garage","Explore five lineups",484,398,Deck.Car,0xFFB877,
                delegate { using(var guide=new Handbook(false)) guide.ShowDialog(this); });
            Feature("Controller","Shortcuts and FOV",756,398,Deck.Pad,0xA6ACFF,
                delegate { using(var guide=new Handbook(true)) guide.ShowDialog(this); });
            DockItem("Runtime",207,124,Deck.Chip,Coast.Mint,"Install missing runtime files or apply the NVIDIA profile",delegate {
                using(var panel=new RuntimePanel(directory)) panel.ShowDialog(this);
            });
            DockItem("Updates",338,124,Deck.Download,Coast.Pink,"Update Vice Visor or build a test copy",delegate {
                using(var panel=new RuntimePanel(directory) { StartOnUpdates=true }) panel.ShowDialog(this);
            });
            logs=DockItem("Logs",469,93,Deck.Folder,Coast.Peach,"Show local session logs",
                delegate { Open(Path.Combine(directory,"logs")); });
            DockItem("FPS guide",569,126,Deck.Meter,Coast.Mint,"Open performance tips on GitHub",delegate { Open(Guide); });
            DockItem("Credits",702,114,Arcade.Heart,Coast.Pink,"View project credits on GitHub",delegate { Open(Credits); });
            DockItem("Buy Joe a coffee",823,193,Arcade.Cup,Coast.Peach,"Open the PayPal donation page",delegate { Open(Support); });
            Controls.Add(new Cover(directory,fixture) { Bounds=new Rectangle(42,288,146,210) });
            dualStatus=Add("Dual GPU",790,541,213,78,Style.Option,null,delegate {
                using(var picker=new DualPicker(Status.SettingsPath,Status.Running)) picker.ShowDialog(this);
                state=Status.Read(directory);
                RefreshStatus();
            });
            dualStatus.DrawArt=delegate(Graphics g,bool hot) {
                Coast.Panel(g,1,1,210,75,10,Deck.Mix(Coast.Mint,hot ? 18 : 6),hot ? Coast.Mint : Coast.Line);
                Coast.Label(g,"Dual GPU",15,9,16,Coast.Light);
                Coast.Label(g,state.Playing ? "In game" : "Change  ›",156,11,14,
                    state.Playing ? Coast.Soft : Coast.Mint,"Segoe UI Semibold",true);
                Coast.Label(g,state.Dual,15,41,18,Coast.Peach,"Consolas");
                Coast.Label(g,"F10 → R → ↓",156,43,13,Coast.Soft,"Segoe UI",true);
            };
            dualStatus.AccessibleDescription="Choose Off, Test or Auto for the next preview launch. Stable 0.3.1 ignores this setting. In the preview, press F10, R, then ↓ once.";
            hints.SetToolTip(dualStatus,dualStatus.AccessibleDescription);
            RefreshStatus();
            if(!fixture)
            {
                Activated+=delegate { state=Status.Read(directory); RefreshStatus(); };
                opening=new Opening(this,new Rectangle(602,62,432,192));
            }
        }

        private void RefreshStatus()
        {
            play.Enabled=!state.Playing;
            play.Text=state.Playing ? "Game running" : "Play Vice Visor";
            localPlay.Visible=state.Preview!=null;
            localPlay.Enabled=!state.Playing && state.Preview!=null;
            if(state.Preview!=null) {
                localPlay.Text="Life preview  ·  "+state.Preview;
                if(!state.Playing) play.Text="Play Vice Visor  ·  Stable";
            }
            logs.Enabled=state.HasLogs;
            mods.Enabled=state.HasMods;
            dualStatus.AccessibleName="Dual GPU, saved mode "+state.Dual;
            dualStatus.Enabled=!state.Playing;
            dualStatus.Invalidate();
            Invalidate();
        }

        private Tile DockItem(string name,int x,int width,string[] icon,Color tint,string hint,Action click)
        {
            var tile=Add(name,x,9,width,44,Style.Quiet,null,click);
            tile.AccessibleDescription=hint;
            hints.SetToolTip(tile,hint);
            tile.DrawArt=delegate(Graphics g,bool hot) {
                Color color=tile.Enabled ? tint : Coast.Soft;
                Coast.Panel(g,1,1,width-2,42,10,Deck.Mix(color,hot ? 23 : 8),hot ? tint : Deck.Mix(color,27));
                Arcade.Stamp(g,icon,28-icon[0].Length,22-icon.Length-(hot ? 2 : 0),2);
                Coast.Label(g,name,51,12,14,tile.Enabled ? (hot || icon==Arcade.Cup ? tint : Coast.Light) : Coast.Soft);
            };
            return tile;
        }

        private Tile Feature(string name,string caption,int x,int y,string[] icon,int rgb,Action click)
        {
            var tile=Add(name,x,y,260,118,Style.Normal,null,click);
            tile.BackColor=Coast.Ink;
            tile.AccessibleDescription=caption;
            hints.SetToolTip(tile,caption);
            tile.DrawArt=delegate(Graphics g,bool hot) {
                var accent=tile.Enabled ? Coast.C(rgb) : Coast.Soft;
                Deck.Surface(g,260,118,accent,hot);
                Arcade.Stamp(g,icon,51-icon[0].Length*3/2,60-icon.Length*3/2-(hot ? 3 : 0),3);
                Coast.Label(g,name,101,36,18,tile.Enabled ? Coast.Light : Coast.Soft);
                Coast.Label(g,tile.Enabled ? caption : "Run setup to add",101,63,13,accent,"Segoe UI");
            };
            return tile;
        }

        private void StartApp(string path,string args="")
        {
            if(!File.Exists(path)) throw new FileNotFoundException("Run the Vice Visor desktop installer again.");
            using(var process=Process.Start(new ProcessStartInfo(path,args) {
                UseShellExecute=false, WorkingDirectory=Path.GetDirectoryName(path)
            })) { if(process==null) throw new IOException("Could not start Vice Visor."); }
        }

        private static void Open(string path)
        {
            using(Process.Start(new ProcessStartInfo(path) { UseShellExecute=true })) { }
        }

        private Tile Add(string title,int x,int y,int w,int h,Style kind,string icon,Action action)
        {
            var button=new Tile(title,x,y,w,h,kind,delegate {
                if(fixture) return;
                try { action(); }
                catch(Exception e) { MessageBox.Show(this,e.Message,Text,MessageBoxButtons.OK,MessageBoxIcon.Warning); }
            });
            button.Glyph=icon;
            button.BackColor=y<62 ? Coast.Ink : Coast.Card;
            Controls.Add(button);
            return button;
        }

        private static void Wordmark(Graphics g)
        {
            var saved=g.Save();
            g.TranslateTransform(34,106);
            using(var face=new FontFamily("Impact"))
            using(var type=new GraphicsPath())
            using(var skew=new Matrix(1,0,-.16f,1,12,0))
            using(var pen=new Pen(Coast.Ink,6))
            using(var shine=new LinearGradientBrush(new Point(0,11),new Point(0,84),Coast.Light,Coast.Mint))
            {
                type.AddString("VICE VISOR",face,0,83,new Point(0,0),StringFormat.GenericTypographic);
                type.Transform(skew);
                pen.LineJoin=LineJoin.Round;
                shine.InterpolationColors=new ColorBlend { Colors=new[]{Coast.Light,Coast.C(0xDBFFFF),
                    Coast.C(0x50C6FA),Coast.C(0x8DFFDD)},Positions=new float[]{0,.49f,.51f,1} };
                g.DrawPath(pen,type);
                g.FillPath(shine,type);
            }
            using(var b=new SolidBrush(Coast.Pink))
                g.FillPolygon(b,new[]{new Point(-3,94),new Point(125,87),new Point(357,88),new Point(98,93)});
            g.Restore(saved);
        }

        private static void Key(Graphics g,string key,string help,int y,Color tint)
        {
            Coast.Panel(g,207,y,48,28,6,Coast.C(0x1C2135),Coast.C(0x38415A));
            Coast.Label(g,key,231,y+4,16,tint,"Consolas",true);
            Coast.Label(g,help,266,y+4,14,Coast.Light,"Segoe UI");
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
            Coast.Prep(g);
            Mascot.Draw(g,24,6,48,state.Playing ? 1 : 0);
            Coast.Label(g,"Vice Visor",86,16,21,Coast.Light);
            g.DrawImage(panorama,0,62,W,192);
            Coast.Label(g,"O F F L I N E    /    S T O R Y   M O D E",35,85,14,Coast.Mint,"Consolas");
            Wordmark(g);
            if(opening!=null) opening.Draw(g);

            Coast.Panel(g,24,271,444,244,16,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Cartridge,207,295,2);
            Coast.Label(g,"Story mode",244,290,22,Coast.Light);
            Coast.Label(g,"VODKA",404,296,14,Coast.Soft,"Consolas");
            if(state.Preview==null) {
                using(var divider=new Pen(Coast.Line)) g.DrawLine(divider,207,411,449,411);
                Key(g,"F9","FPS, frame times and RAM",426,Coast.Mint);
                Key(g,"F10","Settings, Garage and story",466,Coast.Pink);
            } else {
                Key(g,"F10","Life in preview  ·  F9 stats",462,Coast.Pink);
            }
            Coast.Panel(g,24,531,992,98,16,Coast.Card,Coast.Line);
            using(var divider=new Pen(Coast.Line))
                foreach(int x in new[]{518,776}) g.DrawLine(divider,x,552,x,608);
            Arcade.Stamp(g,Arcade.Shades,44,558,2);
            Coast.Label(g,"System RAM",86,552,17,Coast.Light);
            Coast.Label(g,state.Total>0 ? String.Format("{0:0.#} GiB available   /   {1:0.#} GiB total",
                state.Available,state.Total) : "Memory reading unavailable",218,553,15,Coast.Soft);
            Coast.Panel(g,44,592,448,8,4,Coast.Line,Coast.Line);
            if(state.Total>0 && state.Available>0)
            {
                int pixels=(int)Math.Round(448*Math.Min(1,state.Available/state.Total));
                if(pixels>=8) Coast.Panel(g,44,592,pixels,8,4,Coast.Mint,Coast.Mint);
            }
            Coast.Label(g,"RAM Assist",547,550,16,Coast.Light);
            Coast.Label(g,state.Ram,547,582,18,Coast.Mint,"Consolas");
            Coast.Label(g,"JOE MARTIN   /   VICE VISOR",26,645,13,Coast.Soft,"Consolas");
            Coast.Label(g,"Saved settings   ·   F10 in game",814,642,14,Coast.Soft,"Segoe UI");
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing)
            {
                if(opening!=null) opening.Dispose();
                hints.Dispose();
                panorama.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
