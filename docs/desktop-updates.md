# Vice Visor desktop shortcut and automatic updates

Use **Play Vice Visor** for your regular offline game. It checks for a [signed stable release](https://github.com/jthmz/Vice-Visor/releases/latest) before play. The signed public release is [Vice Visor 0.3.1](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1). The new launcher and development features shown here come from the current source.

**Story mode** shows the verified game release and whether updates are paused. Regular Play updates the runner and story plugin together. **The launcher also checks for its own signed updates.** If your shortcut predates launcher 1.1.0, [install the new dashboard once](#install-the-shortcut) to get this feature.

**Vice Life** opens the [local preview](#play-a-local-preview) if it is installed. That preview uses the same story saves as regular play. With [Studio](vice-life-research.md#install-a-local-studio) installed, **Start Vice Life** uses a separate save. The regular preview moves under Story mode. Both preview builds skip signed updates. If Studio fails validation, **Check Studio** reports the issue and keeps the regular saves closed.

## Install the shortcut

Normal setup creates one desktop shortcut. The dashboard includes [Mods Manager](mods-manager.md) for the separate Mandy Love plugin. For an older launcher, `.\scripts\Install-ViceVisorShortcut.ps1 -ModsOnly` installs only the manager and its own shortcut. Signed runner updates leave the manager and optional mods in place.

For the Windows setup with a configured game and ViceHook, the [one-click installer](install.md) can install the runner, plugin and shortcut together. The manual shortcut option below is for an existing Vice Visor installation.

Use a working Vice Visor installation with the [story plugin](spawn.md#install-the-story-plugin) already installed. Configure the game path in Americas Launcher first. On Windows x64 the default runtime folder is `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release`. Check that it contains `vodka.exe`, `mods\ViceVisor.asi` and `mods\ViceHook.dll`. Back up local changes before opting in. To isolate the signed installation from Americas Launcher rebuilds, [copy the runtime](#keep-vice-visor-separate-from-americas-launcher-rebuilds) before installing the shortcut.

Open PowerShell in the Vice Visor checkout and run

```powershell
.\scripts\Install-ViceVisorShortcut.ps1
```

Double-click **Vice Visor** and choose **Play Vice Visor**. The shortcut uses your regular game data under `%LOCALAPPDATA%\larp\data`. Press **F9** for live memory or **F10 → R** for Auto RAM Assist. The updater leaves your RAM preset alone.

### The desktop dashboard

![The Vice Visor launcher with Play, Mods Manager and a sample memory reading](art/vice-visor-launcher.png)

The current source installer opens a dashboard. The original 0.3.1 package still opens the game directly. To skip the dashboard, run `.\scripts\Install-ViceVisorShortcut.ps1 -DirectPlay`. Running it again without that flag restores the dashboard. The executable itself accepts `--home` for the dashboard and no arguments for direct play.

The available RAM reading refreshes when the window regains focus. RAM Assist and Dual GPU reflect your saved game profile. For a first [Dual GPU comparison](dual-gpu.md), close VODKA and select **Dual GPU → Test → Save Test**. The preview runner reads the setting on the next launch. The mascot walks, waves and leaves after 2.76 seconds. Clicking or pressing a key skips it. The animation respects Windows animation preferences and high contrast. It has no in-game timer.

Select the cover beside Play to view or change it. Your copy stays in `%LOCALAPPDATA%\ViceVisor\cover.png`. **Mods Manager → Outfit gallery** opens [three photo albums](mods-manager.md#three-photo-albums). Mandy has nine built-in gameplay examples. Lucia and Jason each have nine slots for your photos. Choose **Characters** to manage Mandy Love.

**Garage**, **Controller** and **Vice Life guide** explain the shortcuts. For [Vice Life](vice-life.md), choose **Start Vice Life** or **Continue Vice Life**. Press **F10** after the world loads. In Studio, **F5** opens the separate Modmee appearance editor. Set your name, trait and first job in game. Walk inside an accessible building to buy a home with your Life wallet. The regular preview offers a Mandy Love fitting room instead.

The RAM reading shows this PC’s available memory. RAM Assist and Dual GPU refer to the regular settings. Studio starts with a copy and keeps subsequent settings changes separate.

### Runtime files and NVIDIA profile

![Runtime window with an example missing SDL3 package](art/vice-visor-runtime.png)

Select **Runtime** for a local SHA-256 check. The example shows one missing dependency. Close VODKA before making changes. **Install missing** fills gaps in the standard packages. Turn on **Include extras** to include both optional DLSS components, or install a single missing package from its row. The dashboard first looks for a matching file in your original VODKA installation. It fetches remaining files directly from the sources in the [runtime catalog](../launcher/desktop/RuntimeFiles.cs). These include community software and publisher licenses. A custom or mismatched file stays untouched. Check **Details** to find the file.

**NVIDIA profile** runs the selected VODKA executable’s `nvprofile` command after confirmation. This is a persistent per-application driver setting for the shader heap. Verify the executable path in the prompt. If the command requests administrator rights, Windows presents a separate approval prompt. You can decline. Checking and installing runtime files never invokes this command. The runner’s own startup behavior is unchanged.

### Signed updates and local builds

![Updates with a signed release check, source controls, a Build button and live activity log](art/vice-visor-builds.png)

**For normal play, choose Updates → Check for updates.** The top-row button opens this page directly. The check reads the signed release information. If a newer release is available and the installed files are eligible, choose **Install update** or **Cancel**. Close VODKA before installing. If a previous installation was interrupted, choose **Recover files** first.

**Verified stable** means the installed runner and plugin match the signed receipt. Regular Play checks the signed feed unless updates are paused. Local changes to either file after a signed installation block replacement. Without a signed receipt, Play leaves your local build alone. Back up your files and choose **Updates → Check for updates** to review the first signed installation.

**To build a separate copy**, install rustup, MSVC x64 Build Tools, the Windows SDK and the DirectX Shader Compiler (DXC). Close VODKA and open **Updates**.

1. **Update source** downloads a snapshot of [Vice Visor main](https://github.com/jthmz/Vice-Visor/tree/main) into `%LOCALAPPDATA%\ViceVisor\sources`. The short commit ID identifies the snapshot. The launcher remembers the selected download and reuses it if the commit is unchanged. It leaves your Git checkouts alone.
2. **Choose folder** is an alternative if you already have source. Select the root of a trusted **Vice Visor** checkout containing `Cargo.toml`. This choice lasts for the session. A stock VODKA checkout lacks the matching story plugin and Vice Visor menu.
3. A **yellow dot** means the selected source is ready to build. Check the VODKA version, especially if the public branch is older than your local work. Select **Build**, review the path and confirm **Start build**. Compilation runs scripts from that folder and may download dependencies.
4. Watch **Activity** for download and compiler messages. **Open builds** shows time-stamped output folders under `%LOCALAPPDATA%\ViceVisor\builds`. A completed folder contains `vodka.exe`, `mods\ViceVisor.asi`, `shader-replace` and `build.log`. On failure, look for the log path in Activity.

**Build leaves the playable installation untouched.** It uses a private workspace and a separate Cargo cache. A successful compilation creates test files. Running them still requires matching runtime packages, your own game files and ViceHook for story controls.

To turn a completed build into a playable **Vice Life Studio**, use [Studio setup with the build folder](vice-life-research.md#install-a-local-studio). This step installs the optional editor for a separate profile. It also works if the launcher has never shown a **Local preview** button.

Signed builds come from GitHub Releases. Development sources come from GitHub, and runtime packages come from their publishers. Running this setup requires no project-owned download server. It still uses the configured game path from Americas Launcher.

### Play a local preview

The current development build incorporates the runner, shaders and runtime scripts from [skuza-oss/vodka v0.7.3 at `8ae22b0`](https://github.com/skuza-oss/vodka/commit/8ae22b02f19c15bf0da60a8f0d4fb076004e88f7) with Vice Visor’s changes. **0.7.3** identifies the VODKA engine. **0.3.1** identifies the signed Vice Visor release.

The dashboard shows **Play Life preview** or **Local preview · 0.7.3 · Story saves** when it recognizes a separate local installation under `%LOCALAPPDATA%\ViceVisor\preview`. This folder has its own runner, matching shaders and runtime packages, `mods\ViceVisor.asi` and [`mods\ViceHook.dll`](install.md#verify-vicehook-090). Regular Play and the preview share the game path, settings and story saves. Optional mods installed for one runtime stay in that runtime’s `mods` folder.

For developers, the local `preview\engine-version.txt` records three lines in order. The first is the engine version from `apps\larp\Cargo.toml`, the second is the SHA-256 of `vodka.exe` and the third is the SHA-256 of `mods\ViceVisor.asi`. The launcher compares both files with this record. A matching fingerprint identifies the local build. Only the signed release manifest authenticates a publisher.

To check the preview paths and fingerprints without starting VODKA, run the following in PowerShell.

```powershell
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-preview | Out-String
```

The preview skips signed updates and rollback. Regular **Play Vice Visor** continues to use the normal update path. If the preview check fails after a rebuild, verify the installed pair, its local record and the preview’s own ViceHook copy.

### Keep Vice Visor separate from Americas Launcher rebuilds

When Americas Launcher rebuilds VODKA it can replace the runner in its own release folder. To keep Vice Visor independent, close the game and let any update finish. Copy your working Vice Visor runtime to `%LOCALAPPDATA%\ViceVisor\runtime`. Include the runner, the `mods` and `shader-replace` folders, runtime DLLs and their supporting folders. Keep the game and saves where they are.

Create an empty file named `vice-visor-local.txt` directly beside the copied `vodka.exe`. Then run the shortcut installation command above. The shortcut installer, regular Play, updater and rollback select this folder while the file exists. If a required file is missing, the launcher reports its path and stops. Repair the private copy before retrying. Without the marker, regular Play uses the default Americas Launcher folder. The Life preview always uses its own folder.

To check the selected path without launching the game or downloading an update, run `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check | Out-String` in PowerShell. The first line should end in `\ViceVisor\runtime\vodka.exe`. The shortcut still reads the game path from Americas Launcher and uses the same settings and saves.

## What happens on launch?

### Dashboard updates

Opening the installed **Vice Visor** shortcut checks the dashboard in the background. This also works with [direct play](#the-desktop-dashboard). You can close the dashboard while the download finishes. A verified update takes effect on the next normal start while the game is closed. There is no need to rebuild or download a new installer for each release.

The launcher reads `launcher.json` from the latest stable GitHub release and checks its signature using the [embedded publisher key](../launcher/ReleaseKey.xml). The descriptor names the release tag, launcher version, exact byte count and SHA-256. The only accepted download is **ViceVisor-Launch.exe** from that tag. A missing descriptor means the release has no dashboard update. Versions are compared separately from game releases. A newer game release can carry the same dashboard version.

The current launcher checks the staged file again before installing it. A temporary copy of the installed launcher runs a startup check on the candidate, backs up the working executable as `launcher-previous.bin`, replaces the old file and checks the installed copy. A failed startup check keeps or restores the old version and marks that specific download so it is skipped on later starts. Rebuilding the launcher between download and restart invalidates that staged copy. An offline start can still use an already verified download.

### Game updates

The following sequence applies to regular **Play Vice Visor**. Starting a runner directly or pressing Play in Americas Launcher skips both update checks.

1. The launcher refuses a duplicate start if VODKA is already running. It checks for an interrupted install before proceeding.
2. It checks for a locally staged signed package, then queries [GitHub's latest release asset](https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases). A draft, a normal push or a release missing the signed descriptor cannot install an update.
3. It verifies the descriptor with the [publisher's public key](../launcher/ReleaseKey.xml). A new version needs a higher three-part number. The launcher only accepts the two fixed file names below and checks their sizes and SHA-256 hashes against the signed descriptor.
4. It backs up the existing runner and plugin, installs the pair, checks both files again and runs `vodka.exe config`. A failed install triggers recovery. If recovery itself fails, the launcher stops to avoid starting a mixed pair. Keep the backup and check the update log.
5. If the network is offline or a package fails verification, the existing working version stays available.

The game update changes `vodka.exe` and `mods\ViceVisor.asi`. After your first signed game update, a local edit to either file blocks automatic replacement. Both update paths leave your game archives, saves, settings, ViceHook, Mods Manager, other mods and Studio installation alone. Changing the trusted key requires a manual installation from reviewed source.

The network check contacts GitHub and its asset delivery service. No GitHub login or game telemetry upload is needed. Local logs live under `%LOCALAPPDATA%\ViceVisor\logs`. Read `updates.log` for installation results. A successful configuration check does not test gameplay.

## Pause, recover or check manually

Close the game first. Use these commands in PowerShell as needed.

| Action | Command |
| --- | --- |
| Pause both kinds of updates | `New-Item "$env:LOCALAPPDATA\ViceVisor\updates-off" -ItemType File -Force` |
| Resume | `Remove-Item -LiteralPath "$env:LOCALAPPDATA\ViceVisor\updates-off"` |
| Check the dashboard version and signed availability | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-launcher \| Out-String` |
| Download a dashboard update for the next normal start | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --update-launcher \| Out-String` |
| Check and install an eligible game update without playing | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --update \| Out-String` |
| Restore the previous pair and pause | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --rollback \| Out-String` |

The previous game pair is under `%LOCALAPPDATA%\ViceVisor\previous`. One successful game installation replaces the prior rollback copy. The rollback command leaves the dashboard installed. For repeated launcher errors, pause updates, close all launcher and game windows, and [reinstall the shortcut](#install-the-shortcut) from a reviewed checkout. Resume updates when ready.

## Publish a stable update

These steps are for the maintainer. Players never need a private key. Sign from the original Windows signing profile. Its non-exportable private key stays in the Windows key container. Losing the profile or signing key requires a new trust pin and a manual launcher update for players. Keep the signing system protected.

1. For a new dashboard, increase `AssemblyVersion` in [ViceVisor.cs](../launcher/desktop/ViceVisor.cs). Use four numeric components ending in zero. For example, `1.1.0.0` ships as launcher **1.1.0**. Each changed dashboard needs a higher version. Commit this change first.
2. Build and test the runner, story plugin and any dashboard from the same clean commit. Run `.\scripts\Test-ViceVisorUpdates.ps1`, `.\scripts\Test-ViceVisorInstall.ps1` and `.\scripts\check-ram-assist.ps1`. Review the binaries and preserve the matching source and license information. The packager records the commit and checks file formats. It cannot prove which source produced a binary.
3. In the repository root, choose a new **game release** version and a new output directory. To ship the dashboard too, build it, run the offline packaging checks and include `-LauncherPath`. That option writes an independent signed descriptor and verifies the embedded public key and assembly version.

```powershell
$ErrorActionPreference = 'Stop'
.\scripts\Install-ViceVisorShortcut.ps1 -BuildOnly
.\scripts\Test-ViceVisorLauncherPackage.ps1
.\scripts\New-ViceVisorRelease.ps1 -Version 1.2.3 -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -LauncherPath .\target\vice-visor\desktop\ViceVisor-Launch.exe -OutputDirectory ..\vice-visor-v1.2.3
```

4. Create a [GitHub release](https://github.com/jthmz/Vice-Visor/releases/new) at the exact commit and tag printed by the packager, here **vice-visor-v1.2.3**. Attach **vice-visor.json**, **vodka.exe** and **ViceVisor.asi** from the same package. With `-LauncherPath`, also attach **launcher.json** and **ViceVisor-Launch.exe**. Keep these two assets together. Older game updaters ignore them. Keep ViceHook, third-party mods, private keys, user data and game files out of the release.
5. Attach the matching source ZIP and `THIRD-PARTY-NOTICES.txt` following [the 0.3.1 release](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1). Preserve upstream licenses and attribution files. Verify all seven assets, notes and supported story build before publishing as latest stable. The launcher looks only at the latest stable release. Include the current dashboard pair with each release if players on older versions should keep receiving it. Omitting `-LauncherPath` preserves the original five-asset game release workflow.

For offline game testing, copy **vice-visor.json**, **vodka.exe** and **ViceVisor.asi** together to an empty `%LOCALAPPDATA%\ViceVisor\pending` directory, then run the launcher with `--apply-pending`. This uses the same signature, version and file checks without contacting GitHub. For dashboard checks, run the two offline test scripts above. `--check-launcher` can verify public availability after a release goes live.
