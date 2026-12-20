using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Security.Cryptography;
using System.Threading;

namespace ViceVisorMods
{
    // The dashboard can fill holes in a VODKA installation. It never loads
    // these libraries, changes graphics settings or replaces an existing file.
    internal static class RuntimeFiles
    {
        private const long MaxDownload=512L*1024*1024, MaxMember=192L*1024*1024;
        private const string LaunchMutex=@"Local\ViceVisor.OfflineLaunch";

        internal sealed class Row
        {
            internal int Index;
            internal string Name, Status, Detail;
            internal bool Ready, CanInstall, Optional;
        }

        internal sealed class Member
        {
            internal readonly string Name, Sha, Source;
            internal Member(string name,string sha,string source=null)
            {
                foreach(string part in name.Split('/'))
                    if (part.Length==0 || part.EndsWith(".") || part.EndsWith(" ") ||
                        part.IndexOfAny(Path.GetInvalidFileNameChars())>=0)
                        throw new InvalidDataException("Invalid runtime destination.");
                Name=name;
                Sha=sha;
                Source=source??name;
            }
        }

        internal sealed class Package
        {
            internal readonly string Name, Detail, Url, ArchiveSha;
            internal readonly bool Optional;
            internal readonly Member[] Files;

            internal Package(string name,string detail,bool optional,string url,string archiveSha,params Member[] files)
            {
                Name=name; Detail=detail; Optional=optional;
                Url=url; ArchiveSha=archiveSha; Files=files;
            }
        }

