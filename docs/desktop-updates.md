# Vice Visor desktop shortcut and automatic updates

The optional Windows shortcut starts your configured offline game. It checks the [latest stable release](https://github.com/jthmz/Vice-Visor/releases) before play. It never downloads code from a branch. The regular Americas Launcher button and a direct launch of `vodka.exe` skip this check.

## Install the shortcut

This checkout also builds [Vice Visor Mods](mods-manager.md). It manages the separate Mandy Love plugin. Running `.\scripts\Install-ViceVisorShortcut.ps1 -ModsOnly` installs only the manager and its shortcut. Signed runner updates leave the manager and optional mods in place.

For the Windows setup with a configured game and ViceHook, the [one-click installer](install.md) can install the runner, plugin and shortcut together. The manual shortcut option below is for an existing Vice Visor installation.

Use the [Vice Visor build](../README.md#build-this-fork) with the [story plugin](spawn.md#install-the-story-plugin) already installed. Configure the game path in Americas Launcher first. On Windows x64 the default runtime folder is `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release`. Check that it contains your custom `vodka.exe`, `mods\ViceVisor.asi` and `mods\ViceHook.dll`. Back up local changes before opting in. To keep a separate copy, follow the steps below before installing the shortcut.

Open PowerShell in the Vice Visor checkout and run

```powershell
.\scripts\Install-ViceVisorShortcut.ps1
```

Double-click **Vice Visor** and choose **Play Vice Visor**. The shortcut uses your regular game data under `%LOCALAPPDATA%\larp\data`. Press **F9** for live memory or **F10 → R** for Auto RAM Assist. The updater leaves your RAM preset alone.

### The desktop dashboard

![The Vice Visor launcher with Play, Mods Manager and a sample memory reading](art/vice-visor-launcher.png)

The current source installer opens a dashboard. The original 0.3.1 package still opens the game directly. To skip the dashboard, run `.\scripts\Install-ViceVisorShortcut.ps1 -DirectPlay`. Running it again without that flag restores the dashboard. The executable itself accepts `--home` for the dashboard and no arguments for direct play.

The available RAM reading refreshes when the window regains focus. The two settings come from your saved game profile. See [Dual GPU](dual-gpu.md) for the experimental helper. The mascot walks, waves and leaves after 2.76 seconds. Clicking or pressing a key skips it. The animation respects Windows animation preferences and high contrast. It has no in-game timer.

Select the cover beside Play to view or change it. Your copy stays in `%LOCALAPPDATA%\ViceVisor\cover.png`. **Mods Manager** opens the [outfit gallery](mods-manager.md#try-looks-and-build-a-gallery).

### Runtime files and NVIDIA profile

![Runtime window with an example missing SDL3 package](art/vice-visor-runtime.png)

Select **Runtime** for a local SHA-256 check. The example shows one missing dependency. Close VODKA before making changes. **Install missing** fills gaps in the standard packages. Turn on **Include optional** to include both optional DLSS components, or install a single missing package from its row. The dashboard first looks for a matching file in your original VODKA installation. It fetches remaining files directly from the sources in the [runtime catalog](../launcher/desktop/RuntimeFiles.cs). These include community software and publisher licenses. A custom or mismatched file stays untouched. Check **Details** to find the file.

**NVIDIA profile** runs the selected VODKA executable’s `nvprofile` command after confirmation. This is a persistent per-application driver setting for the shader heap. Verify the executable path in the prompt. If the command requests administrator rights, Windows presents a separate approval prompt. You can decline. Checking and installing runtime files never invokes this command. The runner’s own startup behavior is unchanged.

### Signed updates and local builds

![Two paths for updating a signed pair and making a separate source build](art/vice-visor-builds.png)

Open **Runtime → Updates & builds**. **Update stable** checks the signed release on GitHub and installs a newer pair when eligible. The local status compares both files with the signed receipt. **Local files differ** can mean you installed a preview. Keep a backup before changing installations.

For a source build, choose **Get source**, extract the ZIP and select **Build from folder**. Choose the folder containing `Cargo.toml`. Building executes scripts from the selected source, so choose a checkout you trust. Install rustup, MSVC x64 Build Tools, the Windows SDK and DXC first. The launcher copies build inputs to a private workspace, uses a dedicated Cargo cache and produces a time-stamped directory under `%LOCALAPPDATA%\ViceVisor\builds`. Open **Builds folder** for the runner, plugin and build log. The launcher leaves the active runtime and both Git working trees alone. A preview needs a working runtime and a separate ViceHook installation for story controls.

Signed builds come from GitHub Releases. Development sources come from GitHub, and runtime packages come from their publishers. Running this setup requires no project-owned download server. It still uses the configured game path from Americas Launcher.

### Keep Vice Visor separate from Americas Launcher rebuilds

When Americas Launcher rebuilds VODKA it can replace the runner in its own release folder. To keep Vice Visor independent, close the game and let any update finish. Copy your working Vice Visor runtime to `%LOCALAPPDATA%\ViceVisor\runtime`. Include the runner, the `mods` and `shader-replace` folders, runtime DLLs and their supporting folders. Keep the game and saves where they are.

Create an empty file named `vice-visor-local.txt` directly beside the copied `vodka.exe`. Then run the shortcut installation command above. The shortcut installer, launcher, updater and rollback all select this folder while the file exists. If a required file is missing, the launcher reports its path and stops. Repair the private copy before retrying. Without the marker, the shortcut uses the default Americas Launcher folder.

To check the selected path without launching the game or downloading an update, run `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check | Out-String` in PowerShell. The first line should end in `\ViceVisor\runtime\vodka.exe`. The shortcut still reads the game path from Americas Launcher and uses the same settings and saves.

## What happens on launch?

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
| Check now without playing | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --update \| Out-String` |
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
