using System;
using System.Drawing;
using System.IO;
using System.Windows.Forms;
using ViceVisorMods;

internal static class HomeTests
{
    private static void Check(bool ok,string reason)
    {
        if(!ok) throw new InvalidOperationException(reason);
    }

    private static Tile VisibleTile(Form panel,string text)
    {
        foreach(Control c in panel.Controls)
            if(c.Visible && c is Tile && c.Text==text) return (Tile)c;
        return null;
    }

    private static void CheckStoryPlay(string dir,string[] args)
    {
        var s=new Home.Status { Preview=new Version(0,7,3) };
        foreach(string receipt in new[]{"No signed receipt","Local files differ from 0.3.1","Local story build changed"}) {
            s.SetReceipt(receipt);
            Check(!s.LocalStory && !s.SignedUpdates && s.UsePreview,"only an exact enrolled pair enables local story Play");
        }
        s.SetReceipt("Local story build");
        Check(s.LocalStory && s.SignedUpdates && !s.HasPreview && !s.UsePreview && s.StoryLife,
            "regular Play includes Life and replaces the duplicate preview");
        s.StudioBroken=true;
        Check(!s.StoryLife && s.LifeAction=="Check Studio","local story keeps Studio repair separate");
        s.StudioBroken=false;
        s.StudioRecovery=true;
        Check(!s.StoryLife && s.LifeAction=="Recover Studio","local story keeps Studio recovery separate");
        s.StudioRecovery=false;
        foreach(bool hasStudio in new[]{false,true})
        {
            s.Studio=hasStudio;
            s.Paused=hasStudio;
            using(var form=new Home(dir,s) { ShowInTaskbar=false,Opacity=0 })
            {
                form.Show();
                var play=(Button)form.AcceptButton;
                Check(play.Enabled && play.Text=="Play Vice Visor" && play.AccessibleName.Contains("LOCAL STORY") &&
                    play.AccessibleDescription.Contains("hold Menu or Options") && play.AccessibleDescription.Contains("F10"),
                    "local story Play names both shortcuts");
                Check(s.StoryLabel==(s.Paused ? "LOCAL STORY   /   PAUSED" : "LOCAL STORY   /   AUTO UPDATE") &&
                    play.AccessibleDescription.Contains(s.Paused ? "Automatic updates paused" : "signed game updates"),
                    "visible and accessible update status agree");
                Check(VisibleTile(form,"Local preview  ·  0.7.3  ·  Story saves")==null &&
                    VisibleTile(form,"Play Life preview")==null && VisibleTile(form,"Open Updates")==null,
                    "enrolled story Play never offers a redundant preview");
                Tile studio=VisibleTile(form,"Start Vice Life");
                Check((studio!=null)==hasStudio && (!hasStudio || studio.AccessibleDescription.Contains("separate story saves")),
                    "only the separate Studio installation gets a second play button");
                Check(VisibleTile(form,"Vice Life").AccessibleDescription.Contains(hasStudio ? "Studio quick guide" : "Play Vice Visor"),
                    "Life guide follows the installed build");
                if(args.Length!=0)
                using(var image=new Bitmap(form.Width,form.Height))
                {
                    form.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                    using(var client=image.Clone(new Rectangle(form.PointToScreen(Point.Empty).X-form.Left,
                        form.PointToScreen(Point.Empty).Y-form.Top,Home.W,Home.H),image.PixelFormat))
                        client.Save(Path.Combine(args[0],hasStudio ? "home-local-studio.png" : "home-local-story.png"));
                }
            }
            using(var guide=new Handbook(true,hasStudio,false,true,true) { Opacity=0 })
            {
                guide.Show();
                Check(VisibleTile(guide,"Play preview")==null && guide.AccessibleDescription.Contains("local story build") &&
                    guide.AccessibleDescription.Contains("hold Menu or Options for 0.6 seconds"),"local controller shortcut on regular Play");
                guide.LifePage();
                Check((VisibleTile(guide,"Play studio")!=null)==hasStudio &&
                    guide.AccessibleDescription.Contains(hasStudio ? "Studio uses a separate save" : "Choose Play Vice Visor"),
                    "Life guide keeps the two save locations distinct");
                string life=guide.AccessibleDescription;
                Check(life.Contains(hasStudio ? "a separate save and Life wallet" : "your regular story save. Life money stays separate") &&
                    life.Contains("F5")==hasStudio && !life.Contains("Side gigs") &&
                    life.Contains("door check") && life.Contains("confirm inside"),
                    "regular Play and classic Studio use the right save, editor, work and home instructions");
            }
        }
        s.Studio=true;
        s.StoryWardrobe=true;
        using(var form=new Home(dir,s) { ShowInTaskbar=false,Opacity=0 })
        using(var guide=new Handbook(false,true,false,false,true,true) { Opacity=0 })
        {
            form.Show();
            guide.Show();
            guide.LifePage();
            Check(((Button)form.AcceptButton).AccessibleDescription.Contains("Change clothes") &&
                VisibleTile(form,"Vice Life").AccessibleDescription.Contains("Change clothes") &&
                guide.AccessibleDescription.Contains("regular save") && guide.AccessibleDescription.Contains("Change clothes") &&
                guide.AccessibleDescription.Contains("Studio uses a separate save"),"direct clothes path beside separate Studio");
        }
        using(var guide=new Handbook(false,false,false,false,true,true))
        {
            guide.LifePage();
            string life=guide.AccessibleDescription;
            Check(life.Contains("your regular story save") && life.Contains("Life money stays separate") &&
                life.Contains("Change clothes") && life.Contains("F5") && life.Contains("D-pad Right") &&
                !life.Contains("separate save"),"regular story wardrobe keeps the story save and offers the full editor");
        }
        s.StoryWardrobe=false;
        s.Studio=s.Paused=false;
        s.SetReceipt("Verified stable 0.3.1");
        Check(!s.LocalStory && s.UsePreview && s.StoryLabel=="STABLE  0.3.1   /   AUTO UPDATE",
            "returning to stable brings preview back");
    }

    private static string Digest(string path)
    {
        using(var hash=System.Security.Cryptography.SHA256.Create())
            return BitConverter.ToString(hash.ComputeHash(File.ReadAllBytes(path))).Replace("-","");
    }

