using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Security.Cryptography;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows.Forms;

namespace ViceVisorMods
{
    // An owned modal with native focus, Enter/Escape and text controls. Keep
    // cancellation as the default, including when the path field has focus.
    internal sealed class RuntimePrompt : Form
    {
        private readonly Bitmap skyline=Coast.Panorama(false);
        private readonly Font copy=new Font("Segoe UI",16,GraphicsUnit.Pixel);
        private readonly Font small=new Font("Segoe UI Semibold",14,GraphicsUnit.Pixel);
        private readonly string heading;
        private readonly int footer;

        internal static RuntimePrompt ForUpdate(bool recovery,string installed)
        {
            if(recovery)
                return new RuntimePrompt("Recover your files?","Recover files",
                    "Restore VODKA and the plugin after an interrupted update.\n\nYour automatic update preference will stay the same.");
            bool unknown=installed=="No signed receipt" || installed=="Could not verify installed pair";
            bool custom=installed.StartsWith("Local files differ from ",StringComparison.Ordinal);
            string note=unknown ? "Your installed version is unverified. Updating may replace local changes to both files." :
                custom ? "This PC has a custom build. Vice Visor won’t overwrite files that differ from your last signed update." :
                "Your saves and settings stay in place.";
            return new RuntimePrompt("Update Vice Visor?","Install update",
                "Vice Visor will verify the latest stable release again and install VODKA and the plugin together.\n\n"+note,
                null,unknown || custom);
        }

        internal static RuntimePrompt ForBuild(string folder)
        {
            return new RuntimePrompt("Build a test copy?","Start build",
                "Build VODKA and the plugin in a separate folder. You’ll need Rust, MSVC, the Windows SDK and DXC.\n\nOnly use source you trust. Building runs its code and scripts and may download dependencies.",folder,true);
        }

        internal RuntimePrompt(string title,string action,string message,string path=null,bool warning=false)
        {
            heading=title;
            Text="Vice Visor   /   "+title;
            AccessibleName=Text;
            AccessibleDescription=message;
            StartPosition=FormStartPosition.CenterParent;
            FormBorderStyle=FormBorderStyle.None;
            ShowInTaskbar=false;
            MaximizeBox=MinimizeBox=false;
            DoubleBuffered=true;
            // Like the dashboard tiles, the art and type use logical pixels.
            AutoScaleMode=AutoScaleMode.None;
            BackColor=Coast.Card;
            int width=552, y=128;
            const int inset=28;
            int column=width-2*inset;
            string[] parts=message.Split(new[]{"\n\n"},2,StringSplitOptions.None);
            y=Paragraph(parts[0],inset,y,column,copy,Coast.Light);
            if(path!=null)
            {
                // Wrap the full path, including components with no whitespace.
                var value=new TextBox { ReadOnly=true,Multiline=true,WordWrap=true,BorderStyle=BorderStyle.FixedSingle,
                    BackColor=Coast.Ink,ForeColor=Coast.Soft,Font=small,
                    Bounds=new Rectangle(inset,y+13,column,26),AccessibleName="Selected path",
                    Text=path,TabIndex=2 };
                Controls.Add(value);
                int lines=1+value.GetLineFromCharIndex(Math.Max(0,path.Length-1));
                if(lines>4) value.ScrollBars=ScrollBars.Vertical;
                value.Height=6+small.Height*Math.Min(4,lines);
                y=value.Bottom;
            }
            if(parts.Length==2)
                y=Paragraph(parts[1],inset,y+13,column,small,warning ? Coast.Peach : Coast.Mint);
            footer=y+23;
            int buttonWidth=Math.Max(172,TextRenderer.MeasureText(action,copy).Width+28);
            var cancel=new Tile("Cancel",width-inset-buttonWidth-122,footer+17,110,43,Style.Normal,delegate { })
                { DialogResult=DialogResult.Cancel,BackColor=Coast.Card,TabIndex=0 };
            var proceed=new Tile(action,width-inset-buttonWidth,footer+17,buttonWidth,43,Style.Accent,delegate { })
                { DialogResult=DialogResult.OK,BackColor=Coast.Card,UseMnemonic=false,
                  AccessibleName=action,TabIndex=1 };
            Controls.Add(cancel);
            Controls.Add(proceed);
            CancelButton=AcceptButton=cancel;
            ActiveControl=cancel;
            ClientSize=new Size(width,footer+80);
            using(var outer=Coast.Box(0,0,Width,Height,16)) Region=new Region(outer);
        }