        // Pinned to scripts/get-runtimes.ps1. Include the publishers' notices.
        // For ZIP packages verify both the container and each requested entry.
        // Only these explicit destination names are ever used on disk.
        internal static readonly Package[] Catalog = {
            new Package("Direct3D 12 Agility SDK 1.620.2", "Microsoft graphics support for VODKA.", false,
                "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg",
                "70489669C2BBEAF318B62D72B0AC3E753D521387BFC848C9763791C4E920BFCC",
                new Member("D3D12/D3D12Core.dll", "70A6D47D335B4A15180544C01A35B84474522A369DC582D85FE057313A3AEAA0", "build/native/bin/x64/D3D12Core.dll"),
                new Member("D3D12/LICENSE.txt", "C30B054818F141F016901BBB6260069BED3BDB0EE30BBAD52F389258EC1A50AF", "LICENSE.txt"),
                new Member("D3D12/LICENSE-CODE.txt", "903DF5512F7D02609FED0C780A9B704F5A3EEB6E4D84EBE42A29845C81899A3C", "LICENSE-CODE.txt")),
            new Package("SDL3 3.4.20", "Window, input and controller support.", false,
                "https://github.com/libsdl-org/SDL/releases/download/release-3.4.20/SDL3-3.4.20-win32-x64.zip",
                "368BED8B24E44AD9EA372990814F2343FCFB9E468ABB7F8F4A3BC146C7304752",
                new Member("SDL3.dll", "66844F10251CC1C10619ED5D8E4E3224F564900EE6D69BA87D63DE782ADDAE40"),
                new Member("sdl3-license.txt", "1C040B8271B37E5076359F8FD54240E371114112924D2DF81EF87C7D6A1DFDFD", "LICENSE.txt")),
            new Package("NVIDIA DLSS 310.9.16", "NVIDIA RTX image upscaling.", false,
                "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689",
                null,
                new Member("dlss/nvngx_dlss.dll", "D00B5B0AB29C3CA101B70C3A5ECB3A01B7EF33766A3383A28A18623083E6123E", "lib/Windows_x86_64/rel/nvngx_dlss.dll"),
                new Member("dlss/LICENSE.txt", "D4216E39EBEF5F9B50A6712EBB37BEEB5379862A67733A9999C651F21592AAF0", "LICENSE.txt")),
            new Package("NVIDIA DLSS Ray Reconstruction 310.9.16", "Optional ray reconstruction for RTX.", true,
                "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel",
                null,
                new Member("dlss/nvngx_dlssd.dll", "B49435AE346F227FEAFE7BBE937D88277EA0EE7323975EC06488F377FDB46CEE", "nvngx_dlssd.dll")),
            new Package("DLSS INT8 Accelerator 0.4.3-bugfix2", "Optional community accelerator by sdli1995.", true,
                "https://github.com/sdli1995/dlssg_for_sm86/releases/download/0.4.3-bugfix2/dlssg-release-0.4.3-bugfix2-x64.zip",
                "032735c063d372d52961ca4583d449fa2f800be74d5d6373da3ee9b574bc0860",
                new Member("dlss-int8/dlssg_sm86.dll", "898190FE1521027CD6B3A2A881A2558A993BE7DBF9C94EC90C6128E36F634A56", "version.dll"),
                new Member("dlss-int8/dlssg_sm86/backend/sm86_backend.dll", "2E73FF16DB16CF75BD9AECFDBE918520C112DB4595572602BAB0BE311E472FDB", "dlssg_sm86/backend/sm86_backend.dll"),
                new Member("dlss-int8/dlssg_sm86/kernels/fg_kernels.dll", "1B98A185873EDEFBFAC0FBC2874B1DA85289B84C963D340F87C7CC5E7EAFF7B3", "dlssg_sm86/kernels/fg_kernels.dll"),
                new Member("dlss-int8/dlssg_sm86/runtime/nvngx_dlssg.dll", "CADEE1AA6DB3907BABDC3285DA2AEBC4553D92B89C38BA3EAE8ABD8BBA1BEA72", "dlssg_sm86/runtime/nvngx_dlssg.dll"),
                new Member("dlss-int8/dlssg_sm86/sr/nvngx_dlss.dll", "858CCFF96360C3098DB9264CD6F13D04A027E09B6CE7AD5BBC297570E824B4F2", "dlssg_sm86/sr/nvngx_dlss.dll"),
                new Member("dlss-int8/dlssg_sm86/sr/sr_kernels.dll", "DA77FB2EE39137145545511B68A179C85942B32615DDC615DCC4807A9C48801C", "dlssg_sm86/sr/sr_kernels.dll"),
                new Member("dlss-int8/dlssg_sm86/rr/nvngx_dlssd.dll", "8BE37E0DA7A04852A84E45315F7D231CA59A3C3C71F6B4EA9680E883966B3CBF", "dlssg_sm86/rr/nvngx_dlssd.dll"),
                new Member("dlss-int8/dlssg_sm86/rr/rr_kernels.dll", "66450C1E516C8341323ADB95EB4B872B8165EE6BEC0EDC0C7919368C94D4CC7A", "dlssg_sm86/rr/rr_kernels.dll"),
                new Member("dlss-int8/THIRD_PARTY_NOTICES.txt", "4963071AAD4988B4B2323A35EB36AE0FBB23FABA3D50BE03CF0D85313F5206B9", "THIRD_PARTY_NOTICES.txt")),
            new Package("NVIDIA Reflex 2 Frame Warp 310.7", "Optional late camera adjustment on compatible RTX systems. Frame generation works without it.", true,
                "https://github.com/skuza-oss/vodka-runtimes/releases/download/latewarp-310.7",
                null,
                new Member("dlss/nvngx_latewarp.dll", "4CD075C1602458F731480DB39C8C84965FB15C36E77C5ECC3304A6C199A893D2", "nvngx_latewarp.dll")),
            new Package("NVIDIA Streamline 2.14.16", "NVIDIA frame generation and Reflex.", false,
                "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip",
                "32041E51DB0CAB709A271B72A352281B690C2ABBD669A827809401A5DD23956B",
                new Member("streamline/sl.interposer.dll", "B1D7395AEBD7B9722841D64DCF7433680020B6A8E421F851C16D5BA0C2182EDF", "bin/x64/sl.interposer.dll"),
                new Member("streamline/sl.common.dll", "38EEA3B4209AFC455636EA372B5933D65FCC13BECEC6C84D101DCFC4D8648F75", "bin/x64/sl.common.dll"),
                new Member("streamline/sl.dlss_g.dll", "3ED9538DF724993BEA8A050195A6A78B9C8C8A566D5B05ADE477AAB3C390E90F", "bin/x64/sl.dlss_g.dll"),
                new Member("streamline/sl.reflex.dll", "443577E869352436FF7EC8F4D9C90418D3E95368436CE219261E0F4F07A38122", "bin/x64/sl.reflex.dll"),
                new Member("streamline/sl.pcl.dll", "5698C38E722318681F215C9FE68E45B9BEDD51378ACC699D8EEE26E961E57770", "bin/x64/sl.pcl.dll"),
                new Member("streamline/nvngx_dlssg.dll", "8D59D49B36410DD6B62FEF2503A5871D347415BD85D943FA0848563A95DD50C7", "bin/x64/nvngx_dlssg.dll"),
                new Member("streamline/license.txt", "7B6F23E7D6F3AD6292F9308D2B42CDC3D82AE4E9B2ABB55F230279D83BEDD43D", "license.txt"),
                new Member("streamline/3rd-party-licenses.md", "CB251639994465F31D2178C16ACEDF1FF4F9CEF1C370A09782ED36D4C86C1DCA", "3rd-party-licenses.md"),
                new Member("streamline/nvngx_dlss.license.txt", "3027F23CA5A46DD9CB8183FBD522983A86F64D7DAAC5982912BF9F214671F294", "bin/x64/nvngx_dlss.license.txt"),
                new Member("streamline/reflex.license.txt", "EBF83C07FB3B2939908C3795D887AFDE3161C89A28BA391724EFC784CE1BDABE", "bin/x64/reflex.license.txt")),
            new Package("Universal MFG-Unlocker 1.7.3", "Community frame generation mod by dashdogy.", false,
                "https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.7.3/MFGUnlocker-v1.7.3.zip",
                "004A22747FD00AA0EA906B5D9A6F2F7EF35578631B7F3849DA73CBA811CD1222",
                new Member("mfg/MFGUnlocker.dll", "AE31D1D40AD47C017E7A61C94B40EE828475EBC544BF4A84711C70B7FA46DB7C", "MFGUnlocker.dll")),
            new Package("AMD FidelityFX SDK 2.4.0", "AMD upscaling and frame generation.", false,
                "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX",
                null,
                new Member("fsr/amd_fidelityfx_loader_dx12.dll", "E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB", "signedbin/amd_fidelityfx_loader_dx12.dll"),
                new Member("fsr/amd_fidelityfx_upscaler_dx12.dll", "AAD4FCCCCB29084A655F9A4F9F613BD22C8C03FB4A0F8840148CC6543B4CCACE", "signedbin/amd_fidelityfx_upscaler_dx12.dll"),
                new Member("fsr/amd_fidelityfx_framegeneration_dx12.dll", "E6843252F58B0341A0D80F6A20BC0D840643EE95BC48C22CAC08745344577BB6", "signedbin/amd_fidelityfx_framegeneration_dx12.dll"),
                new Member("fsr/LICENSE.md", "32357259B965D6A8001E9E508BA60EDA6034027C5923A7D226FFBAFF813C2BFB", "docs/license.md")),
            new Package("Intel XeSS SDK 3.0.2", "Intel upscaling and frame generation.", false,
                "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip",
                "88B8A373F30E33F3558A77A93E634F11B8132FC3047EA1A8EDEEAD32B8471990",
                new Member("xess/libxess.dll", "251659DD84A3E84DE67C886A4186E01F3ECA49B00641906FE38BB6B807E5D5B7", "bin/libxess.dll"),
                new Member("xess/libxess_fg.dll", "EC5E0C65E075570C6EDE72618BB666D0BE0C2E10B2EA9762C0FE8CB8E375AB27", "bin/libxess_fg.dll"),
                new Member("xess/libxell.dll", "D2030DCD694FDA8F2EC7E044B13E6DB8F0B56D4BA9113A5EFAD334E3F3DED8C7", "bin/libxell.dll"),
                new Member("xess/LICENSE.txt", "784BE42C39A4A4D03CF85D88E15E59D75828FCA773CE45B8DBFFFBD7EAF208DF", "LICENSE.txt"))
        };

