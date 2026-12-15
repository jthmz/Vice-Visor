using System;
using System.Drawing;
using System.IO;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using ViceVisorMods;

// Only temporary profiles and a unique mutex. Never look up the user's data.
internal static class DualGpuTests
{
    private static readonly string Guard=@"Local\ViceVisor.DualTests."+Guid.NewGuid().ToString("N");
    private static readonly UTF8Encoding Utf8=new UTF8Encoding(false,true);
    private static int checks;
    private static bool Idle() { return false; }
    private static void Check(bool ok,string message)
    {
        if(!ok) throw new Exception(message);
        checks++;
    }
    private static void Blocked(Action task)
    {
        try { task(); }
        catch(IOException) { checks++; return; }
        catch(InvalidDataException) { checks++; return; }
        catch(DecoderFallbackException) { checks++; return; }
        throw new Exception("Expected a blocked profile operation");
    }
    private static string Read(string path) { return Utf8.GetString(File.ReadAllBytes(path)); }
    private static void Write(string path,string text) { File.WriteAllText(path,text,Utf8); }

    private static void Profile(string path)
    {
        Blocked(delegate { DualProfile.Read(path); });
        Check(!File.Exists(path),"Do not create a profile on first launch");
        foreach(string text in new[]{"","\uFEFF","\r\n","dual_gpu = test\0","[picture]\ra=1",new string('x',1048577)})
        {
            Write(path,text);
            Blocked(delegate { DualProfile.Read(path); });
            Check(Read(path)==text,"No edits on malformed profiles");
        }
        File.WriteAllBytes(path,new byte[]{255,254,0,1});
        Blocked(delegate { DualProfile.Read(path); });
        string before="\uFEFF[picture]\r\nframe_rate = 60 ; unchanged\r\n; dual_gpu = off\n"+
            "frame_generation = 2x\r\nframe_generator = dlss\r\nupscaler_mode = quality\r\n"+
            "# dual_gpu = auto\r\ndual_gpu = test\r\n  dual_gpu \t=   2.0  # mode\r\n"+
            "ram_assist = auto\nDUAL_GPU = off\r\n[untested]\r\nexample = ¡Hola!";
        Write(path,before);
        var profile=DualProfile.Read(path);
        Check(profile.Mode=="Auto","Last valid lower-case key and numeric mode");
        profile.Save("Auto",Idle,Guard);
        Check(Read(path)==before,"Identical mode preserves original formatting");
        Blocked(delegate { profile.Save("arbitrary",Idle,Guard); });
        using(var held=new Mutex(false,Guard))
            Blocked(delegate { profile.Save("Off",Idle,Guard); });
        Blocked(delegate { profile.Save("Off",delegate { return true; },Guard); });
        Check(Read(path)==before,"Busy launch and bad requests cannot edit settings");
        Write(path,before+"\nrecent = keep");
        profile.Save("Test",Idle,Guard);
        Check(Read(path)==before.Replace("2.0","test")+"\nrecent = keep",
            "Only the requested value changes, preserving concurrent unrelated edits");
        Blocked(delegate { profile.Save("Off",Idle,Guard); });
        profile=DualProfile.Read(path);
        int probes=0;
        Blocked(delegate {
            profile.Save("Off",delegate {
                if(++probes==2) Write(path,"dual_gpu = test\nother = later");
                return false;
            },Guard);
        });
        Check(Read(path)=="dual_gpu = test\nother = later","Save-time change wins");
        probes=0;
        Blocked(delegate { profile.Save("Auto",delegate { return ++probes==2; },Guard); });
        Check(Directory.GetFiles(Path.GetDirectoryName(path)).Length==1,"Staging cleanup");
        string old="[picture]\r\nframe_rate = 60\r\nram_assist = off\r\n[untested]\r\n";
        Write(path,old);
        DualProfile.Read(path).Save("Test",Idle,Guard);
        Check(Read(path)==old.Replace("[untested]","dual_gpu = test\r\n[untested]"),"Add inside [picture]");
        Write(path,"[untested]\nexample = keep");
        DualProfile.Read(path).Save("Auto",Idle,Guard);
        Check(Read(path)=="[untested]\nexample = keep\n[picture]\ndual_gpu = auto","Add section with existing EOL style");
        Write(path,"\uFEFFdual_gpu=TEST;comment");
        DualProfile.Read(path).Save("Off",Idle,Guard);
        Check(Read(path)=="\uFEFFdual_gpu=off;comment","BOM on first key and no final newline");
        Write(path,"dual_gpu = auto\ndual_gpu=unknown");
        Check(DualProfile.Read(path).Mode=="Auto","Ignore invalid value on read");
        Write(path,"dual_gpu = 1.0\ndual_gpu = default");
        Check(DualProfile.Read(path).Mode=="Off","Default disables offload");
    }

