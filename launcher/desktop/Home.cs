using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // An optional entry point. Play starts the existing no-argument launcher
    // and exits the UI. Only the original command owns updates and game logs.
    internal sealed class Home : Form
    {
        internal const int W=1040, H=589;
        private const string Support="https://www.paypal.com/donate/?hosted_button_id=P9R2QD2ZAKKN6";
        private const string Guide="https://github.com/jthmz/Vice-Visor#low-fps-or-stutter-start-here";
        private const string Credits="https://github.com/jthmz/Vice-Visor#credits";
        private readonly string directory;
        private readonly Bitmap panorama=Coast.Panorama(false);
        private readonly Opening opening;
        private readonly Tile play,mods,logs;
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

            internal void ReadSettings(string path)
            {
                try
                {
                    var file=new FileInfo(path);
                    if(!file.Exists) return;
                    if(file.Length>1048576) throw new InvalidDataException();
                    foreach(string line in File.ReadLines(path))
                    {
                        int i=line.IndexOf('=');
                        if(i<0) continue;
                        string key=line.Substring(0,i).Trim().ToLowerInvariant();
                        if(key!="ram_assist" && key!="dual_gpu") continue;
                        string value=line.Substring(i+1).Split(';','#')[0].Trim();
                        if(value.Equals("default",StringComparison.OrdinalIgnoreCase)) value="off";
                        if(value.Length==0 || value.Length>16 || value.IndexOfAny(new[]{'\t','\0'})>=0)
                            value="Check F10";
                        value=char.ToUpperInvariant(value[0])+value.Substring(1);
                        if(key=="ram_assist") Ram=value;
                        else Dual=value;
                    }
                }
                catch(Exception) { Ram=Dual="Unavailable"; }
            }

            internal static Status Read(string folder)
            {
                var s=new Status();
                s.HasMods=File.Exists(Path.Combine(folder,"ViceVisor-Mods.exe"));
                s.HasLogs=Directory.Exists(Path.Combine(folder,"logs"));
                foreach(var proc in Process.GetProcessesByName("vodka"))
                {
                    proc.Dispose();
                    s.Playing=true;
                }
                var m=new Memory();
                m.size=(uint)Marshal.SizeOf(m);
                if(GlobalMemoryStatusEx(ref m))
                {
                    s.Total=m.total/1073741824.0;
                    s.Available=m.available/1073741824.0;
                }
                string local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
                s.ReadSettings(Path.Combine(local,@"larp\data\7952987A\settings.ini"));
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
            play=Add("Play Vice Visor",211,349,181,54,Style.Accent,"\uE768",delegate {
                StartApp(Application.ExecutablePath);
                Close();
            });
            AcceptButton=play;
            mods=Add("Mods Manager",403,349,166,54,Style.Normal,"\uE7B8",
                delegate { StartApp(Path.Combine(directory,"ViceVisor-Mods.exe")); });
            Add("Runtime",363,12,113,38,Style.Quiet,"\uE713",delegate {
                using(var panel=new RuntimePanel(directory)) panel.ShowDialog(this);
            });
            Add("Credits",484,12,104,38,Style.Quiet,"\uEB51",delegate { Open(Credits); });
            logs=Add("Logs",596,12,88,38,Style.Quiet,"\uED25",
                delegate { Open(Path.Combine(directory,"logs")); });
            Add("FPS guide",694,12,125,38,Style.Quiet,"\uE8A7",delegate { Open(Guide); });
            Add("Buy Joe a coffee",840,12,173,38,Style.Coffee,null,delegate { Open(Support); });
            Controls.Add(new Cover(directory,fixture) { Bounds=new Rectangle(47,297,146,210) });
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
            logs.Enabled=state.HasLogs;
            mods.Enabled=state.HasMods;
            Invalidate();
        }

        private void StartApp(string path)
        {
            if(!File.Exists(path)) throw new FileNotFoundException("Run the Vice Visor desktop installer again.");
            using(var process=Process.Start(new ProcessStartInfo(path) {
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
            Coast.Panel(g,211,y,51,30,6,Coast.C(0x1C2135),Coast.C(0x38415A));
            Coast.Label(g,key,237,y+4,16,tint,"Consolas",true);
            Coast.Label(g,help,275,y+4,15,Coast.Light,"Segoe UI");
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
            Coast.Prep(g);
            Mascot.Draw(g,24,6,48,state.Playing ? 1 : 0);
            Coast.Label(g,"Vice Visor",86,16,21,Coast.Light);
            Coast.Label(g,"Launcher",204,18,18,Coast.Soft,"Segoe UI");
            g.DrawImage(panorama,0,62,W,192);
            Coast.Label(g,"O F F L I N E    /    S T O R Y   M O D E",35,85,14,Coast.Mint,"Consolas");
            Wordmark(g);
            if(opening!=null) opening.Draw(g);

            Coast.Panel(g,24,271,569,263,16,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Cartridge,211,299,2);
            Coast.Label(g,"Story mode",252,291,23,Coast.Light);
            Coast.Label(g,"VODKA",514,298,15,Coast.Soft,"Consolas");
            using(var divider=new Pen(Coast.Line)) g.DrawLine(divider,211,422,569,422);
            Key(g,"F9","FPS, frame times and memory",438,Coast.Mint);
            Key(g,"F10","Performance, Garage and story controls",483,Coast.Pink);
            Coast.Panel(g,618,271,398,263,16,Coast.Card,Coast.Line);
            using(var divider=new Pen(Coast.Line)) g.DrawLine(divider,642,422,992,422);
            Arcade.Stamp(g,Arcade.Shades,642,304,2);
            Coast.Label(g,"System RAM",688,291,23,Coast.Light);
            Coast.Label(g,state.Total>0 ? String.Format("{0:0.#} GiB available   /   {1:0.#} GiB total",
                state.Available,state.Total) : "Memory reading unavailable",642,343,16,Coast.Light);
            Coast.Panel(g,642,384,350,8,4,Coast.Line,Coast.Line);
            if(state.Total>0 && state.Available>0)
            {
                int pixels=(int)Math.Round(350*Math.Min(1,state.Available/state.Total));
                if(pixels>=8) Coast.Panel(g,642,384,pixels,8,4,Coast.Mint,Coast.Mint);
            }
            Coast.Label(g,"RAM Assist",642,442,15,Coast.Light);
            Coast.Label(g,state.Ram,818,442,16,Coast.Mint,"Consolas");
            Coast.Label(g,"Dual GPU",642,487,15,Coast.Light);
            Coast.Label(g,state.Dual,818,487,16,Coast.Peach,"Consolas");
            Coast.Label(g,"JOE MARTIN   /   VICE VISOR",26,554,13,Coast.Soft,"Consolas");
            Coast.Label(g,"Saved settings   ·   Edit in F10",799,551,14,Coast.Soft,"Segoe UI");
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing)
            {
                if(opening!=null) opening.Dispose();
                panorama.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