        private static bool IsPlaying()
        {
            var processes=Process.GetProcessesByName("vodka");
            foreach(var process in processes) process.Dispose();
            return processes.Length!=0;
        }

        private static string Stock(string directory)
        {
            string local=Directory.GetParent(Path.GetFullPath(directory).TrimEnd('\\','/')).FullName;
            return Path.Combine(local,@"AmericasLauncher\sources\vodka\target\release");
        }

        internal static string Runner(string directory)
        {
            string preview=Path.Combine(Path.GetFullPath(directory),"runtime");
            string marker=Path.Combine(preview,"vice-visor-local.txt");
            CheckPath(marker);
            string exe=Path.Combine(File.Exists(marker) ? preview : Stock(directory),"vodka.exe");
            CheckPath(exe);
            return exe;
        }

        internal static Row[] Scan(string directory)
        {
            return new Store(directory,Catalog,IsPlaying,LaunchMutex,Download).Scan();
        }

        internal static Row[] Install(string directory,int index=-1,bool includeOptional=false)
        {
            return new Store(directory,Catalog,IsPlaying,LaunchMutex,Download).Install(index,includeOptional);
        }

        // VODKA discovers Streamline and XeSS beside the runner by itself.
        // NGX and FidelityFX also need their model/loader folders at startup.
        // Only pass folders from this installation to this child. No INI
        // writes, graphics overrides, downloads or DLL loads in the launcher.
        internal static void ConfigureGraphics(ProcessStartInfo plan,Package[] catalog)
        {
            if (String.IsNullOrWhiteSpace(plan.WorkingDirectory)) return;
            GraphicsFolder(plan,catalog,"LARP_DLSS_PATH","dlss");
            GraphicsFolder(plan,catalog,"LARP_FSR_PATH","fsr");
        }