    private static void CheckEMoto(string dir)
    {
        string home=Path.Combine(dir,Guid.NewGuid().ToString("N"));
        string regular=Path.Combine(home,"story");
        string[] models={"light-bee-x","ultra-bee","volta-72","ember-mx","xe-pro-r"};
        string[] controls={"VICE_VISOR_BIKE_LAB","VICE_VISOR_EMOTO","VICE_VISOR_ULTRA_1380"};
        string[] testFlags={"VICE_VISOR_STORY_BIKES","VICE_VISOR_RIDE_REPLAY","VICE_VISOR_BIKE_METERS","VICE_VISOR_BIKE_MOTOR_TRIAL",
            "VICE_VISOR_ELECTRIC_SOLO","LARP_INPUT_SCRIPT"};
        foreach(string profile in new[]{"runtime","mandy-play","preview","studio-life"})
        {
            bool mandy=profile=="mandy-play", life=profile=="studio-life", lucia=profile=="runtime";
            string root=Path.Combine(home,profile);
            string folder=Directory.CreateDirectory(Path.Combine(root,"e-moto")).FullName;
            string marker=Path.Combine(root,mandy ? "vice-visor-mandy.txt" : "vice-visor-local.txt");
            var plan=new System.Diagnostics.ProcessStartInfo { WorkingDirectory=root,UseShellExecute=false };
            var env=plan.EnvironmentVariables;
            env.Clear();
            Action<bool> verify=delegate(bool ready) {
                foreach(string key in controls) env[key]="inherited";
                foreach(string key in testFlags) env[key]="1";
                StudioRuntime.Configure(plan,regular,life,lucia,life);
                if(mandy) MandyPlay.Configure(plan);
                foreach(string key in controls)
                    Check(env[key]==(ready ? "1" : null),profile+" pack flag "+key);
                foreach(string key in testFlags) Check(env[key]==null,profile+" inherited ride test "+key);
                Check(env["LARP_DATA_DIR"]==(mandy || life ? Path.Combine(root,"data") : regular) &&
                    env["VICE_VISOR_LIFE_STORY"]==(life ? "1" : null) &&
                    env["VICE_VISOR_STORY_EDITOR"]==(lucia ? "1" : null),profile+" story isolation");
            };
            // Synthetic headers exercise launch policy without any personal models.
            for(int i=0;i<models.Length;i++) {
                verify(false);
                string file=Path.Combine(folder,models[i]+".vvbike");
                using(var writer=new BinaryWriter(File.Create(file))) {
                    writer.Write(System.Text.Encoding.ASCII.GetBytes("VVBK0001"));
                    writer.Write(616);
                    writer.Write(i+1);
                    writer.Write(i==0 || i==2 ? 0x10D323D555AC74DBUL : 0x502184DCCEADEC47UL);
                    writer.Write(new byte[592]);
                }
                File.WriteAllText(file+".sha256",Digest(file).ToLowerInvariant()+"\n");
            }
            verify(false);
            File.WriteAllText(marker,"fixture");
            verify(lucia || mandy);
            if(!lucia && !mandy) continue;
            string light=Path.Combine(folder,models[0]+".vvbike");
            string ultra=Path.Combine(folder,models[1]+".vvbike");
            string arctic=Path.Combine(folder,models[4]+".vvbike");
            byte[] arcticBytes=File.ReadAllBytes(arctic);
            File.Delete(arctic);
            verify(false); // Sidecar alone.
            File.Delete(arctic+".sha256");
            verify(true); // The original four still work together.
            File.WriteAllBytes(arctic,arcticBytes);
            verify(false); // Model alone.
            File.WriteAllText(arctic+".sha256",Digest(ultra));
            verify(false);
            File.Copy(ultra,arctic,true);
            verify(false); // Correct digest, wrong Manchez slot.
            byte[] wrongDonor=(byte[])arcticBytes.Clone();
            Array.Copy(File.ReadAllBytes(light),16,wrongDonor,16,8);
            File.WriteAllBytes(arctic,wrongDonor);
            File.WriteAllText(arctic+".sha256",Digest(arctic));
            verify(false);
            File.WriteAllBytes(arctic,arcticBytes);
            File.WriteAllText(arctic+".sha256",Digest(arctic));
            verify(true);
            string pin=light+".sha256";
            string valid=Digest(light);
            File.Delete(pin);
            verify(false);
            File.WriteAllText(pin,valid+"       ");
            verify(false);
            File.WriteAllText(pin,Digest(ultra));
            verify(false);
            File.WriteAllText(pin,valid);
            using(File.Open(light,FileMode.Open,FileAccess.Read,FileShare.None)) verify(false);
            verify(true);
            File.Copy(ultra,light,true);
            File.WriteAllText(pin,Digest(light));
            verify(false); // Correct digest, wrong bike in this slot.
        }
        Console.WriteLine("E-Moto launch passed for Lucia and Mandy, including incomplete packs and profile isolation.");
    }

    private static void CheckShortcutVisibility(string dir)
    {
        string root=Directory.CreateDirectory(Path.Combine(dir,Guid.NewGuid().ToString("N"))).FullName;
        string marker=Path.Combine(root,"hide-mods-shortcut");
        var sample=new Home.Status { HasMods=true };
        using(var first=new Home(root,sample) { ShowInTaskbar=false,Opacity=0 }) {
            first.Show();
            Check(VisibleTile(first,"Hide mods")!=null && VisibleTile(first,"Mods Manager")!=null,
                "show the installed manager by default");
            first.ToggleModsShortcut();
            Check(File.Exists(marker) && VisibleTile(first,"Mods Manager")==null,"hide only the manager shortcut");
        }
        using(var reopened=new Home(root,sample) { ShowInTaskbar=false,Opacity=0 }) {
            reopened.Show();
            Check(VisibleTile(reopened,"Show mods")!=null && VisibleTile(reopened,"Mods Manager")==null,
                "shortcut choice survives a fresh dashboard");
            var garage=VisibleTile(reopened,"Garage");
            var pad=VisibleTile(reopened,"Controller");
            var dual=VisibleTile(reopened,"Dual GPU");
            Check(garage.Left==24 && garage.Right<pad.Left && pad.Right<dual.Left && dual.Right==Home.W-24,
                "visible shortcuts fill the row without overlap");
            Check(VisibleTile(reopened,"Vice Life")!=null && VisibleTile(reopened,"Updates")!=null,
                "other tools stay available");
            reopened.ToggleModsShortcut();
            Check(!File.Exists(marker) && VisibleTile(reopened,"Mods Manager").Enabled &&
                garage.Left==275 && pad.Left==526 && dual.Left==777,"restore the four-card layout");
        }
    }

    private static void CheckCharacterPlay(string dir,string[] args)
    {
        string root=Directory.CreateDirectory(Path.Combine(dir,Guid.NewGuid().ToString("N"))).FullName;
        string hide=Path.Combine(root,"hide-character-mod");
        var s=new Home.Status { HasMods=true,StoryWardrobe=true };
        s.SetReceipt("Local story build");
        foreach(bool mandy in new[]{false,true}) {
            if(mandy) MandyPlay.WriteSelection(MandyPlay.Marker(root));
            s.ReadCharacter(root);
            Check(s.MandyInPlay==mandy && !s.CharacterProblem && s.RegularEditor!=mandy &&
                s.PlaySettings==(mandy ? Path.Combine(root,@"mandy-play\data\7952987A\settings.ini") : Home.Status.SettingsPath),
                "the selected Story profile owns the dashboard settings and wardrobe hint");
            using(var form=new Home(root,s) { ShowInTaskbar=false,Opacity=0 }) {
                form.Show();
                var play=(Button)form.AcceptButton;
                string who=mandy ? "Mandy" : "Lucia";
                var choice=VisibleTile(form,"Switch character");
                Check(choice!=null && choice.Enabled && choice.TabStop && choice.AccessibleName.Contains(who) &&
                    choice.AccessibleDescription.Contains("copy") && choice.Top>play.Bottom && choice.Width==play.Width,
                    "the secondary Story action identifies the selected character and explains separate progress");
                Check(play.Text=="Play Vice Visor" && play.Enabled && play.AccessibleName.Contains(who) &&
                    play.AccessibleDescription.Contains(mandy ? "separate saves" : "regular saves") &&
                    play.AccessibleDescription.Contains("F5")!=mandy &&
                    VisibleTile(form,"Vice Life").AccessibleDescription.Contains("Change clothes")!=mandy &&
                    VisibleTile(form,"Dual GPU").AccessibleDescription.Contains("Mandy")==mandy,
                    "Play remains the default and the editor and settings follow the selected profile");
                if(args.Length!=0)
                using(var image=new Bitmap(form.Width,form.Height)) {
                    form.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                    using(var client=image.Clone(new Rectangle(form.PointToScreen(Point.Empty).X-form.Left,
                        form.PointToScreen(Point.Empty).Y-form.Top,Home.W,Home.H),image.PixelFormat))
                        client.Save(Path.Combine(args[0],mandy ? "home-mandy.png" : "home-lucia.png"));
                }
                form.ToggleModsShortcut();
                Check(!choice.Visible && !choice.TabStop && play.AccessibleName.Contains(who) &&
                    MandyPlay.Selected(root)==mandy,"hiding Mods never switches characters");
                form.ToggleModsShortcut();
                Check(choice.Visible && choice.TabStop,"showing Mods restores the character shortcut");
            }
        }
        using(var guide=new Handbook(false,localStory:true,storyWardrobe:true,mandyInPlay:true)) {
            guide.LifePage();
            Check(guide.AccessibleDescription.Contains("Mandy has separate story saves") &&
                !guide.AccessibleDescription.Contains("F5"),"Mandy never suggests the regular editor");
        }
        File.WriteAllText(hide,"");
        using(var form=new Home(root,s) { ShowInTaskbar=false,Opacity=0 }) {
            form.Show();
            Check(VisibleTile(form,"Switch character")==null && VisibleTile(form,"Mods Manager")!=null &&
                ((Button)form.AcceptButton).AccessibleName.Contains("Mandy"),"the separate character preference survives a new session");
        }
        File.Delete(hide);
        s.Playing=true;
        using(var form=new Home(root,s) { ShowInTaskbar=false,Opacity=0 }) {
            form.Show();
            Check(!VisibleTile(form,"Switch character").Enabled,"close the game before switching");
        }
        s.Playing=false;
        s.Studio=true;
        s.Preview=new Version(0,7,3);
        s.SetReceipt("No signed receipt");
        using(var form=new Home(root,s) { ShowInTaskbar=false,Opacity=0 }) {
            form.Show();
            var choice=VisibleTile(form,"Switch character");
            var preview=VisibleTile(form,"Local preview  ·  0.7.3  ·  Story saves");
            Check(choice.Right<preview.Left && preview.Right==491 && preview.Width>=140,
                "the local preview and character selector share the row without overlap");
            form.ToggleModsShortcut();
            Check(preview.Width==300 && preview.Left==191,"preview expands when the character shortcut is hidden");
            form.ToggleModsShortcut();
        }
        File.WriteAllText(MandyPlay.Marker(root),"unknown");
        s.ReadCharacter(root);
        using(var form=new Home(root,s) { ShowInTaskbar=false,Opacity=0 }) {
            form.Show();
            Check(s.CharacterProblem && !((Button)form.AcceptButton).Enabled && !VisibleTile(form,"Dual GPU").Enabled &&
                VisibleTile(form,"Switch character").Enabled,"an unknown selection never falls back to regular Play or settings");
        }
    }

