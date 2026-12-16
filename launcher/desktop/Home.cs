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

        // Tiny glints only move on focus changes. No dashboard animation loop.
        internal static void Glint(Graphics g,int x,int y,Color color)
        {
            using(var brush=new SolidBrush(color))
            {
                g.FillRectangle(brush,x-1,y-5,2,10);
                g.FillRectangle(brush,x-4,y-1,8,2);
                g.FillRectangle(brush,x-2,y-2,4,4);
            }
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

    // The runner owns the garage and Vice Life save.
    internal sealed class Handbook : Form
    {
        private readonly Tile garage,controller,life,studio,preview;
        private readonly bool localStory,storyTools,storyWardrobe,mandyInPlay;
        private Tile studioUpdates,padEffects;
        internal void ControllerEffects(string home)
        {
            string marker=Path.Combine(home,"dualsense-effects-on");
            Action refresh=delegate {
                bool on=File.Exists(marker);
                padEffects.Text="DualSense FX   "+(on ? "On" : "Off");
                padEffects.AccessibleDescription="Menu lights and USB speaker tones. Requires a supported pad without a headset. Applies next launch.";
                Mark(padEffects,on);
            };
            padEffects=Button("DualSense FX",582,75,177,Style.Option,delegate {
                try {
                    SourceBuild.CheckPath(marker);
                    if(File.Exists(marker)) File.Delete(marker);
                    else using(var file=File.Open(marker,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {}
                    refresh();
                } catch(Exception err) {
                    MessageBox.Show(this,err.GetBaseException().Message,"DualSense",MessageBoxButtons.OK,MessageBoxIcon.Warning);
                }
            });
            padEffects.Visible=shortcuts;
            refresh();
        }
        private string updateHint;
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
            {"Choose a row or adjust a value","D-pad or left stick","D-pad or left stick"},
            {"Switch tabs","LB / RB","L1 / R1"},
            {"Confirm / cancel","A / B","Cross / Circle"},
            {"Spawn / pin","X / Y","Square / Triangle"},
            {"Hold 0.6 s to open, tap to close","Menu","Options"},
            {"Hold in game for first person","View","Create / Share"},
            {"Live stats in Vice Visor","View","Create / Share"},
            {"Garage / edit a vehicle","LT / RT","L2 / R2"},
            {"First-person FOV / RAM Assist","Click LS / RS","L3 / R3"}
        };

        private readonly bool dedicatedLife;
        internal Handbook(bool pad,bool hasStudio=false,bool playing=false,bool hasPreview=false,bool localStory=false,bool storyWardrobe=false,bool dedicatedLife=false,bool stableStory=false,bool mandyInPlay=false)
        {
            this.localStory=localStory;
            storyTools=localStory || stableStory;
            this.dedicatedLife=dedicatedLife;
            this.mandyInPlay=mandyInPlay;
            this.storyWardrobe=storyWardrobe && !dedicatedLife && !mandyInPlay;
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
            if(hasPreview && !storyTools)
            {
                preview=Button("Play preview",502,20,164,Style.Accent,delegate { DialogResult=DialogResult.Yes; });
                preview.Enabled=!playing;
                preview.AccessibleName="Play local preview with story saves";
                preview.AccessibleDescription=playing ? "Close the running game first." :
                    "Start the local preview with regular story saves. This launch skips stable updates.";
            }
            if(hasStudio)
            {
                studio=Button(dedicatedLife ? "Play Vice Life" : "Play studio",502,20,164,Style.Accent,delegate { DialogResult=DialogResult.OK; });
                studio.Glyph="\uE768";
                studio.Enabled=!playing;
                studio.AccessibleName=studio.Text+", separate save";
                studio.AccessibleDescription=playing ? "Close the running game first." :
                    dedicatedLife ? "Start your own Vice Life with separate saves. On foot, follow the in-game guide or choose Life in F10." :
                    "Start Vice Life Studio with separate saves. Choose Change clothes in F10 Life or press F5 for Modmee.";
            }
            CancelButton=Button("Close",679,20,97,Style.Quiet,Close);
            for(int i=0;i<tours.Length;i++)
            {
                int row=i;
                tours[i]=Button(Shows[i,0],24+152*i,149,144,Style.Option,delegate { SelectTour(row); });
            }
            SelectTour(0);
            Page(pad);
        }

        internal void UpdateControl(bool enrolled,bool paused,bool globalPause,Action<bool> setUpdates)
        {
            if(studio==null) return;
            Action refresh=delegate {
                studioUpdates.Text=globalPause ? "Updates paused" :
                    !enrolled ? "Enable updates" : paused ? "Resume updates" : "Pause updates";
                studioUpdates.AccessibleName=studioUpdates.Text+" for Studio";
                updateHint=globalPause ? "Updates are paused for all of Vice Visor." :
                    !enrolled ? "Keep Studio up to date when you play." :
                    paused ? "Studio updates are paused." : "Studio checks for updates when you play.";
                studioUpdates.AccessibleDescription=updateHint+" Signed updates cover the game runner, plugin and editor.";
                Invalidate();
            };
            studioUpdates=Button("",568,456,208,Style.Option,delegate {
                bool enable=!enrolled || paused;
                try { setUpdates(enable); }
                catch(Exception error) {
                    MessageBox.Show(this,error.GetBaseException().Message,"Studio updates",MessageBoxButtons.OK,MessageBoxIcon.Warning);
                    return;
                }
                enrolled=true;
                paused=!enable;
                refresh();
            });
            studioUpdates.Visible=showLife;
            studioUpdates.Enabled=studio.Enabled && !globalPause;
            refresh();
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
        private string LifeSaves()
        {
            if(dedicatedLife) return "Play Vice Life has separate saves and a Life wallet of its own.";
            if(mandyInPlay && studio==null) return "Mandy has separate story saves. Switch back to Lucia to resume your regular saves.";
            if(studio!=null && storyWardrobe) return "Play Vice Visor uses your regular save. Studio uses a separate save and Life wallet.";
            if(studio!=null) return "Studio uses a separate save and Life wallet. Your regular save stays untouched.";
            return (storyTools || storyWardrobe ? "Play Vice Visor" : "Life preview")+
                " uses your regular story save. Life money stays separate.";
        }
        private void SelectPage(bool pad,bool guide)
        {
            shortcuts=pad;
            showLife=guide;
            Mark(garage,!pad && !guide);
            Mark(controller,pad);
            Mark(life,guide);
            if(studio!=null) studio.Visible=guide;
            if(preview!=null) preview.Visible=pad;
            if(padEffects!=null) padEffects.Visible=pad;
            if(studioUpdates!=null) studioUpdates.Visible=guide;
            foreach(Tile b in tours) b.Visible=!pad && !guide;
            string creator=dedicatedLife ? "Start on foot. Choose 3D appearance, save your look and Begin life in F10. " : storyWardrobe ?
                "Choose Play Vice Visor. Press F10, then Life, then Change clothes. No resident required. "+
                "From gameplay, press F5 or hold RB or R1 and tap D-pad Right for the full editor. " :
                studio!=null ?
                "Choose F10, Life, Change clothes. From gameplay, press F5 or hold RB or R1 and tap D-pad Right for Modmee. " :
                (storyTools ? "Choose Play Vice Visor. " : "Launch Life preview. ")+
                "In story mode press F10 and choose Life between Player and Favorites. "+
                "Choose Create a character to set your name, portrait and first job. ";
            AccessibleDescription=guide ? LifeSaves()+" "+creator+
                (dedicatedLife ? "In Side gigs, finish two market deliveries on foot to afford Sunset Courts. " :
                    "Start a shift, travel and check back in for pay. ")+
                "Choose Homes. Follow the door check if shown, then review and confirm inside. "+
                "Move an old address for free. Locked doors stay locked. "+
                "On a controller hold Menu or Options, then switch tabs with the shoulder buttons." :
                pad ? (storyTools ? (localStory ? "On your local story build, " : "In Play Vice Visor, ")+
                    "press F10 or hold Menu or Options for 0.6 seconds. " :
                    "Stable 0.3.1 opens with F10. In the current preview and Studio, hold Menu or Options for 0.6 seconds. ")+
                    "Use the D-pad and shoulder buttons inside." :
                    "Preview the five Dream Garage lineups without editing saved bays";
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
                using(var fade=new LinearGradientBrush(new Point(24,0),new Point(460,0),
                    Color.FromArgb(220,Coast.Ink),Color.FromArgb(0,Coast.Ink)))
                    g.FillRectangle(fade,24,78,436,142);
                g.Restore(saved);
            }
            Coast.Label(g,dedicatedLife ? "YOUR STYLE   /   YOUR LIFE" : storyWardrobe ? "PLAY VICE VISOR   /   MAIN SAVE" : studio!=null ? "STUDIO   /   SEPARATE SAVE" :
                mandyInPlay ? "MANDY   /   SEPARATE SAVE" : localStory ?
                "LOCAL STORY   /   MAIN SAVE" : storyTools ? "PLAY VICE VISOR   /   MAIN SAVE" :
                "LIFE PREVIEW   /   STORY MODE",47,95,14,Coast.Mint,"Consolas");
            Coast.Label(g,"VICE",46,111,52,Coast.Light,"Impact");
            Coast.Label(g,"LIFE",149,111,52,Coast.Pink,"Impact");
            Coast.Panel(g,47,177,100,28,7,Coast.Mint,Coast.Mint);
            Coast.Label(g,"F10 → Life",97,181,15,Coast.Ink,"Segoe UI Semibold",true);
            Coast.Label(g,dedicatedLife ? "On foot, follow the welcome." : studio==null ? "Between Player and Favorites" : "After loading, open the Life tab.",160,181,15,Coast.Light);
            Coast.Panel(g,467,175,289,32,8,Coast.Card,Deck.Mix(Coast.Pink,30));
            Arcade.Stamp(g,Deck.Pad,478,182,1);
            Coast.Label(g,"Hold Menu / Options  ·  LB/RB or L1/R1",518,181,13,Coast.Light);

            if(dedicatedLife)
                LifeStep(g,24,Coast.Mint,1,"Make it yours",
                    "Choose 3D appearance.","Save your look. Return to","Life and choose Begin life.");
            else if(storyWardrobe)
                LifeStep(g,24,Coast.Mint,1,"Change clothes",
                    "First in Life. Press A or Enter.","No resident needed.","F5 opens the full editor.");
            else if(studio!=null)
                LifeStep(g,24,Coast.Mint,1,"Style your character",
                    "Life → Change clothes.","For the full editor, close F10.","Use F5 or RB + D-pad Right.");
            else
                LifeStep(g,24,Coast.Mint,1,"Create a character",
                    "Choose a name and trait.","Pick your first job.","Portrait edits stay in Life.");
            if(dedicatedLife)
                LifeStep(g,278,Coast.Peach,2,"Save for a home",
                    "Walk a market delivery or","put $150 into a driving run.","Two deliveries buy a home.");
            else LifeStep(g,278,Coast.Peach,2,"Earn your first pay",
                "Start a shift. Travel the listed","distance, then choose","Finish shift to collect your pay.");
            LifeStep(g,532,Coast.Pink,3,"Buy a home",
                "Open Homes. Pick a place.","Follow any door check.","Confirm inside. Moves are free.");
            Arcade.Stamp(g,Arcade.Heart,29,456,2);
            if(studioUpdates!=null) {
                Coast.Label(g,updateHint,62,451,16,Coast.Light);
                Arcade.Stamp(g,Arcade.Cartridge,25,484,2);
                Coast.Label(g,studio.Enabled ? "Studio saves separately. Only signed Studio updates install." :
                    "Close the game to change Studio updates.",62,483,15,Coast.Soft,"Segoe UI");
                return;
            }
            Coast.Label(g,studio!=null && !studio.Enabled ? "Close the running game before switching saves." :
                "Eat, rest and meet friends at home. Locked doors stay locked.",62,451,16,Coast.Light);
            Arcade.Stamp(g,Arcade.Cartridge,25,484,2);
            Coast.Label(g,LifeSaves(),62,483,15,Coast.Soft,"Segoe UI");
        }

        private static void LifeStep(Graphics g,int x,Color tint,int number,string title,string a,string b,string c)
        {
            using(var frame=Coast.Box(x,235,244,195,14))
            using(var gradient=new LinearGradientBrush(new Point(x,235),new Point(x,365),
                Deck.Mix(tint,19),Coast.Card))
            using(var border=new Pen(Deck.Mix(tint,34)))
            {
                var saved=g.Save();
                g.SetClip(frame,CombineMode.Intersect);
                g.FillRectangle(gradient,x,235,244,130);
                using(var fill=new SolidBrush(Coast.Card)) g.FillRectangle(fill,x,363,244,68);
                using(var grid=new Pen(Color.FromArgb(38,tint)))
                {
                    for(int i=-5;i<=5;i++) g.DrawLine(grid,x+122+i*14,287,x+122+i*32,310);
                    foreach(int row in new[]{287,291,298,310}) g.DrawLine(grid,x,row,x+244,row);
                }
                g.Restore(saved);
                g.DrawPath(border,frame);
            }
            Coast.Panel(g,x+15,249,34,23,6,Deck.Mix(tint,6),Deck.Mix(tint,34));
            Coast.Label(g,"0"+number,x+32,252,15,tint,"Consolas",true);
            Deck.Glint(g,x+180,260,tint);
            Deck.Glint(g,x+66,278,Coast.Light);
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
                Coast.Label(g,storyTools ? "Story mode   ·   Hold Menu / Options for 0.6 s or press F10." :
                    "Stable 0.3.1 opens with F10. Then you can use your controller.",105,108,15,Coast.Soft);
                Coast.Label(g,"ALL BUILDS   /   INSIDE F10",40,147,14,Coast.Soft,"Consolas");
                Coast.Label(g,"XBOX",374,147,14,Coast.Mint,"Consolas");
                Coast.Label(g,"PLAYSTATION",577,147,14,Coast.Pink,"Consolas");
                Coast.Label(g,storyTools ? "EXTRA SHORTCUTS   /   STORY MODE + STUDIO" :
                    "EXTRA SHORTCUTS   /   CURRENT PREVIEW + STUDIO",40,298,14,Coast.Peach,"Consolas");
                for(int i=0;i<KeysGuide.GetLength(0);i++)
                {
                    int y=171+30*i+(i>=4 ? 32 : 0);
                    if(i%2==0) Coast.Panel(g,24,y,752,30,7,Coast.Card,Coast.Card);
                    Coast.Label(g,KeysGuide[i,0],40,y+5,15,Coast.Light);
                    Coast.Label(g,KeysGuide[i,1],374,y+5,15,Coast.Mint);
                    Coast.Label(g,KeysGuide[i,2],577,y+5,15,Coast.Pink);
                }
                Coast.Label(g,padEffects!=null ? "DualSense FX    ·    Menu lights + USB speaker tones    ·    Unplug the headset    ·    Applies next launch" :
                    preview!=null ? "Play preview uses your regular story saves and skips stable updates. Studio has separate saves." :
                    "FOV     Left / Right to preview     ·     Down to reset     ·     A / Cross to save     ·     B / Circle to cancel",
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
                storyTools ? "Hold Menu or Options, then use LT or L2 for Garage. On keyboard, press F10 then G." :
                    "Press F10 then G for Garage. In the current preview or Studio, use LT or L2.",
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
        private readonly bool storyTools,mandyInPlay;
        private readonly string[] meaning={
            "Keep texture work on the normal path. The second card stays idle.",
            "Compare CPU and GPU times in F9. Keep using the CPU’s result.",
            "Use the second card only when it gives the same result faster."
        };
        private string selection;

        internal DualPicker(string path,Func<bool> playing,string mutex=DualProfile.LaunchLock,bool storyTools=false,bool mandyInPlay=false)
        {
            this.storyTools=storyTools;
            this.mandyInPlay=mandyInPlay;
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
            Coast.Label(g,storyTools ? "Works in Story mode" : "Works in Life preview",30,305,14,Coast.Mint);
            Coast.Label(g,mandyInPlay ? "Mandy’s settings only." : storyTools ? "Uses your regular settings." : "Stable 0.3.1 ignores this setting.",30,326,13,Coast.Soft,"Segoe UI");
            using(var box=Coast.Box(1,1,Width-2,Height-2,16))
            using(var pen=new Pen(Coast.C(0x4D526E),1.5f)) g.DrawPath(pen,box);
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing) sky.Dispose();
            base.Dispose(disposing);
        }
    }

    // Studio uses its own runner, native plugins, settings, bindings and saves.
    // Both the dashboard and command-line launch perform the same checks.
    internal static class StudioRuntime
    {
        // The VISE compatibility bridge reports ViceHook 0.6.0. Vice Visor
        // requires the original 0.9.0 DLL documented in docs/install.md.
        private const string HookHash="09A195F4CA558CF93AC284F2EFB161A5BD6958C11A4FDE89C2E689F049151541";
        // Use the VISE 0.5.2 factory paths. In particular, its plugins_dir
        // must point to the folder whose contents we just checked.
        private const string ViseConfigHash="ADC50389F75A8C5065051F8D81D16E1084F9DC2CDCD319033944FB181411CC47";

        private static bool CheckData(string path,string saves)
        {
            var flags=File.GetAttributes(path);
            if((flags&FileAttributes.ReparsePoint)!=0)
                throw new InvalidDataException("Studio data must be a local copy without links or junctions.");
            if((flags&FileAttributes.Directory)==0)
                return path.StartsWith(saves,StringComparison.OrdinalIgnoreCase) && new FileInfo(path).Length>0;
            bool seeded=false;
            // Check each child before descending, including after finding a save.
            foreach(string child in Directory.EnumerateFileSystemEntries(path))
                seeded|=CheckData(child,saves);
            return seeded;
        }

        internal static void CheckIsolation(string root)
        {
            SourceBuild.CheckPath(root);
            string data=Path.Combine(root,"data");
            if(!CheckData(data,Path.Combine(data,@"7952987A\saves") + Path.DirectorySeparatorChar))
                throw new InvalidDataException("Studio needs its own copy of a story save.");
            CheckPlugins(root);
        }

        private static void CheckPlugins(string root)
        {
            SourceBuild.CheckPath(root);
            if(File.Exists(Path.Combine(root,"ViceHook.dll")))
                throw new InvalidDataException("The editor loads ViceHook only from its mods folder.");
            foreach(string name in new[]{"mods","plugins"})
            {
                string folder=Path.Combine(root,name);
                SourceBuild.CheckPath(folder);
                foreach(string path in Directory.EnumerateFiles(folder))
                {
                    string file=Path.GetFileName(path).ToLowerInvariant();
                    if((file.EndsWith(".asi",StringComparison.Ordinal) &&
                        file!=(name=="mods" ? "vicevisor.asi" : "modmee.asi")) ||
                        (name=="mods" && file.EndsWith(".dll",StringComparison.Ordinal) && file!="vicehook.dll"))
                        throw new InvalidDataException("The clothes editor cannot load an extra plugin. Check "+name+"/"+file+".");
                }
            }
        }

        private static bool Matches(string path,string expected)
        {
            using(var stream=File.OpenRead(path))
            using(var hash=System.Security.Cryptography.SHA256.Create())
                return BitConverter.ToString(hash.ComputeHash(stream)).Replace("-","")==expected;
        }

        internal static void Validate(string root)
        {
            CheckIsolation(root);
            ValidateEditorFiles(root);
            if(String.Equals(new DirectoryInfo(root).Name,"studio-life",StringComparison.OrdinalIgnoreCase)) {
                SourceBuild.CheckPath(Path.Combine(root,"cache"));
                SourceBuild.CheckPath(Path.Combine(root,@"plugins\modmee_saved"));
                string core=EditorRegistration(root,"life-v1");
                if(core==null) throw new InvalidDataException("Vice Life needs its own registered wardrobe before playing.");
                CheckEditorHashes(root,core);
            }
            string settings=Path.Combine(root,@"data\7952987A\settings.ini");
            SourceBuild.CheckPath(settings);
            if(!File.Exists(settings) || new FileInfo(settings).Length==0)
                throw new InvalidDataException("Studio needs its own settings.ini.");
            if(SourceChoice.ActiveEngine(root,Path.Combine(root,"vodka.exe"))==null)
                throw new InvalidDataException("The Studio runner or Vice Visor plugin has changed. Check the Studio build.");
        }

        private static void ValidateEditorFiles(string root)
        {
            foreach(string file in new[]{@"mods\ViceHook.dll",@"mods\ViceVisor.asi",
                "xinput1_4.dll","vise_core.dll","vise.ini",@"profiles\1.0.2.1.json",
                @"profiles\natives.1.0.2.1.json",@"plugins\modmee.asi",
                @"plugins\modmee_core\modmee_core.dll"})
            {
                string path=Path.Combine(root,file);
                SourceBuild.CheckPath(path);
                if(!File.Exists(path) || new FileInfo(path).Length==0)
                    throw new InvalidDataException("The editor needs a local copy of "+file+".");
            }
            SourceBuild.CheckPath(Path.Combine(root,"bindings.ini"));
            if(!Matches(Path.Combine(root,@"mods\ViceHook.dll"),HookHash))
                throw new InvalidDataException("The editor needs the original ViceHook 0.9.0 in its mods folder.");
            if(!Matches(Path.Combine(root,"vise.ini"),ViseConfigHash))
                throw new InvalidDataException("Restore the original vise.ini from VISE 0.5.2.");
        }

        // Only a staged, explicitly enabled private installation can use the editor
        // with regular saves. The marker contains no paths or update credentials.
        internal const string WardrobeMarker="vice-visor-wardrobe.txt";

        internal static string StoryCore(string root)
        {
            return EditorRegistration(root,"regular-v1");
        }

        internal static string EditorRegistration(string root,string profile)
        {
            string marker=Path.Combine(root,WardrobeMarker);
            if(!File.Exists(marker)) return null;
            SourceBuild.CheckPath(marker);
            if(new FileInfo(marker).Length<=96) {
                var lines=File.ReadAllLines(marker,System.Text.Encoding.ASCII);
                if(lines.Length==2 && lines[0]==profile &&
                    System.Text.RegularExpressions.Regex.IsMatch(lines[1],@"\A[A-F0-9]{64}\z"))
                    return lines[1];
            }
            throw new InvalidDataException("Check the wardrobe registration for this save profile before continuing.");
        }

        internal static bool ValidateStory(string root)
        {
            string core=StoryCore(root);
            if(core==null) return false;
            CheckPlugins(root);
            ValidateEditorFiles(root);
            CheckEditorHashes(root,core);
            return true;
        }

        private static void CheckEditorHashes(string root,string core)
        {
            if(!Matches(Path.Combine(root,"xinput1_4.dll"),"90D377F525D0B66FB5006269F0745F90C5B578B306121F50FF13A250635D136F") ||
               !Matches(Path.Combine(root,"vise_core.dll"),"AFBE35E73FEC3BADB83279EA427A3F238A8B8123BE813F873D29D0E2810A3A68") ||
               !Matches(Path.Combine(root,@"profiles\1.0.2.1.json"),"4716AFF968E8541F5920D983673C901961A6A1DB96353110E928FF70D6BDFA22") ||
               !Matches(Path.Combine(root,@"profiles\natives.1.0.2.1.json"),"2AE5631F14F1C71BA3309EC6371226841128AF288C10C6068C3819B2E24E15FD") ||
               !Matches(Path.Combine(root,@"plugins\modmee.asi"),"8ECB06F14CA1766DFF1C7590B24906D3101221986D7E885D0BE1B85434C4C75D") ||
               !Matches(Path.Combine(root,@"plugins\modmee_core\modmee_core.dll"),core))
                throw new InvalidDataException("The wardrobe files have changed. Restore the checked editor before playing.");
        }

        internal static bool Available(string root)
        {
            if(!Directory.Exists(root)) return false;
            try { Validate(root); return true; }
            catch(InvalidDataException) { return false; }
            catch(IOException) { return false; }
            catch(UnauthorizedAccessException) { return false; }
        }

        internal static void Configure(ProcessStartInfo plan,string data,bool studio,bool storyEditor=false,bool life=false)
        {
            if((studio && storyEditor) || (life && !studio))
                throw new InvalidDataException("Choose one editor profile.");
            var env=plan.EnvironmentVariables;
            env.Remove("VICE_VISOR_STUDIO");
            env.Remove("VICE_VISOR_LIFE_STORY");
            if(life) {
                env["VICE_VISOR_LIFE_STORY"]="1";
                env["LARP_CACHE_DIR"]=Path.Combine(plan.WorkingDirectory,"cache");
            }
            env.Remove("VICE_VISOR_STORY_EDITOR");
            env["LARP_DATA_DIR"]=studio ? Path.Combine(plan.WorkingDirectory,"data") : data;
            RuntimeFiles.ConfigureGraphics(plan,RuntimeFiles.Catalog);
            bool regular=!studio && String.Equals(Path.GetFileName(plan.WorkingDirectory),"runtime",StringComparison.OrdinalIgnoreCase);
            RuntimeFiles.EMoto.Configure(plan,regular ? "vice-visor-local.txt" : null);
            if(!studio && !storyEditor) return;
            if(studio) env["LARP_MNK_BINDINGS"]=Path.Combine(plan.WorkingDirectory,"bindings.ini");
            env.Remove("LARP_MODS_DIR");
            env.Remove("LARP_NO_MODS");
            env.Remove("VISE_XINPUT_NO_BOOTSTRAP");
            env[studio ? "VICE_VISOR_STUDIO" : "VICE_VISOR_STORY_EDITOR"]="1";
        }
    }

    // An optional entry point. Play starts the existing no-argument launcher
    // and exits the UI. Only the original command owns updates and game logs.
    internal sealed class Home : Form
    {
        internal const int W=1040, H=672;
        internal const string PlayerSite="https://vice-visor.lovable.app/";
        internal const string Community="https://jthmz.github.io/Vice-Visor/pulse/?from=launcher";
        private const string Support="https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6";
        private const string Guide="https://github.com/jthmz/Vice-Visor#low-fps-or-stutter-start-here";
        private const string Credits="https://github.com/jthmz/Vice-Visor#credits";
        private readonly string directory;
        private readonly Bitmap panorama=Coast.Panorama(false);
        private readonly Opening opening;
        private readonly System.Windows.Forms.Timer exitWatch;
        private readonly Tile play,character,mods,logs,updates,localPlay,lifeGuide,lifePlay;
        private readonly Tile dualStatus,garageTile,controllerTile,modsVisibility;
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
            internal bool Playing,HasMods,HasLogs,Studio,StudioBroken,Paused,DedicatedLife;
            internal string StudioFolder { get { return DedicatedLife ? "studio-life" : "studio"; } }
            internal string StudioAction { get { return DedicatedLife ? "--life" : "--studio"; } }
            internal bool StudioAuto,StudioPaused,StudioRecovery,StoryWardrobe;
            internal bool MandyInPlay,CharacterProblem;
            internal bool RegularEditor { get { return StoryWardrobe && !MandyInPlay && !CharacterProblem; } }
            internal string Release="LOCAL BUILD";
            internal string Launcher=typeof(Status).Assembly.GetName().Version.ToString(3);
            internal LifeSummary Resident=new LifeSummary();
            private static readonly Version StoryMinimum=new Version(0,4,0);
            internal bool LocalStory { get { return Release=="LOCAL STORY"; } }
            internal bool StableStory { get; private set; }
            internal bool StoryTools { get { return LocalStory || StableStory; } }
            internal bool SignedUpdates { get { return LocalStory || Release.StartsWith("STABLE  ",StringComparison.Ordinal); } }
            internal string StoryLabel { get { return Release+(Paused ? "   /   PAUSED" : SignedUpdates ? "   /   AUTO UPDATE" : ""); } }
            internal bool HasPreview { get { return !StoryTools && Preview!=null; } }
            internal bool StoryLife { get { return StoryTools && !Studio && !StudioBroken && !StudioRecovery; } }
            internal bool UsePreview { get { return HasPreview && !Studio && !StudioBroken && !StudioRecovery; } }
            internal void SetReceipt(string receipt)
            {
                // Only InstalledState's verified game pair unlocks stable controls.
                // The launcher version and the local Story pin are independent.
                StableStory=false;
                if(receipt=="Local story build") Release="LOCAL STORY";
                else if(receipt.StartsWith("Verified stable ",StringComparison.Ordinal)) {
                    string value=receipt.Substring("Verified stable ".Length);
                    Version version;
                    if(!Version.TryParse(value,out version) || version.Build<0 || version.Revision>=0 || version.ToString()!=value) {
                        Release="CHECK UPDATES";
                        return;
                    }
                    Release="STABLE  "+value;
                    StableStory=version>=StoryMinimum;
                }
                else Release=receipt=="No signed receipt" ? "LOCAL BUILD" : "CHECK UPDATES";
            }
            internal string LifeAction {
                get {
                    if(StudioRecovery) return "Recover Studio";
                    if(StudioBroken) return DedicatedLife ? "Check Vice Life" : "Check Studio";
                    if(UsePreview) return "Play Life preview";
                    if(!Studio) return "Open Updates";
                    if(DedicatedLife) return Resident.Started ? "Continue Vice Life" : "Play Vice Life";
                    return Resident.Started ? "Continue Vice Life" :
                        Resident.Unknown ? "Open Studio" : "Start Vice Life";
                }
            }
            internal Version Preview,Engine;
            internal static readonly string SettingsPath=Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"larp\data\7952987A\settings.ini");
            internal string PlaySettings=SettingsPath;

            internal void ReadCharacter(string home)
            {
                // A malformed selection must never present regular saves as a fallback.
                MandyInPlay=false;
                CharacterProblem=false;
                try { MandyInPlay=MandyPlay.Selected(home); }
                catch(Exception) { CharacterProblem=true; }
                PlaySettings=MandyInPlay ? Path.Combine(MandyPlay.Root(home),@"data\7952987A\settings.ini") : SettingsPath;
            }

            internal static bool Running()
            {
                foreach(string name in new[]{"vodka","larp"}) {
                    var active=Process.GetProcessesByName(name);
                    foreach(var proc in active) proc.Dispose();
                    if(active.Length!=0) return true;
                }
                return false;
            }

            internal void ReadSettings(string path)
            {
                // A deleted setting should immediately return to its default.
                Ram=Dual="Off";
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
                s.HasMods=File.Exists(Path.Combine(folder,"ViceVisor-Launch.exe"));
                s.DedicatedLife=Directory.Exists(Path.Combine(folder,"studio-life"));
                string studio=Path.Combine(folder,s.StudioFolder);
                s.Studio=StudioRuntime.Available(studio);
                s.StudioBroken=!s.Studio && Directory.Exists(studio);
                if(s.Studio) s.Resident=LifeSummary.Read(studio);
                s.Paused=File.Exists(Path.Combine(folder,"updates-off"));
                s.StudioAuto=File.Exists(Path.Combine(studio,"updates-on.txt"));
                s.StudioPaused=s.Paused || File.Exists(Path.Combine(studio,"updates-off"));
                s.StudioRecovery=!s.DedicatedLife && File.Exists(Path.Combine(studio,"studio-update-in-progress"));
                try {
                    string runtime=Path.GetDirectoryName(RuntimeFiles.Runner(folder));
                    Version signedEngine;
                    string receipt=Updates.ForDesktop(runtime,folder,Running).InstalledState(out signedEngine);
                    s.SetReceipt(receipt);
                    s.Engine=SourceChoice.PlayEngine(receipt,folder,Path.Combine(runtime,"vodka.exe"),signedEngine);
                    s.StoryWardrobe=File.Exists(Path.Combine(runtime,"vice-visor-local.txt")) &&
                        StudioRuntime.StoryCore(runtime)!=null;
                } catch(Exception) { s.SetReceipt("Check updates"); }
                string local=Path.Combine(folder,"preview");
                if(!s.StoryTools && File.Exists(Path.Combine(local,@"mods\ViceHook.dll")))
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
                s.ReadCharacter(folder);
                if(s.CharacterProblem) s.Ram=s.Dual="Unavailable";
                else s.ReadSettings(s.PlaySettings);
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
            play=Add("Play Vice Visor",191,377,300,49,Style.Accent,null,delegate {
                StartApp(Application.ExecutablePath);
                Close();
            });
            AcceptButton=play;
            character=Add("Switch character",191,436,300,36,Style.Normal,null,
                delegate { StartApp(Application.ExecutablePath,"--character"); });
            character.DrawArt=delegate(Graphics g,bool hot) {
                Secondary(g,character,hot,state.MandyInPlay ? Coast.Pink : Coast.Mint);
            };
            lifePlay=Add("Start Vice Life",548,377,255,49,Style.Accent,null,delegate {
                // Never redirect a damaged Studio to the user's regular saves.
                if(!state.StudioRecovery && state.StudioBroken) { StudioRuntime.Validate(Path.Combine(directory,state.StudioFolder)); return; }
                if(!state.StudioRecovery && !state.Studio && !state.UsePreview) { ShowUpdates(); return; }
                StartApp(Application.ExecutablePath,state.Studio || state.StudioRecovery ? state.StudioAction : "--preview");
                Close();
            });
            localPlay=Add("Play preview",191,436,300,36,Style.Normal,null,delegate {
                StartApp(Application.ExecutablePath,"--preview");
                Close();
            });
            lifeGuide=Add("Vice Life",548,436,255,36,Style.Normal,null,delegate { ShowGuide(false,true); });
            play.DrawArt=delegate(Graphics g,bool hot) { DrawLaunch(g,play,hot,false); };
            lifePlay.DrawArt=delegate(Graphics g,bool hot) { DrawLaunch(g,lifePlay,hot,true); };
            localPlay.DrawArt=delegate(Graphics g,bool hot) { Secondary(g,localPlay,hot,Coast.Mint); };
            lifeGuide.DrawArt=delegate(Graphics g,bool hot) { Secondary(g,lifeGuide,hot,Coast.Pink); };
            localPlay.AccessibleDescription="Play the local preview with normal story saves. Press F10 or hold Menu or Options in the current preview. Skips automatic updates.";
            hints.SetToolTip(localPlay,localPlay.AccessibleDescription);
            mods=Feature("Mods Manager","Browse your mods",24,Deck.Mods,0x53F4D3,
                delegate { StartApp(Application.ExecutablePath,"--mods"); });
            garageTile=Feature("Garage","Five dream lineups",275,Deck.Car,0xFFB877,
                delegate { ShowGuide(false,false); });
            controllerTile=Feature("Controller","Shortcuts and FOV",526,Deck.Pad,0xA6ACFF,
                delegate { ShowGuide(true,false); });
            DockItem("Runtime",207,124,Deck.Chip,Coast.Mint,"Install missing runtime files or apply the NVIDIA profile",delegate {
                using(var panel=new RuntimePanel(directory)) panel.ShowDialog(this);
            });
            updates=DockItem("Updates",338,124,Deck.Download,Coast.Pink,"Update Vice Visor",ShowUpdates);
            logs=DockItem("Logs",469,93,Deck.Folder,Coast.Peach,"Show local session logs",
                delegate { Open(Path.Combine(directory,"logs")); });
            DockItem("FPS guide",569,126,Deck.Meter,Coast.Mint,"Open performance tips on GitHub",delegate { Open(Guide); });
            DockItem("Credits",702,114,Arcade.Heart,Coast.Pink,"View project credits on GitHub",delegate { Open(Credits); });
            DockItem("Buy Joe a coffee",823,193,Arcade.Cup,Coast.Peach,"Open the PayPal donation page",delegate { Open(Support); });
            var pulse=Add("Community Pulse",403,74,175,36,Style.Normal,null,delegate { Open(Community); });
            pulse.AccessibleDescription="Open Vice Visor community stats in your browser. "+Community;
            hints.SetToolTip(pulse,pulse.AccessibleDescription);
            pulse.DrawArt=delegate(Graphics g,bool hot) { Secondary(g,pulse,hot,Coast.Mint); };
            Controls.Add(new Cover(directory,fixture) { Bounds=new Rectangle(40,284,131,188) });
            dualStatus=Feature("Dual GPU","",777,Deck.Chip,0x56D9FF,delegate {
                using(var picker=new DualPicker(state.PlaySettings,Status.Running,storyTools:state.StoryTools,mandyInPlay:state.MandyInPlay)) picker.ShowDialog(this);
                state=Status.Read(directory);
                RefreshStatus();
            });
            modsVisibility=Add("Hide mods",861,603,140,38,Style.Option,null,ToggleModsShortcut);
            modsVisibility.BackColor=Coast.Card;
            var site=Add("Vice Visor website",16,3,184,55,Style.Link,null,delegate { Open(PlayerSite); });
            site.AccessibleName="Vice Visor website";
            site.AccessibleDescription="Open the player site and interactive F9 and F10 demo in your browser. "+PlayerSite;
            hints.SetToolTip(site,site.AccessibleDescription);
            site.DrawArt=delegate(Graphics g,bool hot) {
                bool lit=hot || site.Focused;
                if(lit) Coast.Panel(g,1,1,182,53,10,Deck.Mix(Coast.Mint,10),Coast.Mint);
                Mascot.Draw(g,8,3,48,state.Playing ? 1 : 0);
                Coast.Label(g,"Vice Visor",70,4,21,lit ? Coast.Mint : Coast.Light);
                using(var pen=new Pen(lit ? Coast.Mint : Coast.Soft,1.6f)) {
                    g.DrawLine(pen,166,21,173,14);
                    g.DrawLines(pen,new[]{new Point(166,14),new Point(173,14),new Point(173,21)});
                }
                Coast.Label(g,"v"+state.Launcher+(state.Paused ? "  PAUSED" : "  AUTO"),
                    71,32,12,state.Paused ? Coast.Peach : Coast.Mint,"Consolas");
            };
            RefreshStatus();
            if(!fixture)
            {
                // The launcher can regain focus before the game releases its last
                // graphics resources. Re-check only while waiting for it to exit.
                exitWatch=new System.Windows.Forms.Timer { Interval=1250 };
                exitWatch.Tick+=delegate {
                    if(!Visible || WindowState==FormWindowState.Minimized || Status.Running()) return;
                    ResumeAfterExit(Status.Read(directory));
                };
                exitWatch.Enabled=state.Playing;
                Activated+=delegate { state=Status.Read(directory); RefreshStatus(); };
                opening=new Opening(this,new Rectangle(602,62,432,192));
            }
        }

        // Hiding either shortcut never changes the selected Story profile.
        private string HideModsPath { get { return Path.Combine(directory,"hide-mods-shortcut"); } }

        internal void ToggleModsShortcut()
        {
            string marker=HideModsPath;
            SourceBuild.CheckPath(marker);
            if(File.Exists(marker)) {
                if(new FileInfo(marker).Length!=0)
                    throw new IOException("Check the custom hide-mods-shortcut file before showing the shortcut.");
                File.Delete(marker);
            } else using(File.Open(marker,FileMode.CreateNew,FileAccess.Write,FileShare.None)) {}
            RefreshModsShortcut();
        }

        private void RefreshModsShortcut()
        {
            bool hidden=File.Exists(HideModsPath);
            modsVisibility.Text=hidden ? "Show mods" : "Hide mods";
            modsVisibility.AccessibleName=modsVisibility.Text;
            modsVisibility.AccessibleDescription=(hidden ? "Show" : "Hide")+
                " the Mods shortcuts. The Story character and your saves stay unchanged.";
            hints.SetToolTip(modsVisibility,modsVisibility.AccessibleDescription);
            mods.Visible=!hidden;
            mods.TabStop=!hidden;
            int width=hidden ? 322 : 239;
            int offset=AutoScrollPosition.X;
            bool show=!hidden && state.HasMods && (state.StoryWardrobe || state.MandyInPlay || state.CharacterProblem) &&
                !File.Exists(Path.Combine(directory,"hide-character-mod"));
            bool preview=state.HasPreview && !state.UsePreview;
            // Older installs can have both a local preview and a separate Studio.
            // Keep the two secondary actions keyboard accessible in the same row.
            character.Visible=character.TabStop=show;
            character.Enabled=show && !state.Playing;
            character.SetBounds(offset+191,character.Top,show ? (preview ? 146 : 300) : 0,36);
            localPlay.SetBounds(offset+(show && preview ? 345 : 191),localPlay.Top,show ? (preview ? 146 : 0) : 300,36);
            garageTile.SetBounds(offset+(hidden ? 24 : 275),garageTile.Top,width,garageTile.Height);
            controllerTile.SetBounds(offset+(hidden ? 359 : 526),controllerTile.Top,width,controllerTile.Height);
            dualStatus.SetBounds(offset+(hidden ? 694 : 777),dualStatus.Top,width,dualStatus.Height);
            Invalidate(true);
        }

        private void ShowUpdates()
        {
            using(var panel=new RuntimePanel(directory) { StartOnUpdates=true }) panel.ShowDialog(this);
        }

        private void ShowGuide(bool pad,bool life)
        {
            using(var guide=new Handbook(pad,state.Studio,state.Playing,state.HasPreview,state.LocalStory,state.RegularEditor,state.DedicatedLife,state.StableStory,state.MandyInPlay))
            {
                guide.ControllerEffects(directory);
                if(state.Studio && !state.DedicatedLife && !state.StudioRecovery)
                    guide.UpdateControl(state.StudioAuto,state.StudioPaused,state.Paused,delegate(bool enable) {
                        bool first;
                        using(var guard=new Mutex(true,DualProfile.LaunchLock,out first)) {
                            if(!first) throw new IOException("Close the game before changing Studio updates.");
                            try {
                                string folder=Path.Combine(directory,"studio");
                                StudioRuntime.Validate(folder);
                                Updates.ForDesktop(folder,folder,Status.Running).SetStudioUpdates(enable);
                            } finally { guard.ReleaseMutex(); }
                        }
                    });
                if(life) guide.LifePage();
                var choice=guide.ShowDialog(this);
                if(choice==DialogResult.Yes && state.HasPreview && !state.Playing)
                {
                    // The launcher rechecks both files and the game lock on --preview.
                    StartApp(Application.ExecutablePath,"--preview");
                    Close();
                    return;
                }
                if(choice!=DialogResult.OK) return;
            }
            if(!state.Studio || state.Playing) return;
            StartApp(Application.ExecutablePath,state.StudioAction);
            Close();
        }

        internal void ResumeAfterExit(Status current)
        {
            if(!state.Playing || current.Playing) return;
            state=current;
            RefreshStatus();
        }

        private void RefreshStatus()
        {
            if(exitWatch!=null) exitWatch.Enabled=state.Playing;
            updates.AccessibleDescription="Launcher "+state.Launcher+". "+
                (state.Paused ? "Automatic updates paused." :
                    "Signed launcher updates install the next time you open Vice Visor.")+
                " Open to update the game or build a test copy.";
            hints.SetToolTip(updates,updates.AccessibleDescription);
            string who=state.MandyInPlay ? "Mandy" : state.RegularEditor ? "Lucia" : "";
            play.Enabled=!state.Playing && !state.CharacterProblem;
            play.Text=state.Playing ? "Game running" : state.CharacterProblem ? "Check character" : "Play Vice Visor";
            play.AccessibleName=play.Text+(who=="" ? "" : " · "+who)+" · "+state.Release;
            play.AccessibleDescription=state.CharacterProblem ? "Open Mods Manager to check the Story character before playing." :
                (state.MandyInPlay ? "Start story mode with Mandy’s separate saves. " : "Start story mode with your regular saves. ")+
                (state.StoryTools ? "Press F10 or hold Menu or Options for 0.6 seconds. " : "Press F10 for the menu. ")+
                (state.RegularEditor ? "Choose Life, then Change clothes. F5 opens the full editor. " : "")+
                (state.Paused ? "Automatic updates paused." : state.SignedUpdates ?
                    "Checks for signed game updates before play." : "Open Updates to review your installation.");
            hints.SetToolTip(play,play.AccessibleDescription);
            character.AccessibleName=character.Text+(who=="" ? "" : ". Selected for Play, "+who);
            character.AccessibleDescription=state.Playing ? "Close the game before switching characters." :
                "Open the Lucia and Mandy switch. Lucia uses regular saves. Mandy starts from a copy and keeps her progress separate.";
            hints.SetToolTip(character,character.AccessibleDescription);
            localPlay.Visible=state.HasPreview && !state.UsePreview;
            localPlay.Enabled=state.HasPreview && !state.UsePreview && !state.Playing;
            localPlay.Text="Local preview  ·  "+state.Preview+"  ·  Story saves";
            localPlay.AccessibleName=localPlay.Text;
            // When Life is part of regular Play, keep the guide and avoid a second launch action.
            lifePlay.Visible=!state.StoryLife;
            lifePlay.Enabled=!state.StoryLife && !state.Playing;
            lifePlay.Text=state.Playing ? "Game running" : state.LifeAction;
            lifePlay.AccessibleName=lifePlay.Text;
            lifePlay.AccessibleDescription=state.StudioRecovery ? "Restore interrupted Studio files and play with separate story saves." :
                state.DedicatedLife && state.Studio ? "Play Vice Life with separate story saves. Start on foot or use F10, then Life. Regular Play stays separate." :
                state.Studio ? "Studio uses separate story saves. Choose F10 → Life → Change clothes. F5 opens Modmee. "+
                (state.StudioPaused ? "Updates paused." : state.StudioAuto ? "Automatic Studio updates on." : "Local Studio build.") :
                state.StudioBroken ? "Review the Studio problem. Regular saves will stay closed." :
                state.UsePreview ? localPlay.AccessibleDescription : "Build a Life preview in Updates.";
            hints.SetToolTip(lifePlay,lifePlay.AccessibleDescription);
            lifeGuide.AccessibleName="Vice Life guide";
            lifeGuide.AccessibleDescription=state.DedicatedLife ?
                "Create a character in Vice Life, earn money and find a home. Press F10 to return to Life." : state.RegularEditor ?
                "Choose Play Vice Visor, then F10 → Life → Change clothes. No character creation required." : state.Studio ?
                "Studio quick guide and automatic update settings. Press F10 for Life and F5 for Modmee. Separate saves." :
                state.StoryLife ? "Choose Play Vice Visor. Press F10 or hold Menu or Options, then choose Life." :
                "Vice Life guide. In the preview, open F10 and choose Life.";
            hints.SetToolTip(lifeGuide,lifeGuide.AccessibleDescription);
            logs.Enabled=state.HasLogs;
            mods.Enabled=state.HasMods;
            RefreshModsShortcut();
            dualStatus.AccessibleName="Dual GPU, saved mode "+state.Dual;
            dualStatus.AccessibleDescription=state.MandyInPlay ?
                "Choose Off, Test or Auto for Mandy’s separate settings. In Story mode, press F10, R, then ↓ once." : state.StoryTools ?
                "Choose Off, Test or Auto for Play Vice Visor. In Story mode, press F10, R, then ↓ once." :
                "Choose Off, Test or Auto for the next preview launch. Stable 0.3.1 ignores this setting. In the preview, press F10, R, then ↓ once.";
            hints.SetToolTip(dualStatus,dualStatus.AccessibleDescription);
            dualStatus.Enabled=!state.Playing && !state.CharacterProblem;
            // Also refresh the guide's preview availability and saved GPU mode.
            Invalidate(true);
        }

        private static void DrawLaunch(Graphics g,Tile tile,bool hot,bool life)
        {
            bool lit=tile.Enabled && (hot || tile.Focused);
            Color accent=life ? Coast.Pink : Coast.Mint;
            Color from=life ? Coast.C(lit ? 0xFFC2D6 : 0xFF94C6) : Coast.C(lit ? 0xBBFFE2 : 0x71FAD7);
            Color to=life ? Coast.C(0xFF739B) : Coast.C(0x4EDADB);
            if(!tile.Enabled) { from=Coast.C(0x23293C); to=Coast.Card; }
            using(var frame=Coast.Box(1,1,tile.Width-2,tile.Height-2,10))
            using(var fill=new LinearGradientBrush(tile.ClientRectangle,from,to,8f))
            using(var edge=new Pen(tile.Enabled ? (lit ? Coast.Light : accent) : Coast.Line,1.25f))
            {
                g.FillPath(fill,frame);
                g.DrawPath(edge,frame);
            }
            Color ink=tile.Enabled ? Coast.Ink : Coast.Soft;
            using(var mark=new SolidBrush(ink))
            {
                int x=lit ? 23 : 20;
                if(tile.Enabled)
                    for(int i=-4;i<=4;i++) g.FillRectangle(mark,x,24+i*2,3+(4-Math.Abs(i))*3,2);
                else
                {
                    g.FillRectangle(mark,x,17,4,15);
                    g.FillRectangle(mark,x+8,17,4,15);
                }
            }
            Coast.Label(g,tile.Text,tile.Width/2+7,12,18,ink,"Segoe UI Semibold",true);
        }

        private void Secondary(Graphics g,Tile tile,bool hot,Color tint)
        {
            bool lit=tile.Enabled && (hot || tile.Focused);
            Color color=tile.Enabled ? tint : Coast.Soft;
            Coast.Panel(g,1,1,tile.Width-2,tile.Height-2,8,Deck.Mix(color,lit ? 21 : 7),lit ? tint : Deck.Mix(color,30));
            string label=tile==lifeGuide ? "Vice Life guide" :
                tile==character ? (tile.Width<200 ? "Character" : "Switch character   ·   Lucia / Mandy") :
                tile==localPlay && tile.Width<200 ? "Local preview" : tile.Text;
            Coast.Label(g,label,tile.Width/2-4,8,14,
                lit ? Coast.Light : color,"Segoe UI Semibold",true);
            Coast.Label(g,"›",tile.Width-20,4,18,color);
        }

        private Tile DockItem(string name,int x,int width,string[] icon,Color tint,string hint,Action click)
        {
            var tile=Add(name,x,9,width,44,Style.Quiet,null,click);
            tile.AccessibleDescription=hint;
            hints.SetToolTip(tile,hint);
            tile.DrawArt=delegate(Graphics g,bool hot) {
                hot=tile.Enabled && (hot || tile.Focused);
                Color color=tile.Enabled ? tint : Coast.Soft;
                Coast.Panel(g,1,1,width-2,42,10,Deck.Mix(color,hot ? 23 : 8),hot ? tint : Deck.Mix(color,27));
                Arcade.Stamp(g,icon,28-icon[0].Length,22-icon.Length-(hot ? 2 : 0),2);
                Coast.Label(g,name,51,12,14,tile.Enabled ? (hot || icon==Arcade.Cup ? tint : Coast.Light) : Coast.Soft);
            };
            return tile;
        }

        private Tile Feature(string name,string caption,int x,string[] icon,int rgb,Action click)
        {
            var tile=Add(name,x,500,239,79,Style.Normal,null,click);
            tile.BackColor=Coast.Ink;
            tile.AccessibleDescription=caption;
            hints.SetToolTip(tile,caption);
            tile.DrawArt=delegate(Graphics g,bool hot) {
                hot=tile.Enabled && (hot || tile.Focused);
                var accent=tile.Enabled ? Coast.C(rgb) : Coast.Soft;
                Deck.Surface(g,tile.Width,tile.Height,accent,hot);
                Arcade.Stamp(g,icon,39-icon[0].Length,40-icon.Length-(hot ? 3 : 0),2);
                if(hot) { Deck.Glint(g,15,15,Coast.Light); Deck.Glint(g,61,59,accent); }
                Coast.Label(g,name,76,15,17,tile.Enabled ? Coast.Light : Coast.Soft);
                string detail=tile==dualStatus ? (state.Playing ? "Change in F10" : state.Dual+"   ·   Change") :
                    tile.Enabled ? caption : "Run setup to add";
                Coast.Label(g,detail,76,43,14,accent,"Segoe UI");
            };
            return tile;
        }

        internal static ProcessStartInfo ChildPlan(string path,string args="")
        {
            var plan=new ProcessStartInfo(path,args) {
                UseShellExecute=false, WorkingDirectory=Path.GetDirectoryName(path)
            };
            // Play continues the dashboard session. Leave a new dashboard
            // download staged and let the child run its regular game update.
            if(args.Length==0 && String.Equals(path,Application.ExecutablePath,StringComparison.OrdinalIgnoreCase))
                plan.EnvironmentVariables[Updates.LauncherResume]="1";
            return plan;
        }

        private void StartApp(string path,string args="")
        {
            if(!File.Exists(path)) throw new FileNotFoundException("Run the Vice Visor desktop installer again.");
            using(var process=Process.Start(ChildPlan(path,args)))
                if(process==null) throw new IOException("Could not start Vice Visor.");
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

        private void PlayCards(Graphics g)
        {
            Coast.Panel(g,24,268,488,220,16,Coast.Card,Deck.Mix(Coast.Mint,26));
            Coast.Panel(g,528,268,488,220,16,Coast.Card,Deck.Mix(Coast.Pink,33));
            Coast.Label(g,state.StoryLabel,192,284,14,state.Paused ? Coast.Peach : Coast.Mint,"Consolas");
            Coast.Label(g,"Story mode",190,303,31,Coast.Light,"Segoe UI Black");
            if(state.Engine!=null && state.Engine.ToString().Length<=8)
                Coast.Label(g,"VODKA "+state.Engine,389,316,14,Coast.Mint,"Consolas");
            Coast.Label(g,state.CharacterProblem ? "Check your selection in Mods." :
                state.MandyInPlay ? "Mandy  ·  Separate saves" :
                state.RegularEditor ? "Lucia  ·  Regular saves  ·  F5 wardrobe" :
                state.Playing ? "Close the open game to switch." :
                state.StoryTools ? "F10  ·  Hold Menu or Options for 0.6 s" :
                state.Release=="STABLE  0.3.1" ? "Main save  ·  F10 opens the menu" :
                "Your main save  ·  F10 for tools",192,347,15,Coast.Soft,"Segoe UI");
            if(!character.Visible && (!state.HasPreview || state.UsePreview))
            {
                Arcade.Stamp(g,Arcade.Shades,193,446,2);
                Coast.Label(g,state.Playing ? "Play unlocks automatically" :
                    state.RegularEditor ? "F10 → Life → Change clothes" : "F9 for live performance",
                    235,444,15,state.Playing || state.RegularEditor ? Coast.Mint : Coast.Soft);
            }
            var resident=state.Resident;
            bool returning=state.Studio && resident.Started;
            string mode=state.StudioRecovery ? "STUDIO   /   RECOVERY" :
                state.DedicatedLife && state.Studio ? "YOUR STORY   /   OWN SAVE" :
                state.Studio && state.StudioAuto ? (state.StudioPaused ? "STUDIO / OWN SAVE / PAUSED" : "STUDIO / OWN SAVE / AUTO") :
                state.Studio ? "STUDIO   /   SEPARATE SAVE" : state.StudioBroken ? "STUDIO   /   NEEDS REPAIR" :
                state.StoryLife ? "INCLUDED IN STORY MODE" :
                state.UsePreview ? "PREVIEW  /  STORY SAVES" : "LOCAL PREVIEW REQUIRED";
            string detail=returning ? String.Format("{0}  ·  Day {1}  ·  {2}",resident.Name,resident.Day,
                resident.Cash.ToString("$#,0",System.Globalization.CultureInfo.InvariantCulture)) :
                state.StudioBroken ? "Check files before playing" :
                state.DedicatedLife && !resident.Unknown ? "Create your character in game" :
                state.Studio ? (resident.Unknown ? "Check your save in F10" : "F10 to create your resident") :
                state.StoryLife && state.CharacterProblem ? "Check Story in Mods" :
                state.StoryLife ? (state.MandyInPlay ? "Use Mandy’s separate save" : "Use your regular story save") :
                state.UsePreview ? "F10 → Life  ·  Shared saves" : "Build a preview to play";
            Coast.Label(g,mode,548,284,14,Coast.Pink,"Consolas");
            Coast.Label(g,"Vice Life",546,303,31,Coast.Light,"Segoe UI Black");
            Arcade.Stamp(g,Arcade.Heart,688,319,2);
            using(var font=new Font("Segoe UI Semibold",15,GraphicsUnit.Pixel))
            {
                if(g.MeasureString(detail,font).Width>252 && returning)
                    detail=resident.Name+"  ·  Day "+resident.Day;
            }
            Coast.Label(g,detail,548,347,15,returning ? Coast.Peach : Coast.Soft);
            if(state.StoryLife) {
                Coast.Label(g,"1   Choose Play Vice Visor",548,377,15,Coast.Light);
                Coast.Label(g,"2   Open F10  →  Life",548,401,15,Coast.Mint);
            }
            var saved=g.Save();
            using(var frame=Coast.Box(822,284,178,188,10))
            using(var edge=new Pen(Deck.Mix(Coast.Pink,47),1.2f))
            {
                g.SetClip(frame,CombineMode.Intersect);
                LifePostcard.Draw(g,822,284,returning);
                g.Restore(saved);
                g.DrawPath(edge,frame);
            }
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
            Coast.Prep(g);
            g.DrawImage(panorama,0,62,W,192);
            Coast.Label(g,"O F F L I N E    /    J O E   M A R T I N",35,85,14,Coast.Mint,"Consolas");
            Wordmark(g);
            if(opening!=null) opening.Draw(g);

            PlayCards(g);
            Coast.Panel(g,24,591,992,62,14,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Shades,43,614,2);
            Coast.Label(g,"RAM",83,610,16,Coast.Light);
            Coast.Label(g,state.Total>0 ? String.Format("{0:0.#} of {1:0.#} GiB free",
                state.Available,state.Total) : "Unavailable",132,611,15,Coast.Soft);
            if(state.Total>0)
            {
                int pixels=(int)Math.Round(130*Math.Min(1,Math.Max(0,state.Available/state.Total)));
                using(var empty=new SolidBrush(Coast.Line))
                using(var free=new LinearGradientBrush(new Point(323,0),new Point(453,0),Coast.C(0x5CB8FF),Coast.Mint))
                    for(int i=0;i<13;i++)
                    {
                        int x=323+i*10,w=Math.Min(7,pixels-i*10);
                        g.FillRectangle(empty,x,616,7,12);
                        if(w>0) g.FillRectangle(free,x,616,w,12);
                    }
            }
            using(var divider=new Pen(Coast.Line))
                foreach(int x in new[]{467,752}) g.DrawLine(divider,x,605,x,640);
            Coast.Label(g,"RAM Assist",482,611,15,Coast.Light);
            Coast.Label(g,state.Ram,579,611,16,state.Ram=="Unavailable" ? Coast.Peach : Coast.Mint,"Consolas");
            Coast.Label(g,"F9",769,611,16,Coast.Mint,"Consolas");
            Coast.Label(g,"Stats",798,611,15,Coast.Soft);
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing)
            {
                if(exitWatch!=null) exitWatch.Dispose();
                if(opening!=null) opening.Dispose();
                hints.Dispose();
                panorama.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