        private static void GraphicsFolder(ProcessStartInfo plan,Package[] catalog,string key,string subdir)
        {
            if (!String.IsNullOrWhiteSpace(plan.EnvironmentVariables[key])) return;
            try
            {
                string folder=Path.GetFullPath(Path.Combine(plan.WorkingDirectory,subdir));
                if (!Directory.Exists(folder)) return;
                bool ready=false;
                foreach (var package in catalog)
                foreach (var file in package.Files)
                {
                    if (!file.Name.StartsWith(subdir+"/",StringComparison.Ordinal) ||
                        !file.Name.EndsWith(".dll",StringComparison.OrdinalIgnoreCase)) continue;
                    string path=Path.Combine(plan.WorkingDirectory,file.Name);
                    CheckPath(path);
                    if (package.Optional && !File.Exists(path)) continue;
                    using (var stream=File.OpenRead(path))
                        if (!Matches(stream,file.Sha,MaxMember)) return;
                    if (!package.Optional) ready=true;
                }
                if (ready) plan.EnvironmentVariables[key]=folder;
            }
            catch (IOException) { } // Missing or busy runtime. Other backends can still work.
            catch (UnauthorizedAccessException) { }
        }

        private static void CheckPath(string file)
        {
            string path=Path.GetFullPath(file);
            if (path.StartsWith(@"\\",StringComparison.Ordinal))
                throw new IOException("Use a local VODKA folder.");
            for (string p=path;p!=null;p=Path.GetDirectoryName(p))
            {
                try
                {
                    var attributes=File.GetAttributes(p);
                    if ((attributes&FileAttributes.ReparsePoint)!=0)
                        throw new IOException("Linked runtime files and folders are unsupported.");
                    if (p!=path && (attributes&FileAttributes.Directory)==0)
                        throw new IOException("A file occupies a runtime folder path.");
                }
                catch (DirectoryNotFoundException) { }
                catch (FileNotFoundException) { }
            }
        }

        private static bool Matches(Stream stream,string pin,long limit)
        {
            if (stream.Length==0 || stream.Length>limit) return false;
            stream.Position=0;
            using (var hash=SHA256.Create())
                return BitConverter.ToString(hash.ComputeHash(stream)).Replace("-","")==pin;
        }

        // Optional local replacements only. Standard models ship inside the runner.
        // Match the runner's VVBK0001 slot order and byte limits. The renderer
        // independently verifies the checksums, geometry and fit before drawing.
        internal static class EMoto
        {
            private static readonly string[] Models={"light-bee-x","ultra-bee","volta-72","ember-mx","xe-pro-r"};
            private const int ArcticSlot=5;
            private const ulong Manchez=0x502184DCCEADEC47UL;
            private const int MaxModel=256+28*65535+2*144000;

