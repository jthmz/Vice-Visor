# Vice Visor desktop shortcut and automatic updates

Use **Play Vice Visor** for your regular offline game. It checks for a [signed stable release](https://github.com/jthmz/Vice-Visor/releases/latest) before play. The signed public release is [Vice Visor 0.3.1](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1). The new launcher and development features shown here come from the current source.

**Story mode** shows the verified local release and whether automatic updates are paused. The signed updater replaces the runner and story plugin together. Refresh the dashboard itself with the shortcut installer below.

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

### Runtime files### Runtime files and NVIDIA profile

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

The following sequence applies to regular **Play Vice Visor**. Starting a runner directly or pressing Play in Americas Launcher skips this update check.

1. The launcher refuses a duplicate start if VODKA is already running. It checks for an interrupted install before proceeding.
2. It checks for a locally staged signed package, then queries [GitHub's latest release asset](https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases). A draft, a normal push or a release missing the signed descriptor cannot install an update.
3. It verifies the descriptor with the [publisher's public key](../launcher/ReleaseKey.xml). A new version needs a higher three-part number. The launcher only accepts the two fixed file names below and checks their sizes and SHA-256 hashes against the signed descriptor.
4. It backs up the existing runner and plugin, installs the pair, checks both files again and runs `vodka.exe config`. A failed install triggers recovery. If recovery itself fails, the launcher stops to avoid starting a mixed pair. Keep the backup and check the update log.
5. If the network is offline or a package fails verification, the existing working version stays available.

**Only** `vodka.exe` and `mods\ViceVisor.asi` update. Your game files, saves, settings, ViceHook, other mods and the launcher itself stay separate. After your first signed update, a local change to either managed file blocks automatic replacement. Rebuilding the shortcut from reviewed source is how you update the launcher or change its trusted key.

The network check contacts GitHub and its asset delivery service. No GitHub login or game telemetry upload is needed. Local logs live under `%LOCALAPPDATA%\ViceVisor\logs`. Read `updates.log` for installation results. A successful configuration check does not test gameplay.

## Pause, recover or check manually

Close the game first. Use these commands in PowerShell as needed.

| Action | Command |
| --- | --- |
| Pause updates | `New-Item "$env:LOCALAPPDATA\ViceVisor\updates-off" -ItemType File -Force` |
| Resume | `Remove-Item -LiteralPath "$env:LOCALAPPDATA\ViceVisor\updates-off"` |
| Check and install eligible updates without playing | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --update \| Out-String` |
| Restore the previous pair and pause | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --rollback \| Out-String` |

The previous pair is under `%LOCALAPPDATA%\ViceVisor\previous`. One successful installation replaces the prior rollback copy. Resume updates after you are ready to accept the current release again.

## Publish a stable update

These steps are for the maintainer. Players never need a private key. Sign from the original Windows signing profile. Its non-exportable private key stays in the Windows key container. Losing the profile or signing key requires a new trust pin and a manual launcher update for players. Keep the signing system protected.

1. Build and test the runner and story plugin from the same clean commit. Run `.\scripts\Test-ViceVisorUpdates.ps1` and `.\scripts\check-ram-assist.ps1`. Review the binaries and publish their corresponding source and license information. The packager records the commit and checks file format. It cannot prove which source produced a binary.
2. In the repository root, choose a new version. Adjust the build output paths below to match your build. The destination must be a new directory.

```powershell
.\scripts\New-ViceVisorRelease.ps1 -Version 1.2.3 -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -OutputDirectory ..\vice-visor-v1.2.3
```

3. Create a [GitHub release](https://github.com/jthmz/Vice-Visor/releases/new) at the exact commit printed by the packager. Use the printed tag, here **vice-visor-v1.2.3**. Attach **vice-visor.json**, **vodka.exe** and **ViceVisor.asi** from the same package. Keep ViceHook and game files out of the release.
4. Attach the matching source ZIP from that exact commit and `THIRD-PARTY-NOTICES.txt` alongside the three updater assets, following [the 0.3.1 release](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.3.1). Preserve upstream license texts and attribution files. Verify all five assets, the notes and supported story build before publishing as the latest stable release. Launchers check on their next start. To ship a fix, publish a higher signed version.

For offline testing, copy the three files together to an empty `%LOCALAPPDATA%\ViceVisor\pending` directory, then run the launcher with `--apply-pending`. This uses the same signature, version and file checks without contacting GitHub.