    private static void CheckVerifiedStory(string dir)
    {
        var s=new Home.Status { Preview=new Version(0,7,3) };
        foreach(string version in new[]{"0.4.0","0.4.1","0.10.0","1.0.0"}) {
            s.SetReceipt("Verified stable "+version);
            Check(s.StableStory && s.StoryTools && s.StoryLife && !s.LocalStory &&
                !s.HasPreview && !s.UsePreview && s.SignedUpdates &&
                s.StoryLabel=="STABLE  "+version+"   /   AUTO UPDATE",
                "verified story tools keep the signed label without a local pin");
        }
        s.SetReceipt("Verified stable 0.4.0");
        s.Paused=true;
        using(var form=new Home(dir,s) { ShowInTaskbar=false,Opacity=0 })
        using(var guide=new Handbook(true,hasPreview:true,stableStory:s.StableStory) { Opacity=0 })
        {
            form.Show();
            var play=(Button)form.AcceptButton;
            Check(play.AccessibleName.Contains("STABLE  0.4.0") && play.AccessibleDescription.Contains("hold Menu or Options") &&
                play.AccessibleDescription.Contains("Automatic updates paused") && !play.AccessibleDescription.Contains("Change clothes"),
                "pausing updates retains controller support without promising the optional wardrobe");
            Check(VisibleTile(form,"Play Life preview")==null && VisibleTile(form,"Open Updates")==null &&
                VisibleTile(form,"Vice Life").AccessibleDescription.Contains("Play Vice Visor") &&
                VisibleTile(form,"Dual GPU").AccessibleDescription.Contains("Story mode"),
                "stable Play owns Life and Dual GPU instead of the old preview");
            guide.Show();
            Check(VisibleTile(guide,"Play preview")==null && guide.AccessibleDescription.Contains("hold Menu or Options") &&
                !guide.AccessibleDescription.Contains("local story build"),"stable controller instructions");
            guide.LifePage();
            Check(guide.AccessibleDescription.Contains("Choose Play Vice Visor"),"stable Life guide");
        }
        s.Studio=true;
        Check(!s.StoryLife && !s.HasPreview && s.LifeAction=="Start Vice Life","Studio remains separate");
        s.DedicatedLife=true;
        Check(s.StudioAction=="--life" && s.LifeAction=="Play Vice Life","dedicated Life retains its own launch");
        s.Studio=false;
        s.StudioBroken=true;
        Check(!s.StoryLife && s.LifeAction=="Check Vice Life","no redirection of broken Life to Story saves");
        s.StudioBroken=s.DedicatedLife=s.Paused=false;
        foreach(string receipt in new[]{"Verified stable 0.3.1","Verified stable 0.3.99"}) {
            s.SetReceipt(receipt);
            Check(s.SignedUpdates && !s.StoryTools && !s.StoryLife && s.UsePreview,"legacy stable keeps preview access");
        }
        foreach(string receipt in new[]{"Local files differ from 0.4.0","Verified stable 0.4","Verified stable 0.4.0.0",
            "Verified stable 0.4.0-preview","Verified stable 0.04.0","No signed receipt"}) {
            s.SetReceipt("Verified stable 0.4.0");
            s.SetReceipt(receipt);
            Check(!s.StoryTools && !s.SignedUpdates && s.UsePreview,"invalid receipt clears stable controls");
        }
    }