            private static bool Ready(string folder)
            {
                for(int i=0;i<Models.Length;i++) {
                    string model=Path.Combine(folder,Models[i]+".vvbike");
                    string sidecar=model+".sha256";
                    CheckPath(model);
                    CheckPath(sidecar);
                    // A complete legacy set has neither Arctic file. A single
                    // file or a directory in its place is a broken override.
                    if(i+1==ArcticSlot && !File.Exists(model) && !File.Exists(sidecar) &&
                        !Directory.Exists(model) && !Directory.Exists(sidecar)) continue;
                    string checksum;
                    using(var reader=new BinaryReader(File.OpenRead(sidecar))) {
                        if(reader.BaseStream.Length>70) return false;
                        checksum=System.Text.Encoding.ASCII.GetString(reader.ReadBytes(70)).Trim().ToUpperInvariant();
                        if(checksum.Length!=64) return false;
                    }
                    using(var reader=new BinaryReader(File.OpenRead(model))) {
                        var stream=reader.BaseStream;
                        if(stream.Length<256 || stream.Length>MaxModel ||
                            System.Text.Encoding.ASCII.GetString(reader.ReadBytes(8))!="VVBK0001" ||
                            reader.ReadUInt32()!=stream.Length || reader.ReadUInt32()!=i+1 ||
                            (i+1==ArcticSlot && reader.ReadUInt64()!=Manchez) ||
                            !Matches(stream,checksum,MaxModel)) return false;
                    }
                }
                return true;
            }

            // Clear inherited test settings before granting any bike capability.
            // A missing or damaged optional pack must never prevent story Play.
            internal static void Configure(ProcessStartInfo plan,string registration)
            {
                var env=plan.EnvironmentVariables;
                foreach(string key in new[]{"VICE_VISOR_STORY_BIKES","VICE_VISOR_EMOTO","VICE_VISOR_BIKE_LAB","VICE_VISOR_ULTRA_1380",
                    "VICE_VISOR_RIDE_REPLAY","VICE_VISOR_BIKE_METERS","VICE_VISOR_BIKE_MOTOR_TRIAL",
                    "VICE_VISOR_ELECTRIC_SOLO","LARP_INPUT_SCRIPT"})
                    env.Remove(key);
                if(registration==null || String.IsNullOrWhiteSpace(plan.WorkingDirectory)) return;
                try {
                    string marker=Path.Combine(plan.WorkingDirectory,registration);
                    string folder=Path.Combine(plan.WorkingDirectory,"e-moto");
                    if(!File.Exists(marker) || !Directory.Exists(folder)) return;
                    CheckPath(marker);
                    if(!Ready(folder)) return;
                }
                catch(IOException) { return; }
                catch(UnauthorizedAccessException) { return; }
                catch(CryptographicException) { return; }
                env["VICE_VISOR_EMOTO"]="1";
                env["VICE_VISOR_BIKE_LAB"]="1";
                // The runner applies this fit only to its measured Ultra Bee digest.
                env["VICE_VISOR_ULTRA_1380"]="1";
            }
        }

        private static void Verify(Stream stream,string pin,long limit)
        {
            if (!Matches(stream,pin,limit)) throw new InvalidDataException("SHA-256 mismatch. Files rejected.");
            stream.Position=0;
        }

        internal static void Copy(Stream source,Stream target,long limit)
        {
            byte[] buffer=new byte[81920];
            int n;
            while ((n=source.Read(buffer,0,buffer.Length))>0)
            {
                if (n>limit) throw new InvalidDataException("Runtime file exceeds its size limit.");
                target.Write(buffer,0,n);
                limit-=n;
            }
        }

        internal static bool Allowed(Uri url)
        {
            if (!url.IsAbsoluteUri || url.Scheme!="https" || !url.IsDefaultPort || url.UserInfo.Length!=0)
                return false;
            string host=url.IdnHost;
            return host=="github.com" || host.EndsWith(".githubusercontent.com",StringComparison.OrdinalIgnoreCase)
                || host=="api.nuget.org" || host=="globalcdn.nuget.org";
        }

        private static void Download(string address,Stream output,long limit)
        {
            if ((int)ServicePointManager.SecurityProtocol!=0)
                ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
            Uri url=new Uri(address);
            for (int redirects=0;redirects<=5 && Allowed(url);redirects++)
            {
                var request=(HttpWebRequest)WebRequest.Create(url);
                request.UserAgent="ViceVisor-Runtimes/1";
                request.AllowAutoRedirect=false;
                request.Timeout=45000;
                request.ReadWriteTimeout=30000;
                using (var response=(HttpWebResponse)request.GetResponse())
                {
                    int code=(int)response.StatusCode;
                    if (code==301 || code==302 || code==303 || code==307 || code==308)
                    {
                        var next=response.Headers[HttpResponseHeader.Location];
                        if (String.IsNullOrEmpty(next)) break;
                        url=new Uri(url,next);
                        continue;
                    }
                    if (code!=200 || response.ContentLength>limit)
                        throw new InvalidDataException("Unexpected runtime response.");
                    using(var source=response.GetResponseStream()) Copy(source,output,limit);
                    return;
                }
            }
            throw new InvalidDataException("Unexpected runtime download redirect.");
        }