        private int Paragraph(string text,int x,int y,int width,Font font,Color color)
        {
            var label=new Label { Text=text,Font=font,ForeColor=color,UseMnemonic=false,
                AutoSize=true,MaximumSize=new Size(width,0),Location=new Point(x,y) };
            Controls.Add(label);
            return label.Bottom;
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            base.OnPaint(e);
            var g=e.Graphics;
            Coast.Prep(g);
            g.InterpolationMode=InterpolationMode.HighQualityBicubic;
            g.DrawImage(skyline,0,0,Width,106);
            using(var shadow=new LinearGradientBrush(new Point(0,0),new Point(385,0),Coast.Ink,Color.Transparent))
                g.FillRectangle(shadow,0,0,385,106);
            Coast.Label(g,"V I C E   V I S O R",30,20,14,Coast.Mint,"Consolas");
            float size=27;
            using(var font=new Font("Segoe UI Semibold",size,GraphicsUnit.Pixel))
                size*=Math.Min(1f,302f/g.MeasureString(heading,font).Width);
            Coast.Label(g,heading,28,42+(27-size)*.5f,size,Coast.Light);
            Mascot.Draw(g,Width-91,23,77,0);
            using(var divider=new Pen(Coast.Line)) g.DrawLine(divider,29,footer,Width-29,footer);
            Coast.Panel(g,30,footer+27,40,22,5,Coast.Ink,Coast.Line);
            Coast.Label(g,"ESC",50,footer+30,13,Coast.Soft,"Consolas",true);
            Coast.Label(g,"Go back",80,footer+28,14,Coast.Soft,"Segoe UI");
            using(var shape=Coast.Box(1,1,Width-2,Height-2,16))
            using(var edge=new Pen(Coast.C(0x4D526E),1.5f)) g.DrawPath(edge,shape);
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing) { skyline.Dispose(); copy.Dispose(); small.Dispose(); }
            base.Dispose(disposing);
        }
    }

    // A downloaded snapshot is remembered by its generated name, never by
    // an arbitrary path from disk. User-picked folders last one session only.
    internal sealed class SourceChoice
    {
        internal string Folder,Commit,Result;
        internal Version Engine;
        internal bool NeedsBuild { get { return String.IsNullOrEmpty(Result); } }

        private static Version Parse(string value)
        {
            Version v;
            return Version.TryParse(value,out v) && v.Build>=0 && v.Revision<0 &&
                v.ToString()==value && value.Length<=16 ? v : null;
        }

        private static string[] Lines(string file,int limit)
        {
            SourceBuild.CheckPath(file);
            var info=new FileInfo(file);
            return info.Exists && info.Length>0 && info.Length<=limit ? File.ReadAllLines(file) : new string[0];
        }

        private static bool Matches(string path,string hash,long limit)
        {
            SourceBuild.CheckPath(path);
            if(!Regex.IsMatch(hash,@"\A[A-Fa-f0-9]{64}\z")) return false;
            using(var s=File.OpenRead(path))
            using(var sha=SHA256.Create())
                return s.Length>0 && s.Length<=limit &&
                    String.Equals(BitConverter.ToString(sha.ComputeHash(s)).Replace("-",""),hash,StringComparison.OrdinalIgnoreCase);
        }

        // This label is informational only. It is never a signature, an
        // authorization to replace files, or a reason to skip an update check.
        internal static Version ActiveEngine(string home,string runner)
        {
            try {
                string[] lines=Lines(Path.Combine(home,"engine-version.txt"),256);
                if(lines.Length!=3) return null;
                Version engine=Parse(lines[0]);
                if(engine!=null && Matches(runner,lines[1],134217728) &&
                    Matches(Path.Combine(Path.GetDirectoryName(runner),@"mods\ViceVisor.asi"),lines[2],33554432))
                    return engine;
            } catch(IOException) { }
              catch(UnauthorizedAccessException) { }
            return null;
        }

        // Cargo's workspace version and the VODKA engine version are distinct.
        internal static Version SourceEngine(string folder)
        {
            bool package=false;
            foreach(string line in Lines(Path.Combine(folder,@"apps\larp\Cargo.toml"),65536))
            {
                if(line.TrimStart().StartsWith("[")) package=line.Trim()=="[package]";
                if(!package) continue;
                Match match=Regex.Match(line,"^\\s*version\\s*=\\s*\"([0-9.]+)\"\\s*(?:#.*)?$");
                if(match.Success) return Parse(match.Groups[1].Value);
            }
            return null;
        }

        internal static SourceChoice From(string folder,string commit=null)
        {
            SourceBuild.Validate(folder);
            return new SourceChoice { Folder=folder,Commit=commit,Engine=SourceEngine(folder) };
        }

        internal static SourceChoice Load(string home)
        {
            string[] lines=Lines(Path.Combine(home,@"sources\selection.txt"),256);
            if(lines.Length!=3 || !Regex.IsMatch(lines[0],@"\A[0-9a-f]{40}\z") ||
                !Regex.IsMatch(lines[1],@"\A"+lines[0].Substring(0,12)+"-[0-9a-f]{12}\\z")) return null;
            SourceChoice choice;
            // A source folder can be moved or edited after the download.
            // Forget invalid selections so Update source can fetch a fresh copy.
            try { choice=From(Path.Combine(home,"sources",lines[1]),lines[0]); }
            catch(IOException) { return null; }
            catch(InvalidDataException) { return null; }
            catch(UnauthorizedAccessException) { return null; }
            if(Regex.IsMatch(lines[2],@"\A[0-9]{8}-[0-9]{6}-[0-9a-f]{10}\z"))
            {
                string result=Path.Combine(home,"builds",lines[2]);
                SourceBuild.CheckPath(result);
                if(File.Exists(Path.Combine(result,"vodka.exe")) && File.Exists(Path.Combine(result,@"mods\ViceVisor.asi")))
                    choice.Result=result;
            }
            return choice;
        }

        internal void Save(string home)
        {
            if(Commit==null) return;
            string target=Path.Combine(home,@"sources\selection.txt");
            SourceBuild.CheckPath(target);
            string tmp=target+"."+Guid.NewGuid().ToString("N")+".tmp";
            try {
                using(var writer=new StreamWriter(new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)))
                {
                    writer.WriteLine(Commit);
                    writer.WriteLine(Path.GetFileName(Folder));
                    writer.WriteLine(String.IsNullOrEmpty(Result) ? "" : Path.GetFileName(Result));
                }
                if(File.Exists(target)) File.Replace(tmp,target,null);
                else File.Move(tmp,target);
            } finally { if(File.Exists(tmp)) File.Delete(tmp); }
        }
    }

    // The scan never executes vodka.exe. Each kind of write has its own
    // explicit action. Stable updates use the original signed-pair updater.
    internal sealed class RuntimePanel : Form
    {
        internal bool StartOnUpdates { get; set; }
        private readonly string home;
        private readonly Tile files,updates,install,profile,refresh,optional;
        private readonly Tile update,choose,source,build,output;
        private readonly Tile[] actions=new Tile[RuntimeFiles.Catalog.Length];
        private readonly Label note;
        private readonly TextBox activity;
        private readonly ToolTip hints=new ToolTip { AutoPopDelay=18000 };
        private Bitmap panorama;
        private RuntimeFiles.Row[] rows=new RuntimeFiles.Row[0];
        private bool busy,showUpdates,paused;
        private readonly bool preview;
        private string installed="Could not verify installed pair";
        private Version activeEngine;
        private SourceChoice choice;

        internal RuntimePanel(string directory,RuntimeFiles.Row[] sample=null,bool samplePaused=false)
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

            files=Add("Runtime files",477,18,163,38,Style.Option,delegate { Page(false); },true);
            updates=Add("Updates",648,18,158,38,Style.Option,delegate { Page(true); },true);
            files.Glyph="\uE8B7";
            updates.Glyph="\uE895";
            hints.SetToolTip(updates,"Update Vice Visor or build a separate copy from source.");
            install=Add("Install missing",28,116,197,41,Style.Accent,delegate { Install(-1); });
            install.Glyph="\uE896";
            optional=Add("Include extras",240,116,160,41,Style.Toggle,ToggleOptional,true);
            refresh=Add("Check again",477,116,153,41,Style.Normal,Scan);
            refresh.Glyph="\uE72C";
            profile=Add("NVIDIA profile",638,116,168,41,Style.Normal,Profile);
            profile.Glyph="\uE713";
            hints.SetToolTip(profile,"Optional. Apply VODKA’s NVIDIA shader heap setting. Windows may ask for administrator approval.");
            hints.SetToolTip(install,"Only missing files are installed. Existing files stay in place.");
            hints.SetToolTip(optional,"Add both optional DLSS packages to the next install.");
            hints.SetToolTip(refresh,"Check local files again without downloading anything.");
            for(int i=0;i<actions.Length;i++)
            {
                int index=i;
                actions[i]=Add("Install",679,179+i*40,111,31,Style.Normal,delegate {
                    var row=rows[index];
                    if(row.CanInstall) Install(row.Index);
                    else MessageBox.Show(this,row.Detail,row.Name,MessageBoxButtons.OK,MessageBoxIcon.Information);
                });
                actions[i].BackColor=Coast.Card;
            }

            update=Add("Check for updates",50,164,211,41,Style.Accent,CheckUpdates);
            update.Glyph="\uE72C";
            source=Add("Update source",50,359,190,43,Style.Normal,FetchSource);
            source.Glyph="\uE896";
            hints.SetToolTip(source,"Download a separate snapshot of Vice Visor main. No files are built or installed.");
            choose=Add("Choose folder",251,359,175,43,Style.Normal,Choose);
            choose.Glyph="\uE8B7";
            hints.SetToolTip(choose,"Use a local Vice Visor source folder for this session.");
            build=Add("Build",437,359,144,43,Style.Accent,Build);
            build.Glyph="\uE90F";
            output=Add("Open builds",592,359,192,43,Style.Normal,delegate {
                Open(Path.Combine(home,"builds"));
            });
            output.Glyph="\uE8DA";
            update.BackColor=choose.BackColor=source.BackColor=build.BackColor=output.BackColor=Coast.Card;
            activity=new TextBox { Bounds=new Rectangle(48,479,738,128), ReadOnly=true,
                BackColor=Coast.Card, ForeColor=Coast.Light, BorderStyle=BorderStyle.None,
                Font=new Font("Consolas",14,GraphicsUnit.Pixel),Multiline=true,WordWrap=true,
                AccessibleName="Update and build activity", MaxLength=65536 };
            Controls.Add(activity);
            note=new Label { Bounds=new Rectangle(32,556,770,72), ForeColor=Coast.Soft,
                Font=new Font("Segoe UI",14,GraphicsUnit.Pixel), UseMnemonic=false, AutoEllipsis=true };
            Controls.Add(note);
            if(preview) { rows=sample; installed="Verified stable 0.3.1"; paused=samplePaused; }
            Page(false);
            Load+=delegate {
                if(!preview)
                {
                    try { choice=SourceChoice.Load(home); }
                    catch(Exception) { Log("Saved source is unavailable. Update source or choose a folder."); }
                }
                if(StartOnUpdates) Page(true);
            };
            if(!preview) Shown+=delegate { Scan(); };
        }

        private void Page(bool second)
        {
            showUpdates=second;
            files.Selected=!second;
            updates.Selected=second;
            if(!preview) paused=File.Exists(Path.Combine(home,"updates-off"));
            if(second && panorama==null) panorama=Coast.Panorama(false);
            if(second && activity.TextLength==0)
            {
                Log("Check for updates to find the latest signed release. You can review it before installing.");
                Log("For a test copy, choose Update source to download from GitHub, then Build.");
                if(choice!=null) Log("Selected source: "+choice.Folder);
                if(paused) Log("To resume automatic updates, remove the updates-off file in "+home+".");
            }
            if(!second) Report(FileHint(rows));
            ControlsState();
        }

        private void ControlsState()
        {
            foreach(Control c in Controls) c.Enabled=!busy || c==note || c==activity;
            optional.Visible=install.Visible=profile.Visible=refresh.Visible=note.Visible=!showUpdates;
            activity.Visible=update.Visible=choose.Visible=source.Visible=build.Visible=output.Visible=showUpdates;
            // The updater can recover an interrupted install even when updates are paused.
            bool canRecover=installed=="Recovery pending";
            update.Enabled=!busy && (!paused || canRecover);
            update.Text=canRecover ? "Recover files" : paused ? "Updates paused" : "Check for updates";
            update.AccessibleDescription=installed;
            hints.SetToolTip(update,canRecover ? "Restore the previous installation." :
                "Verify a signed stable release. Installation requires confirmation.");
            build.Enabled=!busy && choice!=null;
            build.AccessibleDescription=choice==null ? "Choose a folder or update source first." :
                (choice.NeedsBuild ? "Ready to build. " : "Build again. ")+choice.Folder;
            hints.SetToolTip(build,build.AccessibleDescription);
            output.Enabled=!busy && (preview || Directory.Exists(Path.Combine(home,"builds")));
            bool missing=false;
            for(int i=0;i<actions.Length;i++)
            {
                var button=actions[i];
                button.Visible=!showUpdates && i<rows.Length;
                if(i>=rows.Length) continue;
                var row=rows[i];
                missing|=row.CanInstall && (!row.Optional || optional.Selected);
                button.Text=row.CanInstall ? "Install" : "Details";
                button.AccessibleName=button.Text+"   "+row.Name+"   "+row.Status;
                hints.SetToolTip(button,row.Name+"\r\n"+row.Detail);
            }
            install.Enabled=!busy && missing;
            optional.AccessibleName="Include extras, "+(optional.Selected ? "on" : "off");
            install.Text=optional.Selected ? "Install all missing" : "Install missing";
            Invalidate(true);
        }

        private Tile Add(string title,int x,int y,int w,int h,Style style,Action click,bool navigation=false)
        {
            var b=new Tile(title,x,y,w,h,style,delegate {
                if(busy || (preview && !navigation)) return;
                try { click(); } catch(Exception ex) { Report(ex.Message,true); }
            }) { BackColor=Coast.Ink };
            Controls.Add(b);
            return b;
        }

        private static void Open(string path)
        {
            using(Process.Start(new ProcessStartInfo(path) { UseShellExecute=true })) { }
        }

        private bool Confirm(string title,string action,string message,string path=null,bool warning=false)
        {
            using(var prompt=new RuntimePrompt(title,action,message,path,warning))
                return prompt.ShowDialog(this)==DialogResult.OK;
        }

        private void Report(string text,bool problem=false)
        {
            if(showUpdates) { Log((problem ? "Error: " : "")+text); return; }
            note.ForeColor=problem ? Coast.Pink : Coast.Soft;
            note.Text=text;
            hints.SetToolTip(note,text);
        }

        internal void Log(string text)
        {
            if(String.IsNullOrWhiteSpace(text)) return;
            // Show recent output without retaining an unbounded compiler log.
            // The complete log still lives beside the separate build.
            text=text.Replace("\0","").Replace("\r\n","\n").Replace('\r','\n').TrimEnd().Replace("\n","\r\n");
            if(text.Length>16384) text=text.Substring(text.Length-16384);
            if(activity.TextLength+text.Length>48000)
                activity.Text=activity.Text.Substring(Math.Max(0,activity.TextLength-24000));
            activity.AppendText((activity.TextLength==0 ? "" : "\r\n")+text);
            if(activity.ScrollBars==ScrollBars.None &&
               (activity.GetLineFromCharIndex(activity.TextLength)+1)*activity.Font.Height>activity.ClientSize.Height)
                activity.ScrollBars=ScrollBars.Vertical;
            activity.SelectionStart=activity.TextLength;
            activity.ScrollToCaret();
        }

        private void Run(string message,Func<Action<string>,string> task,Action<string> completed=null)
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
                    if(e.Error!=null) Report(e.Error.Message,true);
                    else
                    {
                        string result=(string)e.Result;
                        Report(result);
                        if(completed!=null) completed(result);
                    }
                }
                catch(Exception ex) { Report(ex.Message,true); }
                finally { worker.Dispose(); }
            };
            worker.RunWorkerAsync();
        }

        private void Scan() { LoadFiles(false,-1); }
        private void ToggleOptional() { optional.Selected=!optional.Selected; ControlsState(); }
        private void Install(int index) { LoadFiles(true,index); }

        private static string FileHint(RuntimeFiles.Row[] found)
        {
            if(found.Length==0) return "Choose Check again to scan your local files.";
            foreach(var item in found)
                if(!item.Ready && (!item.Optional || item.Status=="Failed") && !item.CanInstall)
                    return "Open Details beside any highlighted file to see what to do next. Your existing files stay in place.";
            foreach(var item in found)
                if(item.Status=="Failed") return "An install failed. Hover over Install for the reason or try again.";
            foreach(var item in found)
                if(!item.Ready && !item.Optional)
                    return "Choose Install missing to fill the gaps. Existing files stay in place. Extras and the NVIDIA profile are optional.";
            return "You can skip the extras and NVIDIA profile. Choose Details for a file’s version and purpose.";
        }

        private void RefreshActive(Updates updater,string runner)
        {
            string state=updater.InstalledState();
            Version engine=state.StartsWith("Verified stable ") ? null : SourceChoice.ActiveEngine(home,runner);
            bool off=File.Exists(Path.Combine(home,"updates-off"));
            Invoke((Action)delegate { installed=state; activeEngine=engine; paused=off; });
        }

        private void LoadFiles(bool write,int index)
        {
            bool all=optional.Selected,openingUpdates=showUpdates;
            Run(write ? "Installing and verifying missing files…" :
                openingUpdates ? "Checking the active VODKA and plugin files…" : "Checking your local files…",delegate(Action<string> progress) {
                var found=write ? RuntimeFiles.Install(home,index,all) : RuntimeFiles.Scan(home);
                // Publish a complete, immutable result. Only the UI thread
                // changes which rows are painted.
                try {
                    string exe=RuntimeFiles.Runner(home);
                    RefreshActive(Updates.ForDesktop(Path.GetDirectoryName(exe),home,Playing),exe);
                } catch(Exception) {
                    Invoke((Action)delegate { installed="Could not verify installed pair"; activeEngine=null; });
                }
                Invoke((Action)delegate { rows=found; });
                return openingUpdates ? installed : FileHint(found);
            });
        }

        private static bool Playing()
        {
            var items=Process.GetProcessesByName("vodka");
            foreach(var p in items) p.Dispose();
            return items.Length>0;
        }

        private string Idle(Func<string,string> operation,bool requiresRunner=true)
        {
            bool first;
            using(var guard=new Mutex(true,@"Local\ViceVisor.OfflineLaunch",out first))
            {
                if(!first) throw new IOException("Close VODKA and wait for other builds or installs to finish.");
                try
                {
                    if(Playing()) throw new IOException("Close VODKA and try again.");
                    string exe=RuntimeFiles.Runner(home);
                    if(requiresRunner && !File.Exists(exe)) throw new FileNotFoundException("Missing vodka.exe. Check the active runtime first.");
                    return operation(exe);
                }
                finally { guard.ReleaseMutex(); }
            }
        }

        internal static bool CanOffer(string result,string installed,bool local,bool paused)
        {
            return !paused && !local && result.StartsWith("Available ",StringComparison.Ordinal) &&
                (installed.StartsWith("Verified stable ",StringComparison.Ordinal) || installed=="No signed receipt");
        }

        private void CheckUpdates()
        {
            if(installed=="Recovery pending") { UpdatePair(true); return; }
            Run("Checking the signed Vice Visor release…",delegate(Action<string> progress) {
                string exe=RuntimeFiles.Runner(home);
                var updater=Updates.ForDesktop(Path.GetDirectoryName(exe),home,Playing);
                RefreshActive(updater,exe);
                string result=updater.Check();
                if(result.StartsWith("Current version ",StringComparison.Ordinal))
                    return "No newer signed release found. Your installed files are unchanged.";
                return result;
            },delegate(string result) {
                if(result=="Recovery pending") { installed=result; ControlsState(); return; }
                if(!result.StartsWith("Available ",StringComparison.Ordinal)) return;
                if(CanOffer(result,installed,activeEngine!=null,paused)) UpdatePair(false);
                else Log("Your installed files are protected. No changes were made.");
            });
        }

        private void UpdatePair(bool recovery)
        {
            using(var prompt=RuntimePrompt.ForUpdate(recovery,installed))
                if(prompt.ShowDialog(this)!=DialogResult.OK) { Log("Cancelled. Your files are unchanged."); return; }
            string expected=installed;
            Run(recovery ? "Recovering your files…" : "Verifying and installing the signed update…",delegate(Action<string> progress) {
                return Idle(delegate(string exe) {
                    var updater=Updates.ForDesktop(Path.GetDirectoryName(exe),home,Playing);
                    try
                    {
                        if(recovery) { updater.Recover(); return "Recovery complete."; }
                        if(updater.InstalledState()!=expected ||
                            (expected=="No signed receipt" && SourceChoice.ActiveEngine(home,exe)!=null))
                            throw new IOException("Your installed files changed. Check for updates again.");
                        return updater.Refresh(true);
                    }
                    finally { RefreshActive(updater,exe); }
                },!recovery);
            });
        }

        internal void SelectSource(SourceChoice selected)
        {
            choice=selected;
            ControlsState();
            Log(choice.NeedsBuild ? "Source ready. Click Build to create a separate copy." :
                "This source has already been built. Open builds to find your copy.");
            if(choice.Engine==null)
                Log("This source does not list its VODKA version. Choose folder to use a known local checkout.");
            else if(activeEngine!=null && choice.Engine<activeEngine)
                Log("This source is older than your active VODKA "+activeEngine+". Building it won’t downgrade your game.");
        }

        private void FetchSource()
        {
            SourceChoice next=null;
            Run("Checking Vice Visor main on GitHub…",delegate(Action<string> progress) {
                string commit=SourceFetch.Latest();
                var cached=SourceChoice.Load(home);
                if(cached!=null && cached.Commit==commit)
                {
                    next=cached;
                    return "Reusing "+commit.Substring(0,7)+" in "+cached.Folder+". Local edits are kept.";
                }
                next=SourceChoice.From(SourceFetch.Download(home,commit,progress),commit);
                next.Save(home);
                return "Downloaded Vice Visor main at "+commit.Substring(0,7)+".";
            },delegate { SelectSource(next); });
        }

        private void Choose()
        {
            using(var picker=new FolderBrowserDialog { Description="Choose the trusted Vice Visor source folder containing Cargo.toml", ShowNewFolderButton=false })
            {
                if(picker.ShowDialog(this)!=DialogResult.OK) return;
                var local=SourceChoice.From(picker.SelectedPath);
                Log("Using local source for this session: "+local.Folder);
                SelectSource(local);
            }
        }

        private void Build()
        {
            var selected=choice;
            if(selected==null) return;
            SourceBuild.Validate(selected.Folder);
            if(Playing()) throw new IOException("Close VODKA before building.");
            using(var prompt=RuntimePrompt.ForBuild(selected.Folder))
                if(prompt.ShowDialog(this)!=DialogResult.OK) return;
            Run("Starting a separate build…",delegate(Action<string> progress) {
                return Idle(delegate {
                    string result=SourceBuild.Build(selected.Folder,home,progress);
                    Invoke((Action)delegate { selected.Result=result; });
                    try { selected.Save(home); }
                    catch(Exception ex) { progress("Could not remember this build. "+ex.Message); }
                    return "Build complete. Your installed files are unchanged.\r\n"+result;
                },false);
            });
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
            if(!Confirm("Apply NVIDIA profile?","Apply profile",
                "VODKA’s nvprofile command changes the shader heap setting for vodka.exe. The change stays in effect after you quit.\n\nWindows may ask for administrator approval. Continue only if you trust this copy of VODKA.",selected,true)) return;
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
            Coast.Label(g,"Vice Visor",86,19,21,Coast.Light);
            Coast.Label(g,"Setup",205,21,18,Coast.Soft,"Segoe UI");
            if(showUpdates) DrawUpdates(g);
            else DrawFiles(g);
        }

        private void DrawUpdates(Graphics g)
        {
            using(var box=Coast.Box(28,76,778,146,16))
            {
                var saved=g.Save();
                g.SetClip(box,CombineMode.Intersect);
                g.InterpolationMode=InterpolationMode.HighQualityBicubic;
                g.DrawImage(panorama,28,76,778,146);
                using(var shade=new LinearGradientBrush(new Point(28,0),new Point(545,0),Coast.Card,Color.Transparent))
                    g.FillRectangle(shade,28,76,517,146);
                g.Restore(saved);
            }
            Coast.Label(g,"Vice Visor updates",50,88,26,Coast.Light);
            string state=activeEngine!=null ? "VODKA "+activeEngine+"   /   Local build" :
                installed=="No signed receipt" ? "Installed version unknown" :
                installed.StartsWith("Local files differ from ") ? "Local build   /   Signed files changed" : installed;
            Coast.Label(g,state,51,127,16,installed.StartsWith("Verified stable ") ? Coast.Mint : Coast.Peach);
            Coast.Panel(g,28,236,778,187,15,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Cartridge,51,258,2);
            Coast.Label(g,"Build a test copy",91,252,22,Coast.Light);
            Coast.Label(g,"Optional. Your installed game stays as it is.",51,290,16,Coast.Soft,"Segoe UI");
            string label="Download Vice Visor source or choose a local folder.";
            if(choice!=null)
            {
                label=choice.Commit==null ? "Local folder" : "Vice Visor main   /   "+choice.Commit.Substring(0,7);
                if(choice.Engine!=null) label+="   /   VODKA "+choice.Engine;
                else label+="   /   Engine version unknown";
                bool older=activeEngine!=null && choice.Engine!=null && choice.Engine<activeEngine;
                if(older) label+="   /   Older engine";
                Color color=choice.NeedsBuild ? Coast.C(0xFFDD55) : Coast.Mint;
                using(var dot=new SolidBrush(color)) g.FillEllipse(dot,631,265,10,10);
                Coast.Label(g,choice.NeedsBuild ? "Ready to build" : "Copy built",650,258,16,color);
            }
            Coast.Label(g,label,51,319,15,choice==null ? Coast.Soft : Coast.Mint,"Consolas");
            Coast.Panel(g,28,437,778,188,15,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Shades,48,454,2);
            Coast.Label(g,"Activity",93,447,17,Coast.Light);
            Coast.Label(g,busy ? "W O R K I N G" : "R E A D Y",715,452,13,busy ? Coast.Peach : Coast.Mint,"Consolas",true);
        }

        private void DrawFiles(Graphics g)
        {
            int ready=0,total=0;
            foreach(var row in rows)
                if(!row.Optional) { total++; if(row.Ready) ready++; }
            string headline=total==0 ? (busy ? "Checking your files…" : "Runtime files") : ready==total ? "All standard packages are ready" :
                ready+" of "+total+" standard packages ready";
            Coast.Label(g,headline,30,73,23,Coast.Light);
            Coast.Panel(g,28,172,778,366,14,Coast.Card,Coast.Line);
            for(int i=0;i<rows.Length && i<actions.Length;i++)
            {
                var row=rows[i];
                int y=184+i*40;
                if(i>0) using(var line=new Pen(Coast.Line)) g.DrawLine(line,47,y-10,787,y-10);
                int split=row.Name.LastIndexOf(' ');
                string title=split>0 && split+1<row.Name.Length && Char.IsDigit(row.Name[split+1]) ?
                    row.Name.Substring(0,split) : row.Name;
                Coast.Label(g,title,48,y,15,Coast.Light,"Segoe UI");
                if(row.Optional) Coast.Label(g,"EXTRA",412,y+2,13,Coast.Soft,"Consolas");
                Color tone=row.Ready ? Coast.Mint : row.CanInstall ? Coast.Peach : Coast.Pink;
                Coast.Label(g,row.Ready ? "\uE73E" : "\uE946",522,y+3,14,tone,"Segoe MDL2 Assets");
                Coast.Label(g,row.Ready ? "Ready" : row.Status,545,y,15,tone);
            }
        }

        protected override void Dispose(bool disposing)
        {
            if(disposing)
            {
                hints.Dispose();
                if(panorama!=null) panorama.Dispose();
            }
            base.Dispose(disposing);
        }
    }
}
