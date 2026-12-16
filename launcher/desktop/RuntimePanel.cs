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

        internal static RuntimePrompt ForUpdate(bool recovery,string installed,string available=null,bool shared=false)
        {
            if(recovery)
                return new RuntimePrompt("Recover your files?","Recover files",
                    "Restore VODKA and the plugin after an interrupted update.\n\nYour automatic update preference will stay the same.");
            bool unknown=installed=="No signed receipt" || installed=="Could not verify installed pair";
            bool custom=installed.StartsWith("Local files differ from ",StringComparison.Ordinal);
            string note=unknown ? "Your installed version is unverified. Updating may replace local changes to both files." :
                custom ? "This PC has a custom build. Vice Visor won’t overwrite files that differ from your last signed update." :
                installed=="Local story build" ? "This replaces your local story build. Features unique to that build may change. Saves stay in place." :
                "Your saves and settings stay in place.";
            string offer=available==null ? "" : "The check found signed release "+available+". ";
            string target=shared ? "This PC shares VODKA with Americas Launcher." :
                "Americas Launcher keeps its own copy of VODKA.";
            return new RuntimePrompt("Update Vice Visor?","Install update",
                offer+"Vice Visor will check again and install the signed VODKA and plugin pair for regular Play. "+target+"\n\n"+note,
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
        internal Version Engine,BuiltEngine;
        internal bool NeedsBuild { get { return String.IsNullOrEmpty(Result) ||
            (BuiltEngine!=null && Engine!=null && BuiltEngine!=Engine); } }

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
            return ReadEngine(Path.Combine(home,"engine-version.txt"),runner);
        }

        internal static Version PlayEngine(string installed,string home,string runner,Version signedEngine=null)
        {
            // Only a verified pair can supply the signed engine. Older receipts
            // lacked this field. Never infer a new mapping from the upstream feed.
            if(signedEngine!=null && installed.StartsWith("Verified stable ",StringComparison.Ordinal))
                return signedEngine;
            if(installed=="Verified stable 0.4.0" || installed=="Verified stable 0.4.1" ||
                installed=="Verified stable 0.4.2")
                return new Version(0,7,3);
            // Older installations stored the pair's engine stamp at the dashboard root.
            return ActiveEngine(Path.GetDirectoryName(runner),runner) ?? ActiveEngine(home,runner);
        }

        private static Version ReadEngine(string marker,string runner)
        {
            try {
                string[] lines=Lines(marker,256);
                if(lines.Length!=3) return null;
                Version engine=SourceBuild.ParseEngine(lines[0]);
                if(engine!=null && Matches(runner,lines[1],134217728) &&
                    Matches(Path.Combine(Path.GetDirectoryName(runner),@"mods\ViceVisor.asi"),lines[2],33554432))
                    return engine;
            } catch(IOException) { }
              catch(UnauthorizedAccessException) { }
            return null;
        }

        internal void SetResult(string result)
        {
            string stamp=Path.Combine(result,SourceBuild.BuildStamp);
            BuiltEngine=ReadEngine(stamp,Path.Combine(result,"vodka.exe"));
            // Legacy copies have no stamp. An invalid one means the recorded
            // pair can no longer be presented as a completed build.
            Result=BuiltEngine==null && File.Exists(stamp) ? null : result;
        }

        internal static SourceChoice From(string folder,string commit=null)
        {
            SourceBuild.Validate(folder);
            return new SourceChoice { Folder=folder,Commit=commit,Engine=SourceBuild.SourceEngine(folder) };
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
                    choice.SetResult(result);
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
        private readonly Tile city,cityX,cityS,cityFolder,cityRelease;
        private readonly Tile[] vendors=new Tile[LarpCity.Vendors.Length];
        private int cityVendor=-1;
        private bool showCity;
        private readonly Tile update,play,advanced,choose,source,build,output,vodkaCheck,vodkaNotes;
        private readonly Tile[] actions=new Tile[RuntimeFiles.Catalog.Length];
        private readonly Label note;
        private readonly TextBox activity;
        private readonly ToolTip hints=new ToolTip { AutoPopDelay=18000 };
        private Bitmap panorama;
        private RuntimeFiles.Row[] rows=new RuntimeFiles.Row[0];
        private bool busy,showUpdates,paused,showAdvanced,managed,playReady,playing;
        private const string NoNewer="No newer signed update found";
        private const string Installed="Update installed. Ready for Play";
        private string checkSummary;
        private readonly bool preview;
        private string installed="Could not verify installed pair";
        private Version activeEngine;
        private Version upstreamEngine;
        private bool checkingVodka,vodkaUnavailable;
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

            city=Add("LarpCity",316,18,153,38,Style.Option,CityPage,true);
            city.Glyph="\uE774";
            hints.SetToolTip(city,"Install or play a separate LarpCity community build.");
            for(int i=0;i<vendors.Length;i++) {
                int vendor=i;
                vendors[i]=Add(LarpCity.Vendors[i],50+158*i,359,148,43,Style.Normal,delegate { InstallCity(vendor); });
                vendors[i].BackColor=Coast.Card;
                hints.SetToolTip(vendors[i],"Install LarpCity for "+LarpCity.Vendors[i]);
            }
            cityX=Add("Play Series X",50,359,197,43,Style.Accent,delegate { PlayCity(false); });
            cityS=Add("Play Series S",259,359,197,43,Style.Normal,delegate { PlayCity(true); });
            cityX.Glyph=cityS.Glyph="\uE768";
            cityRelease=Add("Release",530,359,119,43,Style.Normal,delegate {
                Open("https://github.com/larpcity/larp/releases/tag/v"+LarpCity.Version);
            });
            cityFolder=Add("Folder",661,359,123,43,Style.Normal,delegate { Open(LarpCity.Root(home)); });
            cityFolder.Glyph="\uE8B7";
            cityX.BackColor=cityS.BackColor=cityFolder.BackColor=cityRelease.BackColor=Coast.Card;
            files=Add("Runtime files",477,18,163,38,Style.Option,delegate { Page(false); },true);
            updates=Add("Updates",648,18,158,38,Style.Option,delegate { Page(true); },true);
            files.Glyph="\uE8B7";
            updates.Glyph="\uE895";
            hints.SetToolTip(updates,"Get VODKA and Vice Visor together for regular Play.");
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
                actions[i]=Add("Install",679,177+i*36,111,31,Style.Normal,delegate {
                    var row=rows[index];
                    if(row.CanInstall) Install(row.Index);
                    else MessageBox.Show(this,row.Detail,row.Name,MessageBoxButtons.OK,MessageBoxIcon.Information);
                });
                actions[i].BackColor=Coast.Card;
            }

            update=Add("Check for updates",50,164,211,41,Style.Accent,CheckUpdates);
            update.Glyph="\uE72C";
            play=Add("Play Vice Visor",273,164,181,41,Style.Normal,PlayInstalled);
            play.Glyph="\uE768";
            advanced=Add("Advanced",602,164,182,41,Style.Normal,delegate {
                showAdvanced=!showAdvanced;
                ControlsState();
                if(showAdvanced) {
                    Log("Advanced builds are separate test copies. They never replace your Play version.");
                    if(choice!=null) Log("Selected source: "+choice.Folder);
                }
            },true);
            play.BackColor=advanced.BackColor=Coast.Card;
            source=Add("Update source",50,359,190,43,Style.Normal,FetchSource);
            source.Glyph="\uE896";
            hints.SetToolTip(source,"Download Vice Visor main for a test build. Its VODKA version may differ from the upstream release.");
            vodkaCheck=Add("Check VODKA",473,362,149,41,Style.Normal,CheckVodka);
            vodkaCheck.Glyph="\uE72C";
            vodkaNotes=Add("Release notes",633,362,151,41,Style.Normal,delegate {
                if(upstreamEngine!=null) Open(VodkaRelease.Notes(upstreamEngine));
            });
            vodkaNotes.Glyph="\uE8A7";
            vodkaCheck.BackColor=vodkaNotes.BackColor=Coast.Card;
            hints.SetToolTip(vodkaCheck,"Check the latest stable VODKA version on GitHub. This never changes your files.");
            hints.SetToolTip(vodkaNotes,"Open the official VODKA release notes in your browser.");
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
            if(preview) { rows=sample; installed="Verified stable 0.3.1"; paused=samplePaused; managed=playReady=true; }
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
            showCity=city.Selected=false;
            showUpdates=second;
            files.Selected=!second;
            updates.Selected=second;
            if(!preview) paused=File.Exists(Path.Combine(home,"updates-off"));
            if(second && panorama==null) panorama=Coast.Panorama(false);
            if(second && activity.TextLength==0)
                Log("Check for updates finds signed releases for regular Play. Review the offer before installing.");
            // LarpCity and source warnings can populate Activity before the first visit.
            if(second && paused)
            {
                string resume="To resume automatic updates, remove the updates-off file in "+home+".";
                if(!activity.Text.Contains(resume)) Log(resume);
            }
            if(!second) Report(FileHint(rows));
            ControlsState();
            if(second && !paused && upstreamEngine==null && !vodkaUnavailable) CheckVodka();
        }

        private void ControlsState()
        {
            foreach(Control c in Controls) c.Enabled=!busy || c==note || c==activity;
            optional.Visible=install.Visible=profile.Visible=refresh.Visible=note.Visible=!showUpdates && !showCity;
            activity.Visible=showUpdates || showCity;
            foreach(var button in vendors) button.Visible=showCity && cityVendor==-1;
            cityX.Visible=cityS.Visible=showCity && cityVendor>=0;
            cityX.Enabled=cityS.Enabled=!busy && !playing;
            cityFolder.Visible=cityRelease.Visible=showCity;
            cityFolder.Enabled=!busy && Directory.Exists(LarpCity.Root(home));
            update.Visible=play.Visible=advanced.Visible=showUpdates;
            vodkaCheck.Visible=vodkaNotes.Visible=showUpdates && !showAdvanced;
            vodkaCheck.Enabled=!busy && !checkingVodka;
            vodkaNotes.Enabled=!busy && !checkingVodka && upstreamEngine!=null;
            vodkaCheck.Text=checkingVodka ? "Checking…" : "Check VODKA";
            vodkaCheck.AccessibleDescription=VodkaStatus();
            vodkaNotes.AccessibleDescription=upstreamEngine==null ? "Check VODKA first." :
                "Read the official VODKA "+upstreamEngine+" release notes on GitHub.";
            choose.Visible=source.Visible=build.Visible=output.Visible=showUpdates && showAdvanced;
            advanced.Text=showAdvanced ? "Hide advanced" : "Advanced";
            advanced.Glyph=showAdvanced ? "\uE70E" : "\uE70D";
            advanced.AccessibleDescription=showAdvanced ? "Hide developer tools." : "Show source downloads and separate test builds.";
            hints.SetToolTip(advanced,advanced.AccessibleDescription);
            // The updater can recover an interrupted install even when updates are paused.
            bool canRecover=installed=="Recovery pending";
            play.Enabled=!busy && !playing && playReady && !canRecover;
            play.AccessibleDescription=playing ? "VODKA is already open." :
                canRecover ? "Recover your files before playing." :
                !playReady ? "Check the game and plugin files before playing." :
                AutoEnabled ? "Regular Play checks for signed updates first, then runs your game." :
                "Start the installed regular Play version.";
            hints.SetToolTip(play,play.AccessibleDescription);
            update.Enabled=!busy && (!paused || canRecover);
            update.Text=canRecover ? "Recover files" : paused ? "Updates paused" : "Check for updates";
            update.AccessibleDescription=installed+". "+AutoLabel+". "+checkSummary;
            hints.SetToolTip(update,canRecover ? "Restore the previous installation." :
                "Check VODKA and signed Vice Visor releases. Only signed Vice Visor updates can be installed here.");
            build.Enabled=!busy && choice!=null;
            build.AccessibleDescription=choice==null ? "Choose a folder or update source first." :
                (choice.NeedsBuild ? "Ready to build. " : "Build again. ")+choice.Folder;
            hints.SetToolTip(build,build.AccessibleDescription);
            output.Enabled=!busy && (preview || Directory.Exists(Path.Combine(home,"builds")));
            bool missing=false;
            for(int i=0;i<actions.Length;i++)
            {
                var button=actions[i];
                button.Visible=!showUpdates && !showCity && i<rows.Length;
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
            if(showUpdates || showCity) { Log((problem ? "Error: " : "")+text); return; }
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

        private bool IsManaged(string runner)
        {
            return String.Equals(Path.GetDirectoryName(runner),Path.Combine(Path.GetFullPath(home),"runtime"),StringComparison.OrdinalIgnoreCase);
        }

        private void RefreshActive(Updates updater,string runner)
        {
            Version signedEngine;
            string state=updater.InstalledState(out signedEngine);
            Version engine=SourceChoice.PlayEngine(state,home,runner,signedEngine);
            bool off=File.Exists(Path.Combine(home,"updates-off"));
            bool separate=IsManaged(runner);
            bool ready=File.Exists(runner) && File.Exists(Path.Combine(Path.GetDirectoryName(runner),@"mods\ViceVisor.asi"))
                && File.Exists(Path.Combine(Path.GetDirectoryName(runner),@"mods\ViceHook.dll"));
            bool running=Playing();
            Invoke((Action)delegate {
                if(state!=installed || managed!=separate) checkSummary=null;
                installed=state; activeEngine=engine; paused=off;
                managed=separate; playReady=ready; playing=running;
            });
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
                    Invoke((Action)delegate { installed="Could not verify installed pair"; activeEngine=null; playReady=false; checkSummary=null; });
                }
                Invoke((Action)delegate { rows=found; });
                return openingUpdates ? installed : FileHint(found);
            });
        }

        private static bool Playing()
        {
            return Home.Status.Running();
        }

        private bool Signed { get { return installed.StartsWith("Verified stable ",StringComparison.Ordinal); } }
        private bool AutoEnabled { get { return !paused && (Signed || installed=="Local story build"); } }
        private string AutoLabel {
            get {
                if(paused) return "Auto updates paused";
                if(AutoEnabled) return "Auto updates on";
                if(installed=="No signed receipt") return "Auto updates off";
                return "Check required";
            }
        }

        private void PlayInstalled()
        {
            // Use the dashboard's normal Play path. It owns the process lock,
            // update policy, recovery and logs. Never execute the test build.
            if(preview || busy || !play.Enabled) return;
            if(Playing()) { playing=true; ControlsState(); Log("VODKA is already running."); return; }
            if(File.Exists(Path.Combine(home,"update-in-progress"))) {
                installed="Recovery pending";
                ControlsState();
                Log("Recover the interrupted update before playing.");
                return;
            }
            using(var child=Process.Start(Home.ChildPlan(Application.ExecutablePath)))
                if(child==null) throw new IOException("Could not start Vice Visor.");
            var dashboard=Owner as Home;
            Close();
            if(dashboard!=null && !dashboard.IsDisposed) dashboard.Close();
        }

        private string Idle(Func<string,string> operation,bool requiresRunner=true)
        {
            bool first;
            using(var guard=new Mutex(true,@"Local\ViceVisor.OfflineLaunch",out first))
            {
                if(!first) throw new IOException("Close the game and wait for other builds or installs to finish.");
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

        internal static bool CanOffer(string result,string installed,Version engine,bool paused)
        {
            // A known engine protects an unregistered custom build. A verified
            // release or enrolled Story pair still follows the signed channel.
            return !paused && result.StartsWith("Available ",StringComparison.Ordinal) &&
                (installed.StartsWith("Verified stable ",StringComparison.Ordinal) ||
                 installed=="Local story build" || (installed=="No signed receipt" && engine==null));
        }

        internal static string CompareVodka(Version playVersion,Version latest)
        {
            if(playVersion==null) return "VODKA "+latest+" on GitHub   /   Play version unknown";
            if(latest>playVersion) return "VODKA "+latest+" on GitHub   /   Play "+playVersion;
            if(latest<playVersion) return "Play "+playVersion+" is ahead of VODKA "+latest;
            return "Play matches VODKA "+latest;
        }

        internal static string BuildGuide(Version latest,SourceChoice selected)
        {
            if(selected==null)
                return latest==null ? "Choose Update source, check its VODKA version, then Build. Play stays unchanged." :
                    "Latest VODKA "+latest+". Choose Update source, check the version, then Build a test copy.";
            if(selected.Engine==null)
                return "Unknown engine. Choose Update source to check the version before building.";
            if(latest!=null && selected.Engine<latest)
                return "This source is behind VODKA "+latest+". Update source first. Build uses the version below.";
            if(!selected.NeedsBuild)
                return "Test copy ready. Choose Open builds to see the files. Regular Play stays unchanged.";
            return "Choose Build to compile VODKA "+selected.Engine+" in a separate folder. Play stays unchanged.";
        }

        private string VodkaStatus()
        {
            if(checkingVodka) return "Checking the latest stable VODKA release…";
            if(vodkaUnavailable) return "VODKA check failed. Try again later.";
            if(upstreamEngine==null) return "Check the official VODKA release separately.";
            return CompareVodka(activeEngine,upstreamEngine);
        }

        // Do not block Play, the local scan or signed recovery on GitHub's
        // public API. This worker never reads or writes the signed receipt.
        private void CheckVodka()
        {
            if(preview || checkingVodka) return;
            checkingVodka=true;
            vodkaUnavailable=false;
            upstreamEngine=null;
            ControlsState();
            var worker=new BackgroundWorker();
            worker.DoWork+=delegate(object sender,DoWorkEventArgs e) { e.Result=VodkaRelease.Latest(); };
            worker.RunWorkerCompleted+=delegate(object sender,RunWorkerCompletedEventArgs e) {
                try
                {
                    if(IsDisposed || Disposing) return;
                    checkingVodka=false;
                    vodkaUnavailable=e.Error!=null;
                    if(vodkaUnavailable) Log("VODKA release check failed. "+e.Error.Message);
                    else
                    {
                        upstreamEngine=(Version)e.Result;
                        Log("Latest stable VODKA on GitHub is "+upstreamEngine+
                            ". Regular Play gets engine changes through signed Vice Visor releases.");
                    }
                    ControlsState();
                }
                finally { worker.Dispose(); }
            };
            worker.RunWorkerAsync();
        }

        private void CheckUpdates()
        {
            if(installed=="Recovery pending") { UpdatePair(true); return; }
            CheckVodka();
            checkSummary=null;
            Version offeredEngine=null;
            Run("Checking signed Vice Visor releases for regular Play…",delegate(Action<string> progress) {
                string exe=RuntimeFiles.Runner(home);
                var updater=Updates.ForDesktop(Path.GetDirectoryName(exe),home,Playing);
                RefreshActive(updater,exe);
                string result=updater.Check(out offeredEngine);
                if(result.StartsWith("Current version ",StringComparison.Ordinal) && !Signed)
                    return "No newer signed release found. Local files remain unchanged.";
                return result;
            },delegate(string result) {
                if(result=="Recovery pending") { installed=result; ControlsState(); return; }
                if(result.StartsWith("Current version ",StringComparison.Ordinal) ||
                    result.StartsWith("No newer signed release",StringComparison.Ordinal)) {
                    checkSummary=NoNewer;
                } else if(result.StartsWith("Local story build.",StringComparison.Ordinal)) {
                    checkSummary="Local story build kept. No newer signed update found";
                } else if(result.StartsWith("Available ",StringComparison.Ordinal)) {
                    string version=result.Split(' ')[1];
                    if(offeredEngine!=null) version+=" with VODKA "+offeredEngine;
                    checkSummary="Signed release "+version+" available";
                    // An enrolled story build has a verified local pin. An
                    // unregistered engine stamp alone never permits a swap.
                    if(playing) Log("Close VODKA and check again to install.");
                    else if(!playReady) Log("Run Vice Visor setup to restore missing Play files first.");
                    else if(CanOffer(result,installed,activeEngine,paused)) {
                        ControlsState();
                        UpdatePair(false,version);
                    }
                    else Log("Your installed files are protected. No changes were made.");
                } else if(result=="No stable release published.") checkSummary=result;
                ControlsState();
            });
        }

        private void UpdatePair(bool recovery,string available=null)
        {
            using(var prompt=RuntimePrompt.ForUpdate(recovery,installed,available,!managed))
                if(prompt.ShowDialog(this)!=DialogResult.OK) { Log("Cancelled. Your files are unchanged."); return; }
            string expected=installed;
            bool separate=managed;
            checkSummary=null;
            Run(recovery ? "Recovering your files…" : "Verifying and installing the signed update…",delegate(Action<string> progress) {
                return Idle(delegate(string exe) {
                    if(separate!=IsManaged(exe))
                        throw new IOException("Your Play folder changed. Check for updates again.");
                    var updater=Updates.ForDesktop(Path.GetDirectoryName(exe),home,Playing);
                    try
                    {
                        if(recovery) { updater.Recover(); return "Recovery complete."; }
                        if(updater.InstalledState()!=expected ||
                            (expected=="No signed receipt" && SourceChoice.PlayEngine(expected,home,exe)!=null))
                            throw new IOException("Your installed files changed. Check for updates again.");
                        return updater.Refresh(true);
                    }
                    finally { RefreshActive(updater,exe); }
                },!recovery);
            },delegate(string result) {
                if(recovery) checkSummary="Recovery complete";
                else if(Signed && result.StartsWith("Installed ",StringComparison.Ordinal))
                    checkSummary=Installed;
                ControlsState();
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
            else
            {
                Log("Selected Vice Visor source uses VODKA "+choice.Engine+".");
                if(activeEngine!=null && choice.Engine<activeEngine)
                    Log("This source is older than your active VODKA "+activeEngine+". Building it won’t downgrade your game.");
                if(upstreamEngine!=null && choice.Engine<upstreamEngine)
                    Log("This snapshot does not include VODKA "+upstreamEngine+". Building it keeps the source version.");
            }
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
                    Invoke((Action)delegate { selected.SetResult(result); });
                    try { selected.Save(home); }
                    catch(Exception ex) { progress("Could not remember this build. "+ex.Message); }
                    return "Test build complete"+(selected.BuiltEngine==null ? "" : " on VODKA "+selected.BuiltEngine)+
                        ". Regular Play is unchanged.\r\n"+result;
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
            if(showCity) DrawCity(g);
            else if(showUpdates) DrawUpdates(g);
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
                using(var shade=new LinearGradientBrush(new Point(28,0),new Point(806,0),Coast.Card,Color.FromArgb(78,Coast.Ink)))
                    g.FillRectangle(shade,28,76,778,146);
                g.Restore(saved);
            }
            Coast.Label(g,"VODKA + Vice Visor",50,88,26,Coast.Light);
            string state=Signed ? "Signed Vice Visor "+installed.Substring("Verified stable ".Length)+
                (activeEngine==null ? "" : "    /    VODKA "+activeEngine) :
                installed=="Recovery pending" ? "Interrupted update   /   Recover before playing" :
                activeEngine!=null ? "Local build   /   VODKA "+activeEngine :
                installed=="No signed receipt" ? "Local build   /   No signed version on file" :
                installed.StartsWith("Local files differ from ") ? "Local files changed since "+installed.Substring("Local files differ from ".Length) : installed;
            Coast.Label(g,state,51,128,16,Signed ? Coast.Mint : Coast.Peach);
            Coast.Panel(g,598,92,186,34,9,Coast.Ink,Coast.Line);
            Coast.Label(g,AutoLabel,691,99,14,AutoEnabled ? Coast.Mint : Coast.Peach,"Segoe UI Semibold",true);
            Coast.Panel(g,28,236,778,187,15,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Cartridge,51,258,2);
            if(showAdvanced) DrawAdvanced(g);
            else DrawGuide(g);
            DrawActivity(g);
        }

        private void CityPage()
        {
            showCity=true;
            showUpdates=false;
            city.Selected=true;
            updates.Selected=files.Selected=false;
            if(panorama==null) panorama=Coast.Panorama(false);
            ControlsState();
            if(preview) { Log("Select your graphics card to install LarpCity."); return; }
            RefreshCity();
        }

        private void RefreshCity()
        {
            Run("Checking your separate LarpCity installation…",delegate(Action<string> progress) {
                cityVendor=LarpCity.Installed(home);
                playing=Playing();
                if(cityVendor==-2) return "Files differ from this release. Your existing installation has been left alone.";
                if(cityVendor<0) return "Select your graphics card to install the matching Windows version.";
                return playing ? "Close the running game before you start LarpCity." :
                    "Ready. Choose Series X for full detail or Series S for a smaller graphics memory budget.";
            });
        }

        private void InstallCity(int vendor)
        {
            if(cityVendor!=-1 || !Confirm("Install LarpCity "+LarpCity.Version+"?","Install",
                "Download the official Windows "+LarpCity.Vendors[vendor]+" release from larpcity/larp on GitHub (about 130 MB)? Vice Visor checks the files before installing. This adds a separate game runner with its own empty save folder. Regular Play stays as it is.",
                LarpCity.Root(home))) return;
            Run("Preparing LarpCity…",delegate(Action<string> progress) {
                return Idle(delegate(string unused) {
                    LarpCity.Install(home,vendor,progress);
                    return "Installed LarpCity "+LarpCity.Version+" for "+LarpCity.Vendors[vendor]+".";
                },false);
            },delegate(string result) { RefreshCity(); });
        }

        private void PlayCity(bool small)
        {
            if(cityVendor<0 || preview || busy) return;
            if(Playing()) { playing=true; ControlsState(); Log("Close the current game first."); return; }
            using(var child=Process.Start(Home.ChildPlan(Application.ExecutablePath,small ? "--larpcity-s" : "--larpcity")))
                if(child==null) throw new IOException("Could not start LarpCity.");
            var dashboard=Owner as Home;
            Close();
            if(dashboard!=null && !dashboard.IsDisposed) dashboard.Close();
        }

        private void DrawCity(Graphics g)
        {
            using(var box=Coast.Box(28,76,778,146,16))
            {
                var saved=g.Save();
                g.SetClip(box,CombineMode.Intersect);
                g.DrawImage(panorama,28,76,778,146);
                using(var shade=new LinearGradientBrush(new Point(28,0),new Point(806,0),Coast.Card,Color.FromArgb(94,Coast.Ink)))
                    g.FillRectangle(shade,28,76,778,146);
                g.Restore(saved);
            }
            Coast.Label(g,"LarpCity",49,92,31,Coast.Light);
            Coast.Label(g,"COMMUNITY   /   WINDOWS   /   "+LarpCity.Version,51,139,15,Coast.Mint,"Consolas");
            Coast.Label(g,"Independent saves and graphics settings. Regular Play stays on VODKA.",51,177,16,Coast.Light);
            Coast.Panel(g,28,236,778,187,15,Coast.Card,Coast.Line);
            bool ready=cityVendor>=0;
            Arcade.Stamp(g,Arcade.Cartridge,51,258,2);
            Coast.Label(g,ready ? "Play on "+LarpCity.Vendors[cityVendor] :
                cityVendor==-2 ? "Check your LarpCity folder" : "Choose your graphics card",91,252,21,Coast.Light);
            Coast.Label(g,ready ? "First start can take 30–60 minutes while shaders build. Let it finish once." :
                cityVendor==-2 ? "Files changed. To reinstall, back up and move the whole Larp folder first." :
                "Install the matching GitHub release. The download is checked before setup.",51,292,16,Coast.Mint,"Segoe UI");
            Coast.Label(g,"Uses your game folder. Vice Life, the Vice Visor menu and VODKA mods stay in regular Play.",51,320,15,Coast.Soft,"Segoe UI");
            DrawActivity(g);
        }

        private void DrawActivity(Graphics g)
        {
            Coast.Panel(g,28,437,778,188,15,Coast.Card,Coast.Line);
            Arcade.Stamp(g,Arcade.Shades,48,454,2);
            Coast.Label(g,"Activity",93,447,17,Coast.Light);
            Coast.Label(g,busy ? "W O R K I N G" : "R E A D Y",715,452,13,busy ? Coast.Peach : Coast.Mint,"Consolas",true);
        }

        private void DrawGuide(Graphics g)
        {
            bool recovery=installed=="Recovery pending";
            bool local=installed.StartsWith("Local files differ from ",StringComparison.Ordinal) ||
                (activeEngine!=null && installed=="No signed receipt");
            string title=busy ? "Working on your files…" : recovery ? "Restore your last working version" :
                !playReady ? "Check your Play installation" : playing ? "VODKA is running" :
                checkSummary ?? (paused ? "Automatic updates are paused" :
                local ? "Your custom build is protected" : "Get new features in one update");
            string next=recovery ? "Choose Recover files to restore the previous VODKA and Vice Visor pair." :
                !playReady ? "Check Activity below. Run Vice Visor setup if a required file is missing." :
                playing ? "Close VODKA and check again before installing an update." :
                paused ? "You can play the installed version. See Activity for how to resume updates." :
                local ? "You can check for new releases. This updater leaves your custom game files in place." :
                Signed && checkSummary==NoNewer ? "You can keep playing. Play checks for signed Vice Visor updates automatically." :
                Signed && checkSummary==Installed ? "Choose Play Vice Visor to try the updated game." :
                "Choose Check for updates, then Install update if offered. No separate build is needed.";
            string copy=installed=="Could not verify installed pair" ? "The active VODKA and plugin files could not be verified." :
                managed ? "Play uses its own VODKA copy. Building in Americas Launcher won’t update this copy." :
                "Play shares VODKA with Americas Launcher. Rebuilding there can change the installed files.";
            Coast.Label(g,title,91,252,21,Coast.Light);
            Coast.Label(g,next,51,286,16,Coast.Mint,"Segoe UI");
            Coast.Label(g,copy,51,313,15,Coast.Light,"Segoe UI");
            using(var edge=new Pen(Coast.Line)) g.DrawLine(edge,51,346,783,346);
            bool newer=activeEngine!=null && upstreamEngine!=null && upstreamEngine>activeEngine;
            Coast.Label(g,VodkaStatus(),51,359,15,vodkaUnavailable || newer ? Coast.Peach : Coast.Mint);
            string hint=newer && !vodkaUnavailable && !checkingVodka ?
                "Signed updates change Play. Test builds are in Advanced." :
                "Play gets VODKA through signed Vice Visor updates.";
            Coast.Label(g,hint,51,384,14,Coast.Soft,"Segoe UI");
        }

        private void DrawAdvanced(Graphics g)
        {
            Coast.Label(g,"Advanced   /   Build a test copy",91,252,22,Coast.Light);
            string headline=BuildGuide(vodkaUnavailable || checkingVodka ? null : upstreamEngine,choice);
            Coast.Label(g,headline,51,290,16,Coast.Soft,"Segoe UI");
            string label="Download Vice Visor source or choose a local folder.";
            if(choice!=null)
            {
                label=choice.Commit==null ? "Local folder" : "Vice Visor main   /   "+choice.Commit.Substring(0,7);
                if(choice.Engine!=null) label+="   /   VODKA "+choice.Engine;
                else label+="   /   Engine version unknown";
                bool older=choice.Engine!=null && ((activeEngine!=null && choice.Engine<activeEngine) ||
                    (upstreamEngine!=null && choice.Engine<upstreamEngine));
                if(choice.Result!=null) label+="   /   Built "+(choice.BuiltEngine==null ? "unknown" : choice.BuiltEngine.ToString());
                else if(older) label+="   /   Older engine";
                Color color=choice.NeedsBuild ? Coast.C(0xFFDD55) : Coast.Mint;
                using(var dot=new SolidBrush(color)) g.FillEllipse(dot,631,265,10,10);
                Coast.Label(g,choice.NeedsBuild ? "Ready to build" : "Copy built",650,258,16,color);
            }
            Coast.Label(g,label,51,319,15,choice==null ? Coast.Soft : Coast.Mint,"Consolas");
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
                int y=182+i*36;
                if(i>0) using(var line=new Pen(Coast.Line)) g.DrawLine(line,47,y-8,787,y-8);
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