        // Same-volume staging keeps each final move atomic. Only files this
        // operation created with CreateNew are eligible for cleanup.
        private sealed class Part : IDisposable
        {
            private string path;
            internal readonly FileStream Data;
            internal Part(string root)
            {
                path=Path.Combine(root,".vv-"+Guid.NewGuid().ToString("N")+".part");
                CheckPath(path);
                Data=new FileStream(path,FileMode.CreateNew,FileAccess.ReadWrite,FileShare.Delete);
            }
            internal void Publish(string file)
            {
                CheckPath(path);
                CheckPath(file);
                Directory.CreateDirectory(Path.GetDirectoryName(file));
                CheckPath(file);
                // Keep the verified bytes locked for writing until after the
                // no-overwrite move. Closing a successful part leaves it intact.
                File.Move(path,file);
                path=null;
            }
            public void Dispose()
            {
                try
                {
                    if (path!=null)
                    {
                        CheckPath(path);
                        File.Delete(path);
                    }
                }
                finally { Data.Dispose(); }
            }
        }

        // Inject a private catalog, mutex, process check and transport for
        // offline fixture tests. The desktop entry points supply the pins above.
        internal sealed class Store
        {
            private readonly string home,runner,root,local,mutex;
            private readonly Func<bool> playing;
            private readonly Package[] packages;
            private readonly Action<string,Stream,long> fetch;

            internal Store(string directory,Package[] catalog,Func<bool> isPlaying,string mutexName,
                Action<string,Stream,long> download)
            {
                home=Path.GetFullPath(directory);
                runner=Runner(home);
                root=Path.GetDirectoryName(runner);
                string stock=Stock(home);
                local=String.Equals(root,stock,StringComparison.OrdinalIgnoreCase) ? Path.Combine(home,"runtime") : stock;
                packages=catalog;
                playing=isPlaying;
                mutex=mutexName;
                fetch=download;
            }

            private void CheckRunner()
            {
                if (!File.Exists(runner)) throw new IOException("Install VODKA first.");
                if (!String.Equals(Runner(home),runner,StringComparison.OrdinalIgnoreCase))
                    throw new IOException("VODKA folder changed. Refresh and try again.");
            }

            private void EnsureIdle()
            {
                CheckRunner();
                if (playing()) throw new IOException("Close VODKA before installing runtime files.");
            }

            private Row Inspect(int index,bool busy,List<Member> missing)
            {
                var package=packages[index];
                var row=new Row { Index=index,Name=package.Name,Optional=package.Optional,Detail=package.Detail };
                try
                {
                    CheckRunner();
                    foreach (var item in package.Files)
                    {
                        string file=Path.Combine(root,item.Name);
                        CheckPath(file);
                        if (Directory.Exists(file)) throw new IOException("A folder occupies a runtime file path.");
                        if (!File.Exists(file)) { missing.Add(item); continue; }
                        using (var input=File.OpenRead(file))
                            if (!Matches(input,item.Sha,MaxMember))
                            {
                                row.Status="Custom";
                                row.Detail="Kept the existing copy of "+item.Name+". Its SHA-256 differs.";
                                return row;
                            }
                    }
                    row.Ready=missing.Count==0;
                    row.Status=row.Ready ? "Verified" : missing.Count==package.Files.Length ? "Missing" : "Incomplete";
                    row.CanInstall=!row.Ready && !busy;
                    if (busy && !row.Ready) row.Detail="Close VODKA to install missing files.";
                }
                catch (Exception ex) { row.Status="Blocked"; row.Detail=ex.Message; }
                return row;
            }

            internal Row[] Scan()
            {
                bool busy=playing();
                var rows=new Row[packages.Length];
                for (int i=0;i<rows.Length;i++) rows[i]=Inspect(i,busy,new List<Member>());
                return rows;
            }

