# Install Vice Visor on Windows

**New player?** Start with the [signed Vice Visor 0.3.1 package](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1) for F9, F10, RAM Assist and Garage. The desktop shortcut checks for signed updates before play.

**Already playing?** To get the new launcher, follow [Install the shortcut](desktop-updates.md#install-the-shortcut) from the current checkout. The dashboard adds the Mods Manager and build tools. [Vice Life](vice-life.md) and [Dual GPU](dual-gpu.md) also require a development runner. The signed 0.3.1 package predates those features.

## First time

Vice Visor uses your existing **Windows x64 Americas Launcher** installation and your own game files. The story controls target **offline build 1.0.2.1**. Launch VODKA normally once to make sure your game path and runtimes work. Close the game before changing mods. Back up your saves and any custom builds you want to keep.

1. **Check ViceHook.** Setup requires the official [ViceHook 0.9.0 Windows x64 release](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0). If you already have its `ViceHook.dll` in the runner's `mods` folder, skip to step 2. Otherwise verify the ZIP using the hashes below. Put only its `bin\ViceHook.dll` in `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\mods`. Create the `mods` folder if necessary. The installer never downloads a runtime or a game.
2. **Extract the source ZIP** from the [official Vice Visor release](https://github.com/jthmz/Vice-Visor/releases/latest) to a folder you can open in File Explorer. Use a release that includes **Install Vice Visor.cmd**. The setup and launcher build locally from this source. Only run code you trust.
3. **Double-click Install Vice Visor.cmd.** Run as the same Windows user who configured Americas Launcher. The installer checks the game path and ViceHook file, fetches the latest signed stable release, backs up the previous runner and plugin, then creates a **Vice Visor** desktop shortcut. Internet access is needed for the release download. You can close the console when it says **Ready**.
4. **Open Vice Visor** on the desktop and choose **Play Vice Visor** if the dashboard appears. Press **F10** for the menu and **F9** for live memory and FPS. [Try the story controls](spawn.md).

This uses the .NET Framework 4 compiler built into supported Windows installations. No Rust, Visual Studio, Git or administrator rights are needed. The game stays closed throughout setup.

**Once you see F9**, use the [GTA 6 FPS and stutter guide](gta-6-fps-larp-vodka-americas-launcher.md) to read your 1% low and test one setting at a time.

## What changes

Normal setup creates a single **Vice Visor** desktop shortcut. The 0.3.1 shortcut starts the game directly. The current source installer opens the dashboard and backs up the old, unmodified Mods shortcut. Customized links stay in place.

| Item | What setup does |
| --- | --- |
| `vodka.exe` and `mods\ViceVisor.asi` | Installs the pair described by the signed release manifest. The updater verifies the publisher's RSA signature, both file sizes and both SHA-256 values. It runs `vodka.exe config` to check startup. |
| `%LOCALAPPDATA%\ViceVisor` | Keeps the launcher, icon, install record and one rollback copy in `previous`. Older shortcut files go under `backups`. |
| Desktop shortcut | Regular Play checks for stable updates and starts the configured offline game. The original Americas Launcher button skips this check. |
| Game files, saves, settings, other mods | Left in place. The installer checks the configured path and the ViceHook DLL hash. The plugin checks the story build at runtime. |

The signed manifest authenticates the runner and plugin. The locally compiled installer and launcher use the release key bundled in the extracted source.

**Have the original 0.3.1 shortcut?** Launchers older than 1.1.0 only update the game pair. [Install the dashboard once from the current source](desktop-updates.md#install-the-shortcut) to add launcher updates. Starting with launcher 1.1.0, the shortcut also checks for a [separately signed dashboard](desktop-updates.md#dashboard-updates) in the background. A verified update takes effect on the next normal start with VODKA closed. The 0.3.1 release has no dashboard update to download.

## Using the new dashboard

| To do this | Choose |
| --- | --- |
| Check for a signed release without starting VODKA | **Updates → Check for updates**. Review any installation prompt. |
| Fix missing runtime files | **Runtime → Install missing**. The optional **NVIDIA profile** button has its own confirmation. |
| Browse clothes before installing Mandy Love | **Mods Manager → Outfit gallery**. [Nine included examples and separate albums](mods-manager.md#three-photo-albums) are available offline. |
| Try a source build | **Updates → Update source → Build**. Or use **Choose folder** for a trusted checkout. See [the build requirements](desktop-updates.md#signed-updates-and-local-builds). |
| Play Vice Life | Choose **Start Vice Life** for [Studio](vice-life-research.md#install-a-local-studio) with separate saves. For a [local preview](desktop-updates.md#play-a-local-preview) with your regular saves, choose **Play Life preview** or **Local preview**. Once the world loads, press **F10 → Life**. |

The development preview uses the [VODKA v0.7.3](https://github.com/skuza-oss/vodka/commit/8ae22b02f19c15bf0da60a8f0d4fb076004e88f7) runner, shaders and runtime scripts with this fork’s changes. **Play Vice Visor** and **Local preview** use separate runner and mod folders. They share game settings and story saves. Back up the profile before testing. Studio copies saves and settings into its own folder and skips automatic updates.

## If setup stops

- **Missing game or runner.** Configure the game in Americas Launcher. Check that `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\vodka.exe` exists.
- **Unrecognized ViceHook.** Check the exact version and hashes below. Keep your current runtime intact if other plugins require it.
- **Updates paused.** Setup preserves the pause. See [resume updates](desktop-updates.md#pause-recover-or-check-manually).
- **Release file check failed.** A download or an installed file differs from its signed version. Preserve local changes before restoring the original files from the matching release. Re-run setup after checking your connection.
- **Shortcut conflict.** Check for an unrelated `Vice Visor.lnk` on the desktop. If the signed files installed and shortcut creation failed, run setup again.
- **No Life tab.** Check which play button you used. Regular Play follows the signed release. A downloaded source snapshot still needs a build and a [separate preview installation](desktop-updates.md#play-a-local-preview).
- **“Nothing was built. Click Build.”** Americas Launcher downloaded the upstream VODKA source. To build this fork with the Vice Visor menus, open **Updates** in the Vice Visor dashboard, choose **Update source** or a local Vice Visor folder, then select **Build**. [Find the result and log](desktop-updates.md#signed-updates-and-local-builds).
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