    [System.Runtime.InteropServices.DllImport("kernel32.dll",CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
    private static extern byte CreateSymbolicLink(string link,string target,uint flags);

    private static void ExpectIsolationFailure(string studio,string reason)
    {
        try { StudioRuntime.CheckIsolation(studio); }
        catch(InvalidDataException) { return; }
        throw new InvalidOperationException(reason);
    }

    private static void CheckStudio(string dir,string[] args)
    {
        string home=Path.Combine(dir,Guid.NewGuid().ToString("N"));
        string studio=Path.Combine(home,"studio"), regular=Path.Combine(home,"normal");
        foreach(bool isolated in new[]{false,true})
        {
            var plan=new System.Diagnostics.ProcessStartInfo {
                WorkingDirectory=isolated ? studio : regular, UseShellExecute=false
            };
            var env=plan.EnvironmentVariables;
            env["VICE_VISOR_STUDIO"]="inherited";
            env["VICE_VISOR_LIFE_STORY"]="inherited";
            env["VICE_VISOR_STORY_EDITOR"]="inherited";
            env["LARP_MODS_DIR"]="other-mods";
            env["LARP_NO_MODS"]="1";
            env["VISE_XINPUT_NO_BOOTSTRAP"]="1";
            env["LARP_MNK_BINDINGS"]="normal-bindings";
            StudioRuntime.Configure(plan,regular,isolated);
            Check(env["VICE_VISOR_LIFE_STORY"]==null,"dedicated Life cannot leak into regular Play or Studio");
            Check(env["VICE_VISOR_STORY_EDITOR"]==null,"no inherited story editor in Studio or plain Play");
            if(isolated)
                Check(env["VICE_VISOR_STUDIO"]=="1" && env["LARP_MODS_DIR"]==null &&
                    env["LARP_NO_MODS"]==null && env["VISE_XINPUT_NO_BOOTSTRAP"]==null &&
                    env["LARP_DATA_DIR"]==Path.Combine(studio,"data") &&
                    env["LARP_MNK_BINDINGS"]==Path.Combine(studio,"bindings.ini"),
                    "Studio saves, bindings and mods isolated from parent");
            else
                Check(env["VICE_VISOR_STUDIO"]==null && env["LARP_MODS_DIR"]=="other-mods" &&
                    env["LARP_NO_MODS"]=="1" && env["VISE_XINPUT_NO_BOOTSTRAP"]=="1" && env["LARP_DATA_DIR"]==regular &&
                    env["LARP_MNK_BINDINGS"]=="normal-bindings","normal and preview preserve existing overrides");
        }
        var solo=new Home.Status { Studio=true,DedicatedLife=true,Release="LOCAL STORY" };
        Check(solo.LifeAction=="Play Vice Life" && solo.StudioAction=="--life" && solo.StudioFolder=="studio-life",
              "new resident uses the dedicated launch action");
        solo.StoryWardrobe=true;
        using(var form=new Home(dir,solo) { ShowInTaskbar=false,Opacity=0 })
        using(var book=new Handbook(false,true,false,false,true,true,true) { ShowInTaskbar=false,Opacity=0 })
        {
            form.Show();
            Check(VisibleTile(form,"Play Vice Visor")!=null && VisibleTile(form,"Play Vice Life")!=null &&
                VisibleTile(form,"Start Vice Life")==null,"two distinct play destinations with a dedicated profile");
            book.Show();
            book.LifePage();
            Check(book.AccessibleDescription.Contains("3D appearance") && VisibleTile(book,"Play Vice Life")!=null &&
                VisibleTile(book,"Play studio")==null,"the Life guide uses its own onboarding and action");
            Check(book.AccessibleDescription.Contains("Play Vice Life has separate saves") &&
                book.AccessibleDescription.Contains("Side gigs") && book.AccessibleDescription.Contains("door check") &&
                !book.AccessibleDescription.Contains("Choose Play Vice Visor"),
                "the dedicated guide follows the isolated profile even when regular Play has the editor");
            if(args.Length!=0)
            foreach(Form window in new Form[]{form,book})
            using(var image=new Bitmap(window.Width,window.Height))
            {
                window.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                var origin=window.PointToScreen(Point.Empty);
                using(var client=image.Clone(new Rectangle(origin.X-window.Left,origin.Y-window.Top,
                    window.ClientSize.Width,window.ClientSize.Height),image.PixelFormat))
                    client.Save(Path.Combine(args[0],window==form ? "home-life.png" : "guide-life.png"));
            }
        }
        solo.Resident.Started=true;
        Check(solo.LifeAction=="Continue Vice Life","Life recognizes its returning resident");
        solo.Studio=false; solo.StudioBroken=true;
        Check(!solo.UsePreview && !solo.StoryLife && solo.LifeAction=="Check Vice Life","no fallback to the main save");
        var dedicated=new System.Diagnostics.ProcessStartInfo { WorkingDirectory=Path.Combine(home,solo.StudioFolder),UseShellExecute=false };
        dedicated.EnvironmentVariables["VICE_VISOR_STORY_EDITOR"]="1";
        StudioRuntime.Configure(dedicated,regular,true,false,true);
        var child=dedicated.EnvironmentVariables;
        Check(child["VICE_VISOR_LIFE_STORY"]=="1" && child["VICE_VISOR_STUDIO"]=="1" && child["VICE_VISOR_STORY_EDITOR"]==null &&
              child["LARP_DATA_DIR"]==Path.Combine(home,"studio-life","data") &&
              child["LARP_CACHE_DIR"]==Path.Combine(home,"studio-life","cache") &&
              child["LARP_MNK_BINDINGS"]==Path.Combine(home,"studio-life","bindings.ini"),"Life launches independently");
        try { StudioRuntime.Configure(dedicated,regular,false,false,true); throw new Exception("Life uses story folder"); }
        catch(InvalidDataException) {}
        var storyPlan=new System.Diagnostics.ProcessStartInfo { WorkingDirectory=regular, UseShellExecute=false };
        var story=storyPlan.EnvironmentVariables;
        story["LARP_MODS_DIR"]="mandy-folder";
        story["LARP_NO_MODS"]="1";
        story["LARP_DATA_DIR"]=Path.Combine(studio,"data");
        story["LARP_MNK_BINDINGS"]="regular-bindings";
        story["VICE_VISOR_STUDIO"]="1";
        story["VISE_XINPUT_NO_BOOTSTRAP"]="1";
        StudioRuntime.Configure(storyPlan,regular,false,true);
        Check(story["VICE_VISOR_STORY_EDITOR"]=="1" && story["VICE_VISOR_STUDIO"]==null &&
            story["LARP_DATA_DIR"]==regular && story["LARP_MNK_BINDINGS"]=="regular-bindings" &&
            story["LARP_MODS_DIR"]==null && story["LARP_NO_MODS"]==null && story["VISE_XINPUT_NO_BOOTSTRAP"]==null,
            "regular wardrobe keeps story data and bindings and excludes inherited mods");
        try { StudioRuntime.Configure(storyPlan,regular,true,true); throw new Exception("mixed editor profiles"); }
        catch(InvalidDataException) {}
        Check(!Directory.Exists(home),"configuring child environments creates no user files");
        foreach(string name in new[]{"vodka.exe",@"mods\ViceVisor.asi",@"mods\ViceHook.dll",
            "vise.ini",@"profiles\1.0.2.1.json",@"profiles\natives.1.0.2.1.json",
            "xinput1_4.dll","vise_core.dll",@"plugins\modmee.asi",@"plugins\modmee_core\modmee_core.dll"})
        {
            string file=Path.Combine(studio,name);
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            File.WriteAllText(file,"fixture");
        }
        string settings=Path.Combine(studio,@"data\7952987A\settings.ini");
        string hash=Digest(Path.Combine(studio,"vodka.exe"));
        Check(!StudioRuntime.ValidateStory(studio),"editor files alone cannot enable regular wardrobe");
        string marker=Path.Combine(studio,StudioRuntime.WardrobeMarker);
        foreach(string invalid in new[]{"","regular-v1","regular-v1\nshort","elsewhere\n"+hash,
            "regular-v1\n"+hash+"\nextra","regular-v1\n"+new string('A',120)}) {
            File.WriteAllText(marker,invalid);
            try { StudioRuntime.StoryCore(studio); throw new Exception("accepted invalid story marker"); }
            catch(InvalidDataException) {}
        }
        File.WriteAllLines(marker,new[]{"life-v1",hash});
        Check(StudioRuntime.EditorRegistration(studio,"life-v1")==hash,"separate Life editor registration");
        try { StudioRuntime.StoryCore(studio); throw new Exception("accepted Life core on story save"); }
        catch(InvalidDataException) {}
        File.WriteAllLines(marker,new[]{"regular-v1",hash});
        try { StudioRuntime.EditorRegistration(studio,"life-v1"); throw new Exception("accepted regular core on Life save"); }
        catch(InvalidDataException) {}
        Check(StudioRuntime.StoryCore(studio)==hash,"explicit wardrobe registration");
        try { StudioRuntime.ValidateStory(studio); throw new Exception("accepted unverified native editor files"); }
        catch(InvalidDataException) {}
        File.Delete(marker);
        File.WriteAllLines(Path.Combine(studio,"engine-version.txt"),new[]{"0.7.3",hash,hash});
        Check(!StudioRuntime.Available(studio) && !File.Exists(settings),"never fall back to regular settings");
        Directory.CreateDirectory(Path.GetDirectoryName(settings));
        File.WriteAllText(settings,"[picture]");
        string saves=Directory.CreateDirectory(Path.Combine(studio,@"data\7952987A\saves")).FullName;
        ExpectIsolationFailure(studio,"Studio needs a seeded saves folder");
        Directory.CreateDirectory(Path.Combine(saves,"slot"));
        File.WriteAllText(Path.Combine(saves,@"slot\story.dat"),"fixture");
        StudioRuntime.CheckIsolation(studio);
        foreach(string extra in new[]{"ViceHook.dll",@"mods\mandy-love.asi",@"mods\second.DLL",@"plugins\TRAINER.ASI"})
        {
            string file=Path.Combine(studio,extra);
            File.WriteAllText(file,"fixture");
            try { ExpectIsolationFailure(studio,"unexpected plugin accepted: "+extra); }
            finally { File.Delete(file); }
        }
        // Windows may restrict symlink creation. Both the target and links
        // live entirely inside this disposable fixture.
        Directory.CreateDirectory(regular);
        foreach(string name in new[]{@"saves\linked-slot","ram-assist"})
        {
            string link=Path.Combine(Path.GetDirectoryName(settings),name);
            if(CreateSymbolicLink(link,regular,3)==0 && CreateSymbolicLink(link,regular,1)==0)
            {
                Console.WriteLine("Studio link test unavailable on this host: "+name);
                continue;
            }
            try { ExpectIsolationFailure(studio,"Studio accepted linked data: "+name); }
            finally { Directory.Delete(link); }
        }
        StudioRuntime.CheckIsolation(studio);
        Check(!StudioRuntime.Available(studio),"incompatible ViceHook must be rejected");

        foreach(bool playing in new[]{true,false})
        using(var guide=new Handbook(false,true,playing) { Opacity=0 })
        {
            int toggles=0;
            guide.UpdateControl(false,false,false,delegate(bool enable) {
                Check(enable==(toggles!=1),"Studio update toggle direction");
                toggles++;
            });
            guide.Show();
            Check(VisibleTile(guide,"Play studio")==null,"Studio launch only on Vice Life");
            Check(VisibleTile(guide,"Enable updates")==null,"Studio controls only on Vice Life");
            guide.LifePage();
            Tile action=VisibleTile(guide,"Play studio");
            Tile toggle=VisibleTile(guide,"Enable updates");
            Check(toggle!=null && toggle.Enabled!=playing && toggle.TabStop &&
                guide.ClientRectangle.Contains(toggle.Bounds),"Studio update control access");
            toggle.PerformClick();
            if(!playing) {
                Check(toggle.Text=="Pause updates","Studio enrolled");
                toggle.PerformClick();
                Check(toggle.Text=="Resume updates","Studio paused");
                toggle.PerformClick();
                Check(toggle.Text=="Pause updates","Studio resumed");
            }
            Check(toggles==(playing ? 0 : 3),"no Studio changes during play");
            guide.Page(true);
            Check(!toggle.Visible,"hide Studio controls when switching tabs");
            guide.LifePage();
            Check(action!=null && action.Enabled!=playing && action.TabStop &&
                action.AccessibleName.Contains("separate save") && guide.AccessibleDescription.Contains("F5") &&
                guide.AccessibleDescription.Contains("F10"),"Studio launch status, keys and separate saves");
            Check(guide.ClientRectangle.Contains(action.Bounds),"Studio button inside guide");
            foreach(Control control in guide.Controls)
                Check(control==action || !control.Visible || !action.Bounds.IntersectsWith(control.Bounds),
                    "Studio button clear of other guide actions");
            if(!playing && args.Length!=0)
            using(var image=new Bitmap(guide.Width,guide.Height))
            {
                guide.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                using(var client=image.Clone(new Rectangle(guide.PointToScreen(Point.Empty).X-guide.Left,
                    guide.PointToScreen(Point.Empty).Y-guide.Top,guide.ClientSize.Width,guide.ClientSize.Height),image.PixelFormat))
                    client.Save(Path.Combine(args[0],"life-studio.png"));
            }
            action.PerformClick();
            Check((guide.DialogResult==DialogResult.OK)==!playing,"only enabled Studio submits the launch");
        }
    }

    private static void CheckSourceChoice(string root)
    {
        string home=Directory.CreateDirectory(Path.Combine(root,Guid.NewGuid().ToString("N"))).FullName;
        const string sha="a12f892391abcd12345678ab1234567890abcdef";
        string folder=Path.Combine(home,"sources",sha.Substring(0,12)+"-99ff11223344");
        foreach(string file in new[]{".larp-root","Cargo.toml","Cargo.lock","rust-toolchain.toml",
            @".cargo\config.toml",@"scripts\build-vice-visor-plugin.ps1",@"plugins\vice-visor\plugin.cpp",
            @"apps\larp\src\main.rs",@"apps\larp\build.rs",@"crates\larp-hle\src\settings\visor.rs",
            @"shaders\replace\README.md",@"third-party\libdeflate-1.27\libdeflate.h"})
        {
            string path=Path.Combine(folder,file);
            Directory.CreateDirectory(Path.GetDirectoryName(path));
            File.WriteAllText(path,"fixture");
        }
        string manifest=Path.Combine(folder,@"apps\larp\Cargo.toml");
        File.WriteAllText(manifest,"[package]\nversion = \"0.7.3\"\n[dependencies]\nversion = \"0.0.0\"\n");
        var selected=SourceChoice.From(folder,sha);
        selected.Save(home);
        var loaded=SourceChoice.Load(home);
        Check(loaded.Commit==sha && loaded.Folder==folder && loaded.Engine.ToString()=="0.7.3" && loaded.NeedsBuild,
              "checked source selection survives restart");
        string result=Path.Combine(home,@"builds\20261214-114455-12345abcde");
        string runner=Path.Combine(result,"vodka.exe"),plugin=Path.Combine(result,@"mods\ViceVisor.asi");
        Directory.CreateDirectory(Path.GetDirectoryName(plugin));
        File.WriteAllText(runner,"test runner");
        File.WriteAllText(plugin,"test plugin");
        loaded.Result=result;
        loaded.Save(home);
        Check(!SourceChoice.Load(home).NeedsBuild && SourceChoice.Load(home).BuiltEngine==null,
            "an unstamped legacy copy remains available without guessing its version");
        File.WriteAllLines(Path.Combine(result,SourceBuild.BuildStamp),new[]{"0.7.3",Digest(runner),Digest(plugin)});
        Check(SourceChoice.Load(home).BuiltEngine==new Version(0,7,3) &&
            SourceChoice.ActiveEngine(result,runner)==null,"test label cannot stand in for a Play label");
        File.WriteAllText(manifest,"[package]\nversion = \"0.7.5\"\n");
        var changed=SourceChoice.Load(home);
        Check(changed.NeedsBuild && changed.BuiltEngine==new Version(0,7,3) &&
            changed.Engine==new Version(0,7,5),"a newer source cannot relabel an older test binary");
        string marker=Path.Combine(home,"engine-version.txt");
        File.WriteAllLines(marker,new[]{"0.7.3",Digest(runner),Digest(plugin)});
        Check(SourceChoice.ActiveEngine(home,runner).ToString()=="0.7.3","active version checks both hashes");
        const string current="Verified stable 0.4.0",next="Verified stable 0.4.1",future="Verified stable 0.5.0";
        var known=SourceChoice.PlayEngine(current,home,runner);
        Check(known==new Version(0,7,3) && SourceChoice.PlayEngine(next,home,runner)==known &&
            RuntimePanel.CanOffer("Available 0.4.1 from GitHub.",current,known,false) &&
            RuntimePanel.CanOffer("Available 0.4.2 (staged).",next,known,false),
            "the engine display must not block signed Play updates");
        string localStamp=Path.Combine(result,"engine-version.txt");
        File.WriteAllLines(localStamp,new[]{"0.7.5",Digest(runner),Digest(plugin)});
        Check(SourceChoice.PlayEngine("Verified stable 0.4.2",home,runner)==known,
            "the final unversioned signed release still identifies the 0.7.3 engine");
        Version engine=new Version(0,7,6);
        Check(SourceChoice.PlayEngine(future,home,runner,engine)==engine &&
            SourceChoice.PlayEngine("Local story build",home,runner,engine)!=engine,
            "only a verified receipt can override the current pair stamp");
        File.WriteAllText(manifest,"[package] # runner\nversion = \"0.7.6\"\n");
        Check(SourceChoice.Load(home).NeedsBuild && SourceChoice.Load(home).Engine==engine,
            "source has advanced again, the existing test build has not");
        File.WriteAllLines(Path.Combine(result,SourceBuild.BuildStamp),new[]{"0.7.6",Digest(runner),Digest(plugin)});
        Check(!SourceChoice.Load(home).NeedsBuild && SourceChoice.Load(home).BuiltEngine==engine &&
            SourceChoice.PlayEngine("Verified stable 0.4.2",home,runner)==known,
            "completed test build changes only the source panel, not regular Play");
        var newer=SourceChoice.PlayEngine(future,home,runner);
        Check(newer==new Version(0,7,5) && SourceChoice.PlayEngine(next,home,runner)==known &&
            RuntimePanel.CanOffer("Available 0.5.1 from GitHub.",future,newer,false),
            "a newer stamped engine takes priority over a legacy label without changing known releases");
        Check(!RuntimePanel.CanOffer("Available 0.5.1 from GitHub.","No signed receipt",newer,false) &&
            RuntimePanel.CanOffer("Available 0.5.1 from GitHub.","Local story build",newer,false),
            "only enrolled local builds can accept the signed offer when stamped");
        File.Delete(localStamp);
        Check(SourceChoice.PlayEngine(future,home,runner)==known,"legacy dashboard stamp fallback");
        File.WriteAllText(plugin,"different");
        Check(SourceChoice.ActiveEngine(home,runner)==null,"stale plugin fingerprint");
        Check(SourceChoice.PlayEngine(future,home,runner)==null &&
            SourceChoice.PlayEngine("Local files differ from 0.4.1",home,runner)==null,
            "no inferred engine for a future or changed pair with a stale stamp");
        var tampered=SourceChoice.Load(home);
        Check(tampered.BuiltEngine==null && tampered.NeedsBuild && File.Exists(plugin),
            "changed test plugin requests a rebuild and leaves the existing files intact");
        File.WriteAllText(plugin,"test plugin");
        File.WriteAllText(runner,"different");
        Check(SourceChoice.ActiveEngine(home,runner)==null,"stale runner fingerprint");
        File.Delete(plugin);
        Check(SourceChoice.Load(home).NeedsBuild,"missing artifact needs rebuilding");
        SourceChoice.From(folder).Save(home);
        Check(SourceChoice.Load(home).Commit==sha,"manual folder choices stay transient");
        File.Delete(Path.Combine(folder,"Cargo.lock"));
        Check(SourceChoice.Load(home)==null,"invalidated snapshot can be replaced with a fresh download");
        File.WriteAllLines(Path.Combine(home,@"sources\selection.txt"),new[]{sha,@"..\other",""});
        Check(SourceChoice.Load(home)==null,"private source selection cannot escape its folder");
        const string verified="Verified stable 0.3.1",available="Available 0.3.2 from GitHub.";
        var latestTest=new Version(0,7,6);
        var selectedTest=new SourceChoice { Engine=new Version(0,7,3) };
        Check(RuntimePanel.BuildGuide(latestTest,null).Contains("Update source") &&
              RuntimePanel.BuildGuide(latestTest,selectedTest).Contains("behind VODKA 0.7.6"),
              "Guide distinguishes the upstream release from an older checkout");
        selectedTest.Engine=latestTest;
        Check(RuntimePanel.BuildGuide(latestTest,selectedTest).Contains("compile VODKA 0.7.6"),
              "Guide names the exact version Build will compile");
        selectedTest.Result="fixture";
        selectedTest.BuiltEngine=latestTest;
        Check(RuntimePanel.BuildGuide(null,selectedTest).Contains("Open builds"),
              "A ready copy is discoverable offline");
        var stable=new Version(0,7,5);
        string advisory=RuntimePanel.CompareVodka(new Version(0,7,3),stable);
        Check(advisory.Contains("0.7.5 on GitHub") && advisory.Contains("Play 0.7.3") &&
            !RuntimePanel.CanOffer(advisory,verified,known,false),
            "An upstream VODKA release is never a signed Vice Visor update");
        Check(RuntimePanel.CompareVodka(stable,stable).Contains("matches") &&
            RuntimePanel.CompareVodka(new Version(0,7,10),stable).Contains("ahead") &&
            RuntimePanel.CompareVodka(null,stable).Contains("unknown"),
            "No downgrade or false 'current' claim for an unidentified Play engine");
        Check(RuntimePanel.CanOffer(available,verified,null,false) &&
            RuntimePanel.CanOffer(available,"No signed receipt",null,false),"signed release and explicit first install eligible");
        Check(!RuntimePanel.CanOffer("Current version 0.3.1.",verified,null,false) &&
              !RuntimePanel.CanOffer(available,verified,known,true) &&
              !RuntimePanel.CanOffer(available,"Recovery pending",null,false) &&
              !RuntimePanel.CanOffer(available,"No signed receipt",known,false) &&
              !RuntimePanel.CanOffer(available,"Local files differ from 0.3.1",null,false) &&
              !RuntimePanel.CanOffer(available,"Local files differ from 0.4.1",known,false),
              "no install offer for local rebuilds, paused or current releases");
    }

    private static void CheckPrompt(RuntimePrompt prompt,string action,string fixture,string[] args)
    {
        using(prompt)
        {
            prompt.Opacity=0;
            prompt.Show();
            var cancel=VisibleTile(prompt,"Cancel");
            var proceed=VisibleTile(prompt,action);
            Check(cancel!=null && proceed!=null,"confirmation actions");
            Check(prompt.ActiveControl==cancel && prompt.AcceptButton==cancel &&
                prompt.CancelButton==cancel && cancel.DialogResult==DialogResult.Cancel,
                "Enter and Escape must cancel by default");
            Check(proceed.DialogResult==DialogResult.OK && proceed.AccessibleName==action,
                "only the named action should approve");
            foreach(Control a in prompt.Controls)
            {
                Check(prompt.ClientRectangle.Contains(a.Bounds),"confirmation controls outside prompt");
                foreach(Control b in prompt.Controls)
                    Check(a==b || !a.Bounds.IntersectsWith(b.Bounds),"confirmation controls overlap");
            }
            if(args.Length!=0)
            using(var image=new Bitmap(prompt.Width,prompt.Height))
            {
                prompt.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                image.Save(Path.Combine(args[0],fixture+".png"));
            }
            cancel.PerformClick();
            Check(prompt.DialogResult==DialogResult.Cancel,"cancel never confirms");
        }
    }

    private static void CheckLifeRecords(string studio,string record,string stats)
    {
        string original=stats+"-\n-\n-\n-\n";
        string legacy="VV-LIFE-1 0\nLucia\n"+original+"Jason\n"+original+"Mandy\n"+original;
        File.WriteAllText(record,legacy);
        var old=LifeSummary.Read(studio);
        Check(old.Started && !old.Unknown && old.Name=="LUCIA" && File.ReadAllText(record)==legacy,
            "original Life records have no outfit, gigs or doorways");

        string points="-\n-\n-\n-\n-\n-\n-\n";
        string book="VV-LIFE-3 2\nAlex\n"+stats+"0\n2 3 -\n"+points+
            "Sam\n"+stats+"1\n1 0 market -12.75 9 1\n"+points+
            "Jordan\n"+stats.Replace("1450 1 ","300 4 ")+"9\n0 0 race 0 35 8\n"+points;
        File.WriteAllText(record,book);
        var current=LifeSummary.Read(studio);
        var status=new Home.Status { Studio=true,DedicatedLife=true,Resident=current };
        Check(current.Started && !current.Unknown && current.Name=="JORDAN" && current.Cash==300 &&
            current.Day==4 && status.LifeAction=="Continue Vice Life" && File.ReadAllText(record)==book,
            "completed, market and race records keep Continue on the selected resident without rewriting the save");

        foreach(string invalid in new[]{
            "0 0 race NaN 35 8","0 0 race 0 35","0 0 market 0 35 100001","0 0 chase 0 35 8",
            "0 0 - 0","100000000 0 -","0 -1 -","0 0","0 0 race 0 35 8 9"
        }) {
            File.WriteAllText(record,book.Replace("0 0 race 0 35 8",invalid));
            Check(LifeSummary.Read(studio).Unknown,"reject invalid gig record "+invalid);
        }
        File.WriteAllText(record,book.Replace("market -12.75 9 1\n-","market -12.75 9 1\n0 0 0"));
        Check(LifeSummary.Read(studio).Unknown,"a shift cannot overlap a gig even for another resident");
        File.WriteAllText(record,book.Replace("2 3 -\n",""));
        Check(LifeSummary.Read(studio).Unknown,"each resident needs a gig record in version 3");
        File.WriteAllText(record,book.Replace("VV-LIFE-3","VV-LIFE-4"));
        Check(LifeSummary.Read(studio).Unknown,"reject unknown Life versions");
    }

    [STAThread]
    public static int Main(string[] args)
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        string dir=AppDomain.CurrentDomain.BaseDirectory;
        CheckStoryPlay(dir,args);
        CheckVerifiedStory(dir);
        CheckShortcutVisibility(dir);
        CheckCharacterPlay(dir,args);
        var sample=new Home.Status { Total=64,Available=42.4,HasMods=true,HasLogs=true };
        string config=Path.Combine(dir,Guid.NewGuid().ToString("N")+".ini");
        sample.ReadSettings(config);
        Check(sample.Dual=="Off" && sample.Ram=="Off","new install defaults");
        File.WriteAllText(config,"; dual_gpu = auto\r\nram_assist = auto\r\ndual_gpu = default\r\n");
        sample.ReadSettings(config);
        Check(sample.Ram=="Auto" && sample.Dual=="Off","existing settings");
        var saved="ram_assist = 128 GiB + guard\r\ndual_gpu = test ; guest setting\r\n";
        File.WriteAllText(config,saved);
        sample.ReadSettings(config);
        Check(sample.Ram=="128 GiB + guard" && sample.Dual=="Test","custom settings");
        Check(File.ReadAllText(config)==saved,"reading the profile must never save it");
        File.Delete(config);
        var refreshed=new Home.Status { Ram=sample.Ram,Dual=sample.Dual };
        refreshed.ReadSettings(config);
        Check(refreshed.Ram=="Off" && refreshed.Dual=="Off","missing settings must not show old mode labels");
        string studio=Directory.CreateDirectory(Path.Combine(dir,Guid.NewGuid().ToString("N"))).FullName;
        string record=Path.Combine(Directory.CreateDirectory(Path.Combine(studio,@"data\7952987A\ram-assist")).FullName,"vice-life.txt");
        Check(!LifeSummary.Read(studio).Started && !LifeSummary.Read(studio).Unknown,"new resident");
        string stats="1 0 3 2 1 2 2 0 0 1 0 1450 1 100 90 65 0 0 0 0 0 0 0 0\n";
        CheckLifeRecords(studio,record,stats);
        string fields=stats+"0\n-\n-\n-\n-\n-\n-\n-\n";
        string book="VV-LIFE-2 1\nLucia\n"+fields+"Joe Wilkes\n"+fields+"Mandy\n"+fields;
        File.WriteAllText(record,book);
        LifeSummary summary=LifeSummary.Read(studio);
        Check(summary.Started && summary.Name=="JOE WILKES" && summary.Day==1 && summary.Cash==1450 &&
            !summary.Unknown && File.ReadAllText(record)==book,"current resident, no edits");
        File.WriteAllText(record,book.Substring(0,book.Length-10));
        Check(LifeSummary.Read(studio).Unknown && !LifeSummary.Read(studio).Started,"do not present broken saves as new");
        File.WriteAllText(record,new string('x',4097));
        Check(LifeSummary.Read(studio).Unknown,"reject oversized life profiles");
        for(int i=0;i<7;i++)
        {
            sample.Playing=i==1;
            sample.Studio=i==3 || i==4 || i==6;
            sample.StudioBroken=i==5;
            sample.Resident=i==4 ? summary : new LifeSummary();
            sample.Release="STABLE  0.3.1";
            sample.Launcher="1.2.0";
            sample.StudioAuto=i==4 || i==6;
            sample.StudioPaused=i==6;
            sample.Preview=i==0 || i==6 ? null : new Version(0,7,3);
            sample.HasMods=i==0 || sample.Studio;
            if(i==0) sample.Ram="Auto";
            else sample.Ram="128 GiB + guard";
            using(var form=new Home(dir,sample))
            using(var image=new Bitmap(form.Width,form.Height))
            {
                form.ShowInTaskbar=false;
                form.Opacity=0;
                form.Show();
                form.DrawToBitmap(image,new Rectangle(0,0,image.Width,image.Height));
                var play=(Button)form.AcceptButton;
                Check(play.Enabled!=sample.Playing,"Play must respect an active game");
                Check(play.AccessibleDescription.Contains("F10") && !play.AccessibleDescription.Contains("hold Menu"),
                    "stable 0.3.1 opens with F10");
                var preview=VisibleTile(form,"Local preview  ·  0.7.3  ·  Story saves");
                Check((preview!=null)==(sample.Preview!=null && !sample.UsePreview),"no duplicate play actions");
                if(preview!=null)
                {
                    Check(preview.Enabled!=sample.Playing,"Offline preview must respect an active game");
                    Check(play!=preview && play.AccessibleName.Contains("STABLE"),"preview never becomes default");
                    Check(preview.TabStop && preview.AccessibleName==preview.Text &&
                        preview.AccessibleDescription.Contains("F10") && preview.AccessibleDescription.Contains("story saves"),
                        "preview keyboard access and save disclosure");
                }
                string[] actions={"Open Updates","Game running","Play Life preview","Start Vice Life",
                    "Continue Vice Life","Check Studio","Start Vice Life"};
                Tile lifeAction=null;
                foreach(Control c in form.Controls)
                    if(c!=play && c.Text==actions[i] && c.Visible) lifeAction=(Tile)c;
                Check(lifeAction!=null && lifeAction.Enabled!=sample.Playing && lifeAction.TabStop &&
                    lifeAction.AccessibleName==lifeAction.Text,"Life is a separate accessible non-default action");
                Check(!sample.Studio || lifeAction.AccessibleDescription.Contains("separate story saves"),"Studio saves explained");
                Check(!sample.UsePreview || lifeAction.AccessibleDescription.Contains("normal story saves"),"shared saves explained");
                Check(!sample.StudioBroken || !sample.UsePreview,"broken Studio never redirects players to regular saves");
                var titles=new System.Collections.Generic.HashSet<string>();
                foreach(Control a in form.Controls)
                {
                    titles.Add(a.Text);
                    if(a.Text=="Mods Manager") Check(a.Enabled==sample.HasMods,"manager detection");
                    if(a.Text=="Switch character") Check(!a.Visible && !a.TabStop,"no switch on an install without a registered wardrobe");
                    if(a.Text=="Community Pulse") Check(a.Enabled && a.TabStop && a!=form.AcceptButton &&
                        a.AccessibleDescription.Contains(Home.Community),"community stats are a separate browser action");
                    if(a.Text=="Vice Life") Check(a.Enabled && a.AccessibleDescription.Contains("F10") &&
                        a.AccessibleDescription.Contains("Studio quick guide")==sample.Studio,"in-game Life guide");
                    if(a.Text=="Dual GPU") Check(a.Enabled!=sample.Playing,"dual GPU settings require an idle game");
                    if(a.Text=="Vice Visor website") Check(a.Enabled && a.TabStop && a!=form.AcceptButton &&
                        a.AccessibleDescription.Contains("https://vice-visor.lovable.app/") &&
                        a.AccessibleDescription.Contains("F10"),"player site is optional, accessible and separate from Play");
                    Check(form.ClientRectangle.Contains(a.Bounds),"control outside form");
                    foreach(Control b in form.Controls)
                        Check(a==b || !a.Bounds.IntersectsWith(b.Bounds),"overlapping controls");
                }
                foreach(var action in new[]{"Mods Manager","Garage","Controller","Vice Life","Runtime","Updates",
                    "Logs","FPS guide","Credits","Buy Joe a coffee","Dual GPU","Vice Visor website","Community Pulse"})
                    Check(titles.Contains(action),"missing dashboard action "+action);
                if(args.Length!=0)
                using(var client=image.Clone(new Rectangle(form.PointToScreen(Point.Empty).X-form.Left,
                    form.PointToScreen(Point.Empty).Y-form.Top,Home.W,Home.H),image.PixelFormat))
                {
                    if(i==0)
                    using(var g=Graphics.FromImage(client))
                        Opening.DrawFrame(g,new Rectangle(602,62,432,192),1190);
                    client.Save(Path.Combine(args[0],i==0 ? "home.png" : i==1 ? "home-busy.png" :
                        i==3 ? "home-studio.png" : i==4 ? "home-resume.png" :
                        i==5 ? "home-repair.png" : i==6 ? "home-only-studio.png" : "home-preview.png"));
                }
                if(i==1) {
                    form.ResumeAfterExit(new Home.Status { Playing=true });
                    Check(!play.Enabled && !lifeAction.Enabled,"another active game keeps Play disabled");
                    form.ResumeAfterExit(new Home.Status { Playing=false,Studio=true });
                    Check(play.Enabled && play.Text=="Play Vice Visor" && lifeAction.Enabled,
                        "Play unlocks after a delayed shutdown without refocusing the dashboard");
                }
            }
        }
        foreach(bool playing in new[]{false,true})
        using(var guide=new Handbook(true,true,playing,true) { Opacity=0 })
        {
            guide.Show();
            Tile preview=VisibleTile(guide,"Play preview");
            Check(preview!=null && preview.TabStop && preview.Enabled!=playing &&
                  preview.AccessibleName.Contains("story saves") && VisibleTile(guide,"Play studio")==null,
                  "Controller preview must respect the active game and name the right save");
            Check(guide.AccessibleDescription.Contains("0.3.1 opens with F10") &&
                  guide.AccessibleDescription.Contains("hold Menu or Options"),"controller shortcuts by build");
            guide.LifePage();
            Check(!preview.Visible && VisibleTile(guide,"Play studio")!=null,"keep Studio and story launches separate");
            guide.Page(false);
            Check(!preview.Visible && VisibleTile(guide,"Play studio")==null,"hide play buttons during garage tour");
            guide.Page(true);
            preview.PerformClick();
            Check(guide.DialogResult==(playing ? DialogResult.None : DialogResult.Yes),"preview never requests Studio");
        }
        using(var guide=new Handbook(false) { Opacity=0 })
        {
            guide.Show();
            foreach(string page in new[]{"garage","controller","life"})
            {
                if(page=="life") VisibleTile(guide,"Vice Life").PerformClick();
                else guide.Page(page=="controller");
                Check(VisibleTile(guide,"Vice Life").Selected==(page=="life"),"Life page navigation");
                if(page=="life")
                    Check(guide.AccessibleDescription.Contains("Life preview") &&
                          guide.AccessibleDescription.Contains("your regular story save") &&
                          guide.AccessibleDescription.Contains("Life money stays separate") &&
                          guide.AccessibleDescription.Contains("F10") && guide.AccessibleDescription.Contains("Menu or Options") &&
                          guide.AccessibleDescription.Contains("Locked doors"),"Life keyboard, controller and home guide");
                int shown=0;
                foreach(Tile a in guide.Controls)
                {
                    if(!a.Visible) continue;
                    shown++;
                    Check(guide.ClientRectangle.Contains(a.Bounds),"guide control outside page");
                    foreach(Control b in guide.Controls)
                        Check(a==b || !b.Visible || !a.Bounds.IntersectsWith(b.Bounds),"guide controls overlap");
                    if(a.Top>110) { a.PerformClick(); Check(a.Selected,"garage tour preview not selected"); }
                }
                Check(shown==(page=="garage" ? 9 : 4),"guide navigation");
                if(args.Length==0) continue;
                using(var image=new Bitmap(guide.Width,guide.Height))
                {
                    guide.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                    using(var client=image.Clone(new Rectangle(guide.PointToScreen(Point.Empty).X-guide.Left,
                        guide.PointToScreen(Point.Empty).Y-guide.Top,guide.ClientSize.Width,guide.ClientSize.Height),image.PixelFormat))
                        client.Save(Path.Combine(args[0],page+".png"));
                }
            }
        }
        string resume=Updates.LauncherResume;
        string inherited=Environment.GetEnvironmentVariable(resume);
        Check(Home.ChildPlan(Application.ExecutablePath).EnvironmentVariables[resume]=="1",
            "Play continues the dashboard session without checking the launcher twice");
        foreach(string mode in new[]{"--preview","--studio","--mods","--character"})
            Check(Home.ChildPlan(Application.ExecutablePath,mode).EnvironmentVariables[resume]==inherited,
                "only regular Play marks the dashboard handoff");
        Check(Home.ChildPlan(Path.Combine(dir,"ViceVisor-Mods.exe")).EnvironmentVariables[resume]==inherited &&
            Environment.GetEnvironmentVariable(resume)==inherited,"no marker leaked to Mods Manager or the user's session");
        using(var padGuide=new Handbook(true,false,false,false,true) { Opacity=0,ShowInTaskbar=false }) {
            string sandbox=Path.Combine(dir,"test-pad");
            Directory.CreateDirectory(sandbox);
            var marker=Path.Combine(sandbox,"dualsense-effects-on");
            padGuide.ControllerEffects(sandbox);
            padGuide.Show();
            VisibleTile(padGuide,"DualSense FX   Off").PerformClick();
            Check(File.Exists(marker) && VisibleTile(padGuide,"DualSense FX   On").Selected,"explicit DualSense opt in");
            padGuide.LifePage();
            Check(VisibleTile(padGuide,"DualSense FX   On")==null,"only visible on controller tab");
            padGuide.Page(true);
            VisibleTile(padGuide,"DualSense FX   On").PerformClick();
            Check(!File.Exists(marker),"DualSense opt out");
            if(args.Length!=0) using(var image=new Bitmap(padGuide.Width,padGuide.Height)) {
                padGuide.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                image.Save(Path.Combine(args[0],"dualsense.png"));
            }
        }
        CheckStudio(dir,args);
        CheckEMoto(dir);
        CheckSourceChoice(dir);
        CheckPrompt(RuntimePrompt.ForUpdate(false,"Verified stable 0.3.1"),"Install update","update-confirm",args);
        CheckPrompt(RuntimePrompt.ForUpdate(false,"Verified stable 0.4.2","1.2.5 with VODKA 0.7.6",true),
            "Install update","update-engine",args);
        CheckPrompt(RuntimePrompt.ForUpdate(false,"No signed receipt"),"Install update","update-unknown",args);
        CheckPrompt(RuntimePrompt.ForUpdate(true,"Recovery pending"),"Recover files","update-recover",args);
        CheckPrompt(RuntimePrompt.ForBuild(@"C:\Code\Games & Projects\"+new string('V',150)),
            "Start build","build-confirm",args);
        Check(RuntimePanel.ProfileResult(0).Contains("in place"),"profile applied");
        Check(RuntimePanel.ProfileResult(1).Contains("could not"),"profile failed");
        Check(RuntimePanel.ProfileResult(2).Contains("administrator"),"profile needs approval");
        Check(RuntimePanel.ProfileResult(3).Contains("No applicable"),"no NVIDIA driver");
        var catalog=RuntimeFiles.Catalog;
        var rows=new RuntimeFiles.Row[catalog.Length];
        for(int i=0;i<catalog.Length;i++)
            rows[i]=new RuntimeFiles.Row { Index=i,Name=catalog[i].Name,Detail=catalog[i].Detail,
                Optional=catalog[i].Optional,Ready=i!=1,CanInstall=i==1,Status=i!=1 ? "Verified":"Missing" };
        using(var window=new RuntimePanel(dir,rows) { ShowInTaskbar=false, Opacity=0 })
        {
            window.Show();
            for(int i=0;i<4;i++)
            {
                if(i==1) VisibleTile(window,"Updates").PerformClick();
                if(i==2) {
                    Check(VisibleTile(window,"Advanced")!=null && VisibleTile(window,"Play Vice Visor")!=null,
                        "normal updates do not require a compiler");
                    VisibleTile(window,"Advanced").PerformClick();
                    Check(VisibleTile(window,"Hide advanced")!=null && !VisibleTile(window,"Build").Enabled,
                        "advanced tools require a source selection");
                    window.Log("Downloaded Vice Visor main at a12f892.");
                    window.SelectSource(new SourceChoice { Folder=@"C:\Preview\sources\a12f892",Commit="a12f892",
                        Engine=new Version(0,7,3) });
                }
                if(i==3) {
                    VisibleTile(window,"LarpCity").PerformClick();
                    foreach(string name in LarpCity.Vendors) Check(VisibleTile(window,name)!=null,"GPU choices are available");
                    Check(VisibleTile(window,"Play Series X")==null && VisibleTile(window,"Play Vice Visor")==null,
                        "uninstalled community edition cannot accidentally launch either game");
                }
                Check((VisibleTile(window,"Check for updates")!=null)==(i==1 || i==2),"update action visibility");
                Check((VisibleTile(window,"Check VODKA")!=null)==(i==1) &&
                    (VisibleTile(window,"Release notes")!=null)==(i==1),"VODKA actions belong to the updates guide");
                if(i==1) Check(!VisibleTile(window,"Release notes").Enabled,"no link before a verified upstream response");
                foreach(string text in new[]{"Update source","Choose folder","Build","Open builds"})
                    Check((VisibleTile(window,text)!=null)==(i==2),"advanced build action visibility "+text);
                if(i==2) Check(VisibleTile(window,"Build").Enabled,"build uses the selected source");
                int visible=0;
                foreach(Control a in window.Controls)
                {
                    if(!a.Visible) continue;
                    visible++;
                    Check(window.ClientRectangle.Contains(a.Bounds),"runtime controls outside form");
                    foreach(Control b in window.Controls)
                        Check(!b.Visible || a==b || !a.Bounds.IntersectsWith(b.Bounds),"runtime controls overlap");
                }
                Check(visible==(i==0 ? 8+catalog.Length : i==1 ? 9 : i==2 ? 11 : 9),"runtime page controls");
                if(args.Length==0) continue;
                using(var image=new Bitmap(window.Width,window.Height))
                {
                    window.DrawToBitmap(image,new Rectangle(Point.Empty,image.Size));
                    using(var client=image.Clone(new Rectangle(window.PointToScreen(Point.Empty).X-window.Left,
                        window.PointToScreen(Point.Empty).Y-window.Top,window.ClientSize.Width,window.ClientSize.Height),image.PixelFormat))
                        client.Save(Path.Combine(args[0],i==0 ? "runtime.png" : i==1 ? "builds.png" : i==2 ? "advanced.png" : "larpcity.png"));
                }
            }
            VisibleTile(window,"Runtime files").PerformClick();
            Check(VisibleTile(window,"Install missing").Enabled,"missing standard package can be installed");
            VisibleTile(window,"Updates").PerformClick();
            Check(VisibleTile(window,"Build").Enabled,"tab switch retains the selected source");
            foreach(Control c in window.Controls) if(c is TextBox) {
                var activity=(TextBox)c;
                Check(activity.ReadOnly && activity.Text.Contains("Source ready.") && !activity.Text.Contains("Install missing"),
                    "read-only activity survives tab changes without runtime scan hints");
                for(int i=0;i<12;i++) window.Log(new string('a',4500));
                window.Log("Newest message");
                Check(activity.TextLength<49000 && activity.Text.EndsWith("Newest message"),"recent log stays bounded");
            }
        }
        using(var window=new RuntimePanel(dir,rows) { StartOnUpdates=true,ShowInTaskbar=false,Opacity=0 })
        {
            window.Show();
            Check(VisibleTile(window,"Check for updates")!=null && VisibleTile(window,"Install missing")==null,
                "the Updates shortcut opens the correct page");
        }
        foreach(var row in rows)
        {
            row.Ready=!row.Optional;
            row.CanInstall=row.Optional;
            row.Status=row.Ready ? "Verified" : "Missing";
        }
        using(var window=new RuntimePanel(dir,rows,true) { ShowInTaskbar=false, Opacity=0 })
        {
            window.Show();
            Check(!VisibleTile(window,"Install missing").Enabled,"extras excluded by default");
            VisibleTile(window,"Include extras").PerformClick();
            Check(VisibleTile(window,"Install all missing").Enabled,"extras included on request");
            VisibleTile(window,"LarpCity").PerformClick();
            TextBox log=null;
            foreach(Control c in window.Controls) if(c.Visible && c is TextBox) log=(TextBox)c;
            Check(log!=null && log.TextLength>0,"LarpCity populated Activity first");
            string earlier=log.Text;
            VisibleTile(window,"Updates").PerformClick();
            Check(log.Visible && log.Text.StartsWith(earlier) && log.Text.Contains("updates-off") && log.Text.Contains(dir),
                "paused updates show how and where to resume after viewing LarpCity");
            string guidance=log.Text;
            VisibleTile(window,"Runtime files").PerformClick();
            VisibleTile(window,"Updates").PerformClick();
            Check(log.Text==guidance,"revisiting Updates does not duplicate the pause instructions");
            Check(!VisibleTile(window,"Updates paused").Enabled,"paused updates cannot install");
            Check(VisibleTile(window,"Check VODKA").Enabled,"paused players can explicitly check the upstream version");
        }
        Console.WriteLine("Dashboard, Vice Life guide, update and build controls, source selection, engine labels and runtime checks passed.");
        return 0;
    }
}
