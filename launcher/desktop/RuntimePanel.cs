using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Threading;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // The scan never executes vodka.exe. Each kind of write has its own
    // explicit action. Stable updates use the original signed-pair updater.
    internal sealed class RuntimePanel : Form
    {
        private readonly string home;
        private readonly Tile files,builds,install,profile,refresh,update,source,build,output;
        private readonly Tile optional;
        private readonly Tile[] actions=new Tile[9];
        private readonly Label note;
        private readonly ToolTip hints=new ToolTip { AutoPopDelay=18000 };
        private RuntimeFiles.Row[] rows=new RuntimeFiles.Row[0];
        private bool busy,showBuilds;
        private readonly bool preview;
        private string installed="Checking installed files…";

        internal RuntimePanel(string directory,RuntimeFiles.Row[] sample=null)
        {
            home=directory;
            preview=sample!=null;
            Text="Vice Visor   /   Runtime";
            Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            StartPosition=FormStartPosition.CenterParent;
            BackColor=Coast.Ink;
            ClientSize=new Size(834,642);
            FormBorderStyle=FormBorderStyle.FixedSingle;
            MaximizeBox=false;
            DoubleBuffered=true;
            AutoScaleMode=AutoScaleMode.None;
            var area=Screen.PrimaryScreen.WorkingArea;
            if(!preview && (Width>area.Width || Height>area.Height))
            {
                AutoScroll=true;
                AutoScrollMinSize=new Size(834,642);
                Size=new Size(Math.Min(Width+20,area.Width),Math.Min(Height+20,area.Height));
            }

            files=Add("Runtime files",429,18,163,38,Style.Option,delegate { Page(false); });
            builds=Add("Updates & builds",598,18,208,38,Style.Option,delegate { Page(true); });
            install=Add("Install missing",28,83,205,44,Style.Accent,delegate { Install(-1); });
            profile=Add("NVIDIA profile",242,83,185,44,Style.Normal,Profile);
            optional=Add("Include optional",452,83,193,44,Style.Toggle,ToggleOptional);
            refresh=Add("Check files",666,83,140,44,Style.Normal,Scan);
            hints.SetToolTip(profile,"Apply VODKA’s NVIDIA shader heap setting. Windows may ask for administrator approval.");
            hints.SetToolTip(install,"Fill gaps in the standard packages. Include optional adds both optional packages.");
            for(int i=0;i<actions.Length;i++)
            {
                int index=i;
                actions[i]=Add("Install",679,159+i*43,111,32,Style.Normal,delegate {
                    var row=rows[index];
                    if(row.CanInstall) Install(row.Index);
                    else MessageBox.Show(this,row.Detail,row.Name,MessageBoxButtons.OK,MessageBoxIcon.Information);
                });
                actions[i].BackColor=Coast.Card;
            }

            update=Add("Update stable",51,224,192,43,Style.Accent,UpdatePair);
            source=Add("Get source",52,456,156,43,Style.Normal,delegate {
                Open("https://github.com/jthmz/Vice-Visor/archive/refs/heads/main.zip");
            });
            build=Add("Build from folder",220,456,202,43,Style.Accent,Build);
            output=Add("Builds folder",435,456,169,43,Style.Normal,delegate {
                Open(Path.Combine(home,"builds"));
            });
            update.BackColor=source.BackColor=build.BackColor=output.BackColor=Coast.Card;
            note=new Label { Bounds=new Rectangle(30,557,774,72), ForeColor=Coast.Soft,
                Font=new Font("Segoe UI",14,GraphicsUnit.Pixel), UseMnemonic=false, AutoEllipsis=true };
            Controls.Add(note);
            if(preview) { rows=sample; installed="Local preview"; }
            Page(false);
            if(!preview) Shown+=delegate { Scan(); };
        }

        internal void Page(bool second)
        {
            showBuilds=second;
            files.Selected=!second;
            builds.Selected=second;
            Report(second ? "Only the signed update can replace the installed pair. Build output stays separate."
                : "A file check reads local hashes only. Optional files have individual install buttons.");
            ControlsState();
        }

        private void ControlsState()
        {
            foreach(Control c in Controls) c.Enabled=!busy || c==note;
            optional.Visible=install.Visible=profile.Visible=refresh.Visible=!showBuilds;
            update.Visible=source.Visible=build.Visible=output.Visible=showBuilds;
            output.Enabled=!busy && (preview || Directory.Exists(Path.Combine(home,"builds")));
            bool missing=false;
            for(int i=0;i<actions.Length;i++)
            {
                var button=actions[i];
                button.Visible=!showBuilds && i<rows.Length;
                if(i>=rows.Length) continue;
                var row=rows[i];
                missing|=row.CanInstall && (!row.Optional || optional.Selected);
                button.Text=row.CanInstall ? "Install" : "Details";
                button.AccessibleName=button.Text+"   "+row.Name+"   "+row.Status;
                hints.SetToolTip(button,row.Detail);
            }
            install.Enabled=!busy && missing;
            install.Text=optional.Selected ? "Install all missing" : "Install missing";
            Invalidate(true);
        }

        private Tile Add(string title,int x,int y,int w,int h,Style style,Action click)
        {
            var b=new Tile(title,x,y,w,h,style,delegate {
                if(busy || preview) return;
                try { click(); } catch(Exception ex) { Report(ex.Message,true); }
            }) { BackColor=Coast.Ink };
            Controls.Add(b);
            return b;
        }

        private static void Open(string path)
        {
            using(Process.Start(new ProcessStartInfo(path) { UseShellExecute=true })) { }
        }

        private bool Confirm(string question)
        {
            return MessageBox.Show(this,question,Text,MessageBoxButtons.YesNo,MessageBoxIcon.Question,
                MessageBoxDefaultButton.Button2)==DialogResult.Yes;
        }

        private void Report(string text,bool problem=false)
        {
            note.ForeColor=problem ? Coast.Pink : Coast.Soft;
            note.Text=text;
            hints.SetToolTip(note,text);
        }

        private void Run(string message,Func<Action<string>,string> task)
        {
            busy=true;
            ControlsState();
            Report(message);
            var worker=new BackgroundWorker { WorkerReportsProgress=true };
            worker.ProgressChanged+=delegate(object sender,ProgressChangedEventArgs e) { Report((string)e.UserState); };
            worker.DoWork+=delegate(object sender,DoWorkEventArgs e) {
                e.Result=task(delegate(string msg) { worker.ReportProgress(0,msg); });
            };
            worker.RunWorkerCompleted+=delegate(object sender,RunWorkerCompletedEventArgs e) {
                try
                {
                    busy=false;
                    ControlsState();
                    if(e.Error!=null) Report(e.Error.GetBaseException().Message,true);
                    else Report((string)e.Result);
                }
                finally { worker.Dispose(); }
            };
            worker.RunWorkerAsync();
        }

        private void Scan() { LoadFiles(false,-1); }
        private void ToggleOptional() { optional.Selected=!optional.Selected; ControlsState(); }
        private void Install(int index) { LoadFiles(true,index); }

        private void LoadFiles(bool write,int index)
        {
            bool all=optional.Selected;
            Run(write ? "Installing and verifying missing files…" : "Checking SHA-256 hashes…",delegate(Action<string> progress) {
                var found=write ? RuntimeFiles.Install(home,index,all) : RuntimeFiles.Scan(home);
                int ok=0,issues=0;
                foreach(var item in found)
                {
                    if(item.Ready) ok++;
                    else if(!item.Optional || item.Status=="Failed") issues++;
                }
                // Publish a complete, immutable result. Only the UI thread
                // changes which rows are painted.
                string state;
                try {
                    string dir=Path.GetDirectoryName(RuntimeFiles.Runner(home));
                    state=Updates.ForDesktop(dir,home,Playing).InstalledState();
                } catch(Exception) { state="Could not verify installed pair"; }
                Invoke((Action)delegate { rows=found; installed=state; });
                return String.Format("{0} of {1} packages verified. {2}",ok,found.Length,issues>0 ?
                    "Check the highlighted rows. Custom files stay in place." :
                    "The standard packages are ready. The NVIDIA profile is a separate action.");
            });
        }

        private static bool Playing()
        {
            var items=Process.GetProcessesByName("vodka");
            foreach(var p in items) p.Dispose();
            return items.Length>0;
        }

        private string Idle(Func<string,string> operation)
        {
            bool first;
            using(var guard=new Mutex(true,@"Local\ViceVisor.OfflineLaunch",out first))
            {
                if(!first || Playing()) throw new IOException("Close VODKA and wait for any other install to finish.");
                string exe=RuntimeFiles.Runner(home);
                if(!File.Exists(exe)) throw new FileNotFoundException("Missing vodka.exe. Check the active runtime first.");
                return operation(exe);
            }
        }

        private void UpdatePair()
        {
            if(!Confirm("Check GitHub for a newer signed stable release and install it if available?\n\nThis updates vodka.exe and ViceVisor.asi together. Local rebuilds are protected by the updater.")) return;
            Run("Checking the signed stable release…",delegate(Action<string> progress) {
                return Idle(delegate(string exe) {
                    var updater=Updates.ForDesktop(Path.GetDirectoryName(exe),home,Playing);
                    string result=updater.Refresh(true);
                    string state=updater.InstalledState();
                    Invoke((Action)delegate { installed=state; });
                    return result.StartsWith("Current version ") ? "Latest release on GitHub is "+result.Substring(16) : result;
                });
            });
        }

        private void Build()
        {
            using(var picker=new FolderBrowserDialog { Description="Choose the trusted Vice Visor source folder containing Cargo.toml", ShowNewFolderButton=false })
            {
                if(picker.ShowDialog(this)!=DialogResult.OK) return;
                string folder=picker.SelectedPath;
                SourceBuild.Validate(folder);
                if(!Confirm("Build the runner and story plugin from this folder?\n\n"+folder+
                    "\n\nBuilding executes code and scripts from this folder and can download dependencies. Only use source you trust. The output stays in a separate builds folder.")) return;
                Run("Starting the local build…",delegate(Action<string> progress) {
                    return "Build complete. The installed files are unchanged.\r\n"+SourceBuild.Build(folder,home,progress);
                });
            }
        }

        internal static string ProfileResult(int code)
        {
            if(code==0) return "The NVIDIA shader heap setting is in place for the next start.";
            if(code==3) return "No applicable NVIDIA driver profile was found.";
            if(code==2) return "Windows administrator approval is needed for the NVIDIA profile.";
            return "VODKA could not apply the NVIDIA profile. Exit code "+code+".";
        }

        private void Profile()
        {
            string selected=RuntimeFiles.Runner(home);
            if(!Confirm("Apply VODKA’s NVIDIA shader heap setting?\n\n"+selected+
                "\n\nThis uses the runner’s nvprofile command. It changes the persistent driver profile for vodka.exe and may ask for Windows administrator approval. Only continue if you trust this runner.")) return;
            Run("Applying the VODKA profile…",delegate(Action<string> progress) {
                return Idle(delegate(string exe) {
                    if(!String.Equals(exe,selected,StringComparison.OrdinalIgnoreCase))
                        throw new IOException("Active runtime changed. Check the runner and try again.");
                    int code=ApplyProfile(exe,false);
                    if(code==2)
                    {
                        try { code=ApplyProfile(exe,true); }
                        catch(Win32Exception e) { if(e.NativeErrorCode==1223) return "Administrator approval cancelled."; throw; }
                    }
                    return ProfileResult(code);
                });
            });
        }

        private static int ApplyProfile(string exe,bool elevate)
        {
            var info=new ProcessStartInfo(exe,"nvprofile") { WorkingDirectory=Path.GetDirectoryName(exe),
                UseShellExecute=elevate, CreateNoWindow=true, WindowStyle=ProcessWindowStyle.Hidden };
            if(elevate) info.Verb="runas";
            using(var child=Process.Start(info))
            {
                if(child==null) throw new IOException("The profile command did not start.");
                child.WaitForExit();
                return child.ExitCode;
            }
        }

        protected override void OnFormClosing(FormClosingEventArgs e)
        {
            if(busy && e.CloseReason==CloseReason.UserClosing) e.Cancel=true;
            base.OnFormClosing(e);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            g.TranslateTransform(AutoScrollPosition.X,AutoScrollPosition.Y);
            Coast.Prep(g);
            Mascot.Draw(g,25,12,49,busy ? 2 : 0);
            Coast.Label(g,"VODKA",89,21,22,Coast.Light);
            Coast.Label(g,"/   Vice Visor",184,23,19,Coast.Soft,"Segoe UI");
            if(showBuilds)
            {
                Coast.Panel(g,28,87,778,206,16,Coast.Card,Coast.Line);
                Coast.Panel(g,28,312,778,216,16,Coast.Card,Coast.Line);
                Arcade.Stamp(g,Arcade.Cartridge,52,116,2);
                Coast.Label(g,"Signed stable update",94,107,23,Coast.Light);
                Coast.Label(g,installed,278,235,16,Coast.Peach,"Consolas");
                Coast.Label(g,"Check GitHub Releases for a newer runner and story plugin. Vice Visor verifies",52,153,16,Coast.Soft,"Segoe UI");
                Coast.Label(g,"the signature and both file hashes before installing. Your saves stay in place.",52,179,16,Coast.Soft,"Segoe UI");
                Arcade.Stamp(g,Arcade.Shades,52,350,2);
                Coast.Label(g,"Build a preview",98,338,23,Coast.Light);
                Coast.Label(g,"Extract the source ZIP or use a trusted checkout. Choose its folder to build both files.",52,382,16,Coast.Soft,"Segoe UI");
                Coast.Label(g,"Requires Rust, MSVC, the Windows SDK and DXC. The first build can take several minutes.",52,409,16,Coast.Soft,"Segoe UI");
                return;
            }
            Coast.Panel(g,28,148,778,394,14,Coast.Card,Coast.Line);
            for(int i=0;i<rows.Length && i<actions.Length;i++)
            {
                var row=rows[i];
                int y=164+i*43;
                if(i>0) using(var line=new Pen(Coast.Line)) g.DrawLine(line,47,y-11,787,y-11);
                string text=row.Name+(row.Optional && row.Name.IndexOf("optional",StringComparison.OrdinalIgnoreCase)<0 ? "  ·  optional" : "");
                Coast.Label(g,text,48,y,15,Coast.Light,"Segoe UI");
                Coast.Label(g,row.Status,538,y,15,row.Ready ? Coast.Mint : row.CanInstall ? Coast.Peach : Coast.Pink);
            }
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing) hints.Dispose();
            base.Dispose(disposing);
        }
    }
}