    private static Tile Button(Form form,string name)
    {
        foreach(Control c in form.Controls)
            if(c is Tile && c.Text==name) return (Tile)c;
        throw new Exception("Missing control "+name);
    }

    private static void Picker(string path,string[] args)
    {
        string before="[picture]\nframe_rate = 60\ndual_gpu = off\n";
        Write(path,before);
        using(var picker=new DualPicker(path,Idle,Guard) { Opacity=0 })
        {
            picker.Show();
            Check(Button(picker,"Off").Selected && !Button(picker,"Save Off").Enabled,"Draft follows profile");
            Check(picker.CancelButton==picker.AcceptButton && picker.ActiveControl==picker.CancelButton,
                "Cancel on Escape and initial Enter");
            Button(picker,"Test").PerformClick();
            Check(Button(picker,"Test").Selected && Button(picker,"Save Test").Enabled,"Preview Test");
            foreach(Control a in picker.Controls)
            {
                Check(picker.ClientRectangle.Contains(a.Bounds),"Picker control bounds");
                foreach(Control b in picker.Controls)
                    Check(a==b || !a.Bounds.IntersectsWith(b.Bounds),"Picker controls overlap");
            }
            if(args.Length>0)
            using(var image=new Bitmap(picker.Width,picker.Height))
            {
                picker.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                image.Save(Path.Combine(args[0],"dual-gpu.png"));
            }
            Button(picker,"Cancel").PerformClick();
            Check(Read(path)==before && picker.DialogResult==DialogResult.Cancel,"Cancel preserves profile");
        }
        using(var picker=new DualPicker(path,Idle,Guard) { Opacity=0 })
        {
            picker.Show();
            Button(picker,"Auto").PerformClick();
            Check(Read(path)==before,"Draft never writes");
            Button(picker,"Save Auto").PerformClick();
            Check(Read(path)==before.Replace("off","auto") && picker.DialogResult==DialogResult.OK,
                "Save a confirmed mode");
        }
        using(var busy=new DualPicker(path,delegate { return true; },Guard))
            Check(!Button(busy,"Off").Enabled && !Button(busy,"Save mode").Enabled,"Running game blocks edits");
        File.Delete(path);
        using(var missing=new DualPicker(path,Idle,Guard))
            Check(!Button(missing,"Test").Enabled && !File.Exists(path),"No first-run writes");
    }

    [STAThread]
    public static void Main(string[] args)
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        string dir=Directory.CreateDirectory(Path.Combine(Path.GetTempPath(),"vv-dual-"+Guid.NewGuid().ToString("N"))).FullName;
        string path=Path.Combine(dir,"settings.ini");
        try
        {
            Profile(path);
            Picker(path,args);
            Console.WriteLine("Dual GPU launcher tests passed ({0} checks on disposable profiles).",checks);
        }
        finally
        {
            if(File.Exists(path)) File.Delete(path);
            Directory.Delete(dir);
        }
    }
}
