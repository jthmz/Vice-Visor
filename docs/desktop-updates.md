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

Double-click **Vice Visor** on the desktop. The shortcut uses your regular game data under `%LOCALAPPDATA%\larp\data`. Press **F9** for live memory or **F10 → R** for Auto RAM Assist. The updater never changes your RAM preset.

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
4. Check the notes, supported story build and all three assets before publishing as the latest stable release. Launchers check on their next start. To ship a fix, publish a higher signed version. Editing an existing tag or changing the runner without signing a new descriptor will not update installed clients.

For offline testing, copy the three files together to an empty `%LOCALAPPDATA%\ViceVisor\pending` directory, then run the launcher with `--apply-pending`. This uses the same signature, version and file checks without contacting GitHub.
