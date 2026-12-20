# Install Vice Visor on Windows

**Already playing?** Close VODKA and open **Vice Visor → Updates → Check for updates**. Review the offer and select **Install update**. You can leave **Advanced** closed. No source build is needed for regular Play.

**First time?** For regular Play, get the [latest Vice Visor release](https://github.com/jthmz/Vice-Visor/releases/latest) for Windows x64. Each release lists separate game and dashboard versions. Vice Visor **0.4.4** pairs dashboard **1.2.6** with VODKA **0.7.6**. Americas Launcher manages its own VODKA build separately.

> **Check the game version on the Story mode card.** Vice Life and the controller shortcut arrived in 0.4.0. On 0.3.1, press **F10** and update the game through the dashboard to get both features.

## Here for the bikes?

- **Regular Play** keeps your current story and checks for signed updates. Follow [First time](#first-time) below, then open **Vice Visor → Play Vice Visor**. Already on 0.4.4? All four [electric models](e-moto.md) are included, even in [Mandy mode](mods-manager.md#switch-between-lucia-and-mandy).
- **Standalone E-Moto** starts a fresh offline story with its own settings. Updates are manual. In the separate Vice-Visor-EMoto source folder, run `.\Install-Bikes.cmd -Check` to check an existing runtime. If it passes, run **Install-Bikes.cmd** once, then **Play-Bikes.cmd**.

**Testing the new E-Moto setup ZIP?** Extract it, open **Start Here.cmd** and choose **Bikes only** or **Vice Visor + VODKA**. Select your own offline `game_scarlett_master.exe` when prompted. The complete ZIP can install either option without Americas Launcher. Its dashboard option uses regular saves, creates a private runtime and records your game location in `%LOCALAPPDATA%\ViceVisor\game.json`. Back up your regular saves before playing. Launch it with **Play Vice Visor.cmd** from the extracted folder. Existing Vice Visor installations stay intact. This is a separate test package from the published installer below.

In either setup, find open space on foot. Open **F10 → Spawn → E-Moto**, pick a bike and choose **Spawn parked**, then **Ride this bike → Confirm & mount**.

The Vice Visor runner draws the bikes and the matching F10 plugin spawns them. Copying models or the plugin alone into another launcher won't add that support. Treat untested wrappers, forks and versions as unsupported. You can keep those launchers installed alongside Vice Visor.

<details>
<summary>Optional read-only check for an existing installation</summary>

From the main Vice-Visor source folder, point PowerShell at the folder containing `vodka.exe`.

```powershell
.\scripts\Get-ViceVisorBikeCompatibility.ps1 -RuntimeDirectory "$env:LOCALAPPDATA\ViceVisor\runtime"
```

This inventories files only. To compare a pair, supply `-TrustedRunnerSha256` and `-TrustedPluginSha256` from one independently verified E-Moto release. Add `-BundledBikes` only if that release embeds all four models. Even a `Candidate` result leaves runtime authenticity and in-game behavior unverified.

</details>

## First time

Vice Visor uses your existing **Windows x64 Americas Launcher** installation and your own game files. The story controls target **offline build 1.0.2.1**. Launch VODKA normally once to make sure your game path and runtimes work. Close the game before changing mods. Back up your saves and any custom builds you want to keep.

1. **Check ViceHook.** Setup requires the official [ViceHook 0.9.0 Windows x64 release](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0). If you already have its `ViceHook.dll` in the runner's `mods` folder, skip to step 2. Otherwise verify the ZIP using the hashes below. Put only its `bin\ViceHook.dll` in `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\mods`. Create the `mods` folder if necessary. The installer never downloads a runtime or a game.
2. **Extract the release file `Vice-Visor-0.4.4-source.zip`** under [Latest release → Assets](https://github.com/jthmz/Vice-Visor/releases/latest). Look for `Install Vice Visor.cmd` in the extracted folder. This script prepares the dashboard and downloads the compiled game tools.
3. **Double-click Install Vice Visor.cmd.** Run as the same Windows user who configured Americas Launcher. The installer checks the game path and ViceHook file, fetches the latest signed stable release, backs up the previous runner and plugin, then creates a **Vice Visor** desktop shortcut. Internet access is needed for the release download. You can close the console when it says **Ready**.
4. **Open Vice Visor** on the desktop and choose **Play Vice Visor** if the dashboard appears. Press **F10** for the menu and **F9** for live memory and FPS. [Try the story controls](spawn.md).

This uses the .NET Framework 4 compiler built into supported Windows installations. No Rust, Visual Studio, Git or administrator rights are needed. The game stays closed throughout setup.

**Once you see F9**, use the [GTA 6 FPS and stutter guide](gta-6-fps-larp-vodka-americas-launcher.md) to read your 1% low and test one setting at a time.

## What changes

Setup creates a single **Vice Visor** desktop shortcut. It backs up the old, unmodified Mods shortcut and leaves customized links in place.

| Item | What setup does |
| --- | --- |
| `vodka.exe` and `mods\ViceVisor.asi` | Installs the pair described by the signed release manifest. The updater verifies the publisher's RSA signature, both file sizes and both SHA-256 values. It runs `vodka.exe config` to check startup. |
| `%LOCALAPPDATA%\ViceVisor` | Keeps the launcher, icon, install record and one rollback copy in `previous`. Older shortcut files go under `backups`. |
| Desktop shortcut | Regular Play checks for stable updates and starts the configured offline game. The original Americas Launcher button skips this check. |
| Game files, saves, settings, other mods | Left in place. The installer checks the configured path and the ViceHook DLL hash. The plugin checks the story build at runtime. |

The installer uses Windows’ built-in .NET tools and the public release key bundled with the source. Signed downloads come in two sets. `vice-visor.json` verifies `vodka.exe` and `ViceVisor.asi` together. `launcher.json` verifies `ViceVisor-Launch.exe` independently. The release also supplies source and third-party notices.

**Still using the original 0.3.1 shortcut?** Launchers older than 1.1.0 only update the game pair. [Install the dashboard once](desktop-updates.md#install-the-shortcut) from the latest release ZIP. Newer launchers check for [signed dashboard updates](desktop-updates.md#dashboard-updates) in the background. Reopen the shortcut with VODKA closed to apply a staged update.

## Using the new dashboard

| To do this | Choose |
| --- | --- |
| Check for a signed release without starting VODKA | **Updates → Check for updates**. Confirm **Install update** if offered. |
| Fix missing runtime files | **Runtime → Install missing**. The optional **NVIDIA profile** button has its own confirmation. |
| Browse clothes before installing Mandy Love | **Mods Manager → Outfit gallery**. [Nine included examples and separate albums](mods-manager.md#three-photo-albums) are available offline. |
| Build a developer test copy | **Updates → Advanced → Update source → Build**. Or use **Choose folder** for a trusted checkout. See [the build requirements](desktop-updates.md#signed-updates-and-local-builds). |
| Play Vice Life | Choose **Play Vice Visor → F10 → Life** for jobs, homes and resident profiles on your regular save. |
| Try menu lights and chimes | Choose [Controller → DualSense FX](desktop-updates.md#dualsense-fx) before launch. USB speaker cues require one supported wired pad, no headset and a separate default Windows audio device. |

**Optional appearance tools** require separate installation. The stable update leaves existing mods in place. It does not install Mandy Love, VISE, Modmee or the full wardrobe. Keep Mandy and the full editor in different runtimes. [Studio](vice-life-research.md#install-a-local-studio) requires a separate VODKA 0.7.3 build and copies saves and settings into its own folder. The dedicated `studio-life` profile is a separate private install. Neither is included in 0.4.4.

**Already using the full editor in regular Play?** Dashboard 1.2.6 includes Mods Manager. Open the main Vice Visor shortcut even if you still have an older standalone manager. [Switch character](mods-manager.md#switch-between-lucia-and-mandy) appears on registered private Play setups and prepares a separate copy for Mandy only when you select her.

**Before changing runtimes**, back up your saves. A developer preview shares regular saves and settings. Americas Launcher can replace an executable in its own folder during a rebuild. [Keep your Vice Visor runtime separate](desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds).

## If setup stops

- **Missing game or runner.** Configure the game in Americas Launcher. Check that `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\vodka.exe` exists.
- **Unrecognized ViceHook.** Check the exact version and hashes below. Keep your current runtime intact if other plugins require it.
- **Updates paused.** Setup preserves the pause. See [resume updates](desktop-updates.md#pause-recover-or-check-manually).
- **Release file check failed.** A download or an installed file differs from its signed version. Preserve local changes before restoring the original files from the matching release. Re-run setup after checking your connection.
- **Shortcut conflict.** Check for an unrelated `Vice Visor.lnk` on the desktop. If the signed files installed and shortcut creation failed, run setup again.
- **No Life tab.** Look for **0.4.0 or later** above **Play Vice Visor**. If the card still shows 0.3.1, use **Updates → Check for updates**, confirm the install and launch from that card. Choose **F10 → Life** in story mode.
- **“Nothing was built. Click Build.”** Americas Launcher downloaded upstream VODKA source. If Vice Visor is already installed, go back to its dashboard and choose **Updates → Check for updates**. If this is your first install, finish setting up VODKA in Americas Launcher first. [Advanced build tools](desktop-updates.md#signed-updates-and-local-builds) make a separate developer copy.
- **Windows blocks setup.** Follow your device's software policy. The [release notes](https://github.com/jthmz/Vice-Visor/releases/latest) also explain how to install manually.

For a read-only prerequisite check, open a terminal in the extracted folder and run `& '.\Install Vice Visor.cmd' --check` in PowerShell. This builds a temporary helper, checks local requirements and exits before downloading anything.

### Roll back

Close the game and follow [Restore the previous pair](desktop-updates.md#pause-recover-or-check-manually). A rollback pauses updates. If no Vice Visor plugin existed before the first install, the new launcher removes its unchanged plugin and restores the original runner. Use your original launcher to play after that. Modified copies are preserved when they prevent rollback. Each successful update replaces the single rollback copy.

### Verify ViceHook 0.9.0

From the download folder in PowerShell, run `Get-FileHash .\ViceHook-0.9.0-windows-x64.zip`. Check the full SHA-256 against the [official release](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0). Setup checks the extracted DLL before accepting it.

| File | SHA-256 |
| --- | --- |
| `ViceHook-0.9.0-windows-x64.zip` | `3816da41e86a65f8e4149c56a2b759e54ff674dae5b39995fd063743f2fd771f` |
| `bin\ViceHook.dll` | `09a195f4ca558cf93ac284f2efb161a5bd6958c11a4fde89c2e689f049151541` |

### Offline setup tests

Contributors can run `.\scripts\Test-ViceVisorInstall.ps1` and `.\scripts\Test-ViceVisorUpdates.ps1`. The installer tests compile the entry point and use temporary files, an ephemeral test key, simulated downloads and a shortcut in a disposable folder. They never launch a game.

## LarpCity community edition

From the dashboard choose **Updates → LarpCity** or **Runtime → LarpCity**. Select **NVIDIA**, **AMD** or **Intel Arc** and confirm the download. Vice Visor fetches the matching [LarpCity 1.3.1 Windows FULL archive](https://github.com/larpcity/larp/releases/tag/v1.3.1), checks the ZIP and installed file hashes, and keeps the runtime and licenses in a separate folder. Setup skips the optional scripts and leaves Windows security settings alone.

- Start with **Play Series X** for full detail or **Play Series S** for a smaller graphics memory budget. The first start can take 30–60 minutes to build shaders. The two choices use the same LarpCity profile.
- Choose **Folder** to see the installation under **%LOCALAPPDATA%\ViceVisor\larpcity\Larp**. Its **data**, **cache** and **logs** stay here. A new LarpCity profile starts empty. The launcher reads the game path from Americas Launcher. It leaves story saves, mods, frame rate and driver settings alone.
- To switch back, close LarpCity and choose **Play Vice Visor**. F9 and F10 inside LarpCity belong to that project. Vice Life, the Vice Visor menu and its plugins require VODKA.
- Signed Vice Visor updates cover regular Play. This optional community build stays on the checked version until you choose to replace it. If files change, the launcher refuses to overwrite them. Keep a backup of the entire Larp folder before moving it aside to reinstall. No game files are included.