            // Check the other installation first. A different build, a locked
            // file, or a link is never used as a source of executable bytes.
            private bool Import(Member item,Stream target)
            {
                string source=Path.Combine(local,item.Name);
                try
                {
                    CheckPath(source);
                    using(var input=File.OpenRead(source))
                    {
                        if (!Matches(input,item.Sha,MaxMember)) return false;
                        input.Position=0;
                        Copy(input,target,MaxMember);
                        return true;
                    }
                }
                catch (UnauthorizedAccessException) { return false; }
                catch (IOException) { if (target.Position!=0) throw; return false; }
            }

            private void Apply(Package package,List<Member> missing)
            {
                var parts=new List<Part>();
                Part archive=null;
                ZipArchive zip=null;
                try
                {
                    foreach (var item in missing)
                    {
                        var part=new Part(root);
                        parts.Add(part);
                        if (!Import(item,part.Data))
                        {
                            if (package.ArchiveSha==null)
                                fetch(package.Url+"/"+item.Source,part.Data,MaxMember);
                            else
                            {
                                if (archive==null)
                                {
                                    archive=new Part(root);
                                    fetch(package.Url,archive.Data,MaxDownload);
                                    Verify(archive.Data,package.ArchiveSha,MaxDownload);
                                    zip=new ZipArchive(archive.Data,ZipArchiveMode.Read,true);
                                }
                                var entry=zip.GetEntry(item.Source);
                                if (entry==null || entry.Length>MaxMember)
                                    throw new InvalidDataException("Missing or oversized runtime archive entry.");
                                using (var source=entry.Open()) Copy(source,part.Data,MaxMember);
                            }
                        }
                        Verify(part.Data,item.Sha,MaxMember);
                    }

                    // Validate every file before exposing any of them. Install
                    // the primary DLL last, after notices and dependencies.
                    EnsureIdle();
                    foreach (var item in package.Files)
                    {
                        string file=Path.Combine(root,item.Name);
                        CheckPath(file);
                        if (missing.Contains(item))
                        {
                            if (Directory.Exists(file) || File.Exists(file))
                                throw new IOException("Runtime files changed. Refresh and try again.");
                        }
                        else using(var input=File.OpenRead(file)) Verify(input,item.Sha,MaxMember);
                    }
                    for (int i=missing.Count-1;i>=0;i--)
                    {
                        EnsureIdle();
                        parts[i].Publish(Path.Combine(root,missing[i].Name));
                    }
                }
                finally
                {
                    // A single locked staging file must not strand the others.
                    if (archive!=null) parts.Add(archive);
                    try { if (zip!=null) zip.Dispose(); }
                    finally
                    {
                        Exception failure=null;
                        foreach (var part in parts)
                        {
                            try { part.Dispose(); }
                            catch (Exception ex) { failure=ex; }
                        }
                        if (failure!=null) throw new IOException("Could not clean up a temporary runtime file.",failure);
                    }
                }
            }

            internal Row[] Install(int index=-1,bool includeOptional=false)
            {
                if (index< -1 || index>=packages.Length) throw new ArgumentOutOfRangeException("index");
                bool acquired;
                using(var guard=new Mutex(true,mutex,out acquired))
                {
                    if (!acquired) throw new IOException("The launcher is busy. Close VODKA and try again.");
                    try
                    {
                        EnsureIdle();
                        var rows=new Row[packages.Length];
                        for(int i=0;i<rows.Length;i++)
                        {
                            var missing=new List<Member>();
                            rows[i]=Inspect(i,false,missing);
                            bool selected=index<0 ? includeOptional || !packages[i].Optional : index==i;
                            if (!selected || !rows[i].CanInstall) continue;
                            EnsureIdle();
                            try
                            {
                                Apply(packages[i],missing);
                                rows[i]=Inspect(i,false,new List<Member>());
                            }
                            catch(Exception ex)
                            {
                                EnsureIdle();
                                rows[i]=Inspect(i,false,new List<Member>());
                                if (rows[i].CanInstall)
                                {
                                    rows[i].Status="Failed";
                                    rows[i].Detail=ex is WebException ? "Download unavailable. Check your connection." : ex.Message;
                                }
                            }
                        }
                        return rows;
                    }
                    finally { guard.ReleaseMutex(); }
                }
            }
        }
    }
}
