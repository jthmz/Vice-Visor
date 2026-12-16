# Vice Visor desktop shortcut and automatic updates

**Close VODKA and choose Updates → Check for updates.** Confirm **Install update** if offered. Select **Play Vice Visor** to start the Story profile shown on the card. Check the version on the [latest release](https://github.com/jthmz/Vice-Visor/releases/latest). Vice Visor **0.4.4** uses **VODKA 0.7.6** and offers a separate signed **Windows launcher 1.2.6**. You can skip **Advanced** and all build steps.

**Story mode** shows the verified game release and whether updates are paused. Regular Play updates the runner and story plugin together. **The launcher also checks for its own signed updates.** If your shortcut predates launcher 1.1.0, [install the new dashboard once](#install-the-shortcut) to get this feature.

**E-Moto** arrives through the game update. The signed 0.4.4 runner contains all four [electric bikes](e-moto.md). Reopen the shortcut once dashboard 1.2.6 has downloaded, then choose **Play Vice Visor → F10 → Spawn → E-Moto**. Regular Play and an existing Mandy profile share the included models. Local overrides and saves stay in each profile’s folder.

**Vice Life** opens in regular Play with **F10 → Life**. The 0.4.4 release includes the runner and story plugin, the launcher, their signed manifests, source and notices. Optional native mods and the full wardrobe are separate. Existing [Studio](vice-life-research.md#install-a-local-studio) installations use copied saves. Dedicated `studio-life` remains private and outside the public update channels.

> **Which version matters?** Check the game version on the Story mode card. Vice Life and the controller shortcut arrived in [0.4.0](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.4.0). An older 0.3.1 game still needs **F10** even after the dashboard updates.

## Install the shortcut

Normal setup creates one desktop shortcut. The dashboard includes [Mods Manager](mods-manager.md) for the separate Mandy Love plugin. For an older launcher, `.\scripts\Install-ViceVisorShortcut.ps1 -ModsOnly` installs only the manager and its own shortcut. Signed runner updates leave the manager and optional mods in place.

For the Windows setup with a configured game and ViceHook, the [one-click installer](install.md) can install the runner, plugin and shortcut together. The manual shortcut option below is for an existing Vice Visor installation.

Use a working Vice Visor installation with the [story plugin](spawn.md#install-the-story-plugin) already installed. Configure the game path in Americas Launcher first. On Windows x64 the default runtime folder is `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release`. Check that it contains `vodka.exe`, `mods\ViceVisor.asi` and `mods\ViceHook.dll`. Back up local changes before opting in. To isolate the signed installation from Americas Launcher rebuilds, [copy the runtime](#keep-vice-visor-separate-from-americas-launcher-rebuilds) before installing the shortcut.

Open PowerShell in the Vice Visor checkout and run

```powershell
.\scripts\Install-ViceVisorShortcut.ps1
```

Double-click **Vice Visor** and choose **Play Vice Visor**. The default Story profile uses your regular game data under `%LOCALAPPDATA%\larp\data`. Press **F9** for live memory or **F10 → R** for Auto RAM Assist. The updater leaves your RAM preset alone.

### The desktop dashboard

![The Vice Visor launcher with Play, Mods Manager and a sample memory reading](art/vice-visor-launcher.png)

The current installer opens the dashboard. The original 0.3.1 shortcut starts the game directly. To skip the dashboard, run `.\scripts\Install-ViceVisorShortcut.ps1 -DirectPlay`. Running it again without that flag restores the dashboard.

The available RAM reading refreshes when the window regains focus. RAM Assist and Dual GPU reflect your saved game profile. For a first [Dual GPU comparison](dual-gpu.md), close VODKA and select **Dual GPU → Test → Save Test**. Regular Play reads the setting on the next launch. The mascot walks, waves and leaves after 2.76 seconds. Clicking or pressing a key skips it. The animation respects Windows animation preferences and high contrast. It has no in-game timer.

Select the cover beside Play to view or change it. Your copy stays in `%LOCALAPPDATA%\ViceVisor\cover.png`. **Mods Manager → Outfit gallery** opens [three photo albums](mods-manager.md#three-photo-albums). Mandy has nine built-in gameplay examples. Lucia and Jason each have nine slots for your photos. Choose **Characters** to manage Mandy Love.

**Garage**, **Controller** and **Vice Life guide** explain the shortcuts. From 0.4.0 onward, hold **Menu ☰ / Options** for 0.6 seconds or press **F10**. [Compare controller shortcuts](vice-visor.md#controller-shortcuts).

Choose **Play Vice Visor → F10 → Life** to create a resident, choose a job and tour homes. **Change clothes** and the **F5** editor require a separately installed wardrobe. Keep Mandy Love and the full editor in separate runtimes.

### Which story will Play open?

**Launcher 1.2.4** introduced [Switch character](mods-manager.md#switch-between-lucia-and-mandy) to private Play setups with a registered wardrobe. The label above Play tells you which story will open. **Lucia** uses regular saves and the full editor. **Mandy** uses a one-time copy of your saves and settings in her own folder. From **1.2.5**, a new Mandy story starts with her complete preset. Existing outfits and progress stay with the story you chose.

The dashboard shows RAM Assist and saves Dual GPU changes for the selected Story profile. Studio and dedicated Vice Life keep their own settings. **Community Pulse** opens [public GitHub project stats](https://jthmz.github.io/Vice-Visor/pulse/) in your browser.

### DualSense FX

With VODKA closed, choose **Controller → DualSense FX** and switch it **On**. Launch **Play Vice Visor**, open F10 and close it after a second. Look for a teal and pink menu light with the dynamic light bar enabled. A fixed color or disabled light bar takes precedence. Switch FX off before the next launch to disable the extras.

The two soft chimes are original Vice Visor sounds. Use one wired DualSense or Edge with the controller jack empty, haptics on and game feedback above zero. Windows must expose a four-channel 48 kHz USB output for the pad. Keep your regular audio device as the default for playback and communication. Bluetooth, an ambiguous controller or an unverified output keeps the cues silent. Vice Visor briefly selects the controller’s internal speaker for a cue. It leaves Windows routing and volume alone. Firmware and driver settings can still silence the speaker.

### Runtime files and NVIDIA profile

![Runtime window with an example missing SDL3 package](art/vice-visor-runtime.png)

Select **Runtime** for a local SHA-256 check. The example shows one missing dependency. Close VODKA before making changes. **Install missing** fills gaps in the standard packages. Turn on **Include extras** to include both optional DLSS components, or install a single missing package from its row. The dashboard first looks for a matching file in your original VODKA installation. It fetches remaining files directly from the sources in the [runtime catalog](../launcher/desktop/RuntimeFiles.cs). These include community software and publisher licenses. A custom or mismatched file stays untouched. Check **Details** to find the file.

**NVIDIA profile** runs the selected VODKA executable’s `nvprofile` command after confirmation. This is a persistent per-application driver setting for the shader heap. Verify the executable path in the prompt. If the command requests administrator rights, Windows presents a separate approval prompt. You can decline. Checking and installing runtime files never invokes this command. The runner’s own startup behavior is unchanged.

To check **DLSS 2×**, open **F10 → Performance** and highlight **Frame generation**. The value is your saved request. The recent average shows what DLSS actually presented once samples arrive. **Frame generator** on its default setting prefers DLSS where available. Regular Play and Studio keep separate settings.

Starting with dashboard 1.2.3, Play checks the installed DLSS and FidelityFX libraries against the catalog and passes their folders to VODKA at launch. It respects custom runtime paths. If the log says a folder is unset, open **Runtime** and check the files in the installation you launched. Changing runtime files requires a restart. Play leaves the FPS limit, generator and multiplier under your control.

### Signed updates and local builds

![Updates with a signed release check, source controls, a Build button and live activity log](art/vice-visor-builds.png)

**For normal play, choose Updates → Check for updates.** The top-row button opens this page directly. The check reads the signed release information. If a newer release is available and the installed files are eligible, choose **Install update** or **Cancel**. Close VODKA before installing. If a previous installation was interrupted, choose **Recover files** first.

### Is my VODKA version current?

**Dashboard 1.2.3 and later** show two VODKA versions. **Play** is the engine in your regular Vice Visor installation. **Upstream** is the latest stable release marked by the [VODKA team](https://github.com/skuza-oss/vodka/releases/latest). Open **Updates → Check VODKA** to refresh that comparison, even with automatic updates paused. **Release notes** opens the official notes for the version found. A failed lookup leaves the latest version unknown.

**Upgrading from 0.4.3?** The engine stays on VODKA 0.7.6. Look for **Vice Visor 0.4.4** on the Story mode card to confirm the game update. Changing the dashboard alone leaves the previous game menu in place.

**Upgrading from 0.4.2?** The signed game update moves regular Play from VODKA 0.7.3 to 0.7.6. Dashboard **1.2.6** reads the offered engine from the signed release information. The installed version changes after both the runner and plugin pass verification and the runner passes its configuration check. If an older dashboard cannot identify the engine, close VODKA and reopen the shortcut after the launcher update finishes.

**For the next upstream release**, the [Windows comparison workflow](https://github.com/jthmz/Vice-Visor/actions/workflows/vodka-upstream.yml) checks GitHub twice daily. Run `./scripts/Test-VodkaUpstream.ps1 -Fetch -RequireCurrent` locally for the read-only comparison. It resolves the exact tag, checks the reviewed base and reports conflicts without changing your checkout.

On a newer stable tag that merges cleanly in the engine paths, a separate hosted Windows machine compiles the combined source, runs the runtime tests and checks the version inside the executable. The trial runs external code on that temporary machine. It has no signing key, publication permissions or access to player installations. **Run workflow** repeats the trial on demand, even when the reviewed version matches. A newer tag keeps the review open until maintainers check dependencies, test in the game and merge the port. A successful build alone never changes Play.

The [Windows build check on main](https://github.com/jthmz/Vice-Visor/actions/workflows/vodka-landed.yml) also runs when the reviewed version or runner identity changes. It tests the merged code, even when a port lands between scheduled checks. The job compares the reviewed VODKA version, Cargo package and compiled Windows executable. It records the commit, build ID and SHA-256 for that test run.

For a separate test build, choose **Updates → Advanced → Update source**. Read the VODKA version next to the selected commit before choosing **Build**. If it is behind the official release, the port is still pending in that snapshot. **Open builds** shows the output files. Regular Play keeps its signed version.

**Advanced** shows the engine in the selected Vice Visor source and the version in a finished test build separately. A changed source folder does not update the last build. The launcher records the built version with the hashes of both new files in `test-engine.txt`. Older or changed pairs can show an unknown version. This file has no effect on the signed Play installation.

**Verified stable** means the installed runner and plugin match the signed receipt. Regular Play checks the signed feed unless updates are paused. Local changes to either file after a signed installation block replacement. Without a signed receipt, Play leaves your local build alone. Back up your files and choose **Updates → Check for updates** to review the first signed installation.

**Local Story / Auto Update** means this PC has explicitly enrolled a tested local runner and plugin for regular Play. The controller shortcut, regular mods and story saves all use that button. Studio keeps its own editor and save folder. The dashboard hides the duplicate preview action while this enrollment is active.

The launcher compares the exact pair and its last signed receipt with the three hashes in `story-local.txt`. The last signed version sets the minimum for future upgrades. A newer signed release replaces the pair together after verification. The launcher keeps the local build when GitHub has the same or an older version. Further edits to either binary block automatic replacement. Ordinary preview builds never enroll themselves. Automatic updates follow published releases, so a commit pushed to GitHub alone does not trigger a download.

**To build a separate copy**, install rustup, MSVC x64 Build Tools, the Windows SDK and the DirectX Shader Compiler (DXC). Close VODKA and open **Updates → Advanced**.

1. **Update source** downloads a snapshot of [Vice Visor main](https://github.com/jthmz/Vice-Visor/tree/main) into `%LOCALAPPDATA%\ViceVisor\sources`. The short commit ID identifies the snapshot. The launcher remembers the selected download and reuses it if the commit is unchanged. It leaves your Git checkouts alone. The [gameplay videos](https://jthmz.github.io/Vice-Visor/street-test/) stay online so the ZIP fits the 64 MiB limit. If an older download failed with a size error, run **Update source** again for the latest snapshot.
2. **Choose folder** is an alternative if you already have source. Select the root of a trusted **Vice Visor** checkout containing `Cargo.toml`. This choice lasts for the session. A stock VODKA checkout lacks the matching story plugin and Vice Visor menu.
3. A **yellow dot** means the selected source is ready to build. Check the VODKA version, especially if the public branch is older than your local work. Select **Build**, review the path and confirm **Start build**. Compilation runs scripts from that folder and may download dependencies.
4. Watch **Activity** for download and compiler messages. **Open builds** shows time-stamped output folders under `%LOCALAPPDATA%\ViceVisor\builds`. A completed folder contains `vodka.exe`, `mods\ViceVisor.asi`, `shader-replace` and `build.log`. On failure, look for the log path in Activity.

**Build leaves the playable installation untouched.** It uses a private workspace and a separate Cargo cache. A successful compilation creates test files. Running them still requires matching runtime packages, your own game files and ViceHook for story controls.

**Studio still requires VODKA 0.7.3.** Keep your existing Studio installation. For a new one, follow [Studio setup](vice-life-research.md#install-a-local-studio) with a compatible build from the [0.4.2 release](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.4.2). A test build of 0.4.4 uses 0.7.6 and cannot create this editor profile.

Signed builds come from GitHub Releases. Development sources come from GitHub, and runtime packages come from their publishers. Running this setup requires no project-owned download server. It still uses the configured game path from Americas Launcher.

### Play a local preview

Vice Visor **0.4.4** integrates [skuza-oss/vodka v0.7.6 at `0f331e0`](https://github.com/skuza-oss/vodka/commit/0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc). **0.7.6** identifies the engine inside the signed runner. The two-file game update keeps your installed runtime libraries and shader replacements. The optional NVIDIA Reflex 2 Frame Warp download is separate. DLSS frame generation works without it.

On older game releases, the dashboard shows **Play Life preview** or **Local preview · 0.7.3 · Story saves** when it recognizes a separate local installation under `%LOCALAPPDATA%\ViceVisor\preview`. This folder has its own runner, matching shaders and runtime packages, `mods\ViceVisor.asi` and [`mods\ViceHook.dll`](install.md#verify-vicehook-090). Regular Play and the preview share the game path, settings and story saves. Optional mods installed for one runtime stay in that runtime’s `mods` folder.

For developers, the local `preview\engine-version.txt` records three lines in order. The first is the engine version from `apps\larp\Cargo.toml`, the second is the SHA-256 of `vodka.exe` and the third is the SHA-256 of `mods\ViceVisor.asi`. The launcher compares both files with this record. A matching fingerprint identifies the local build. Only the signed release manifest authenticates a publisher.

To check the preview paths and fingerprints without starting VODKA, run the following in PowerShell.

```powershell
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-preview | Out-String
```

The preview skips signed updates and rollback. Regular **Play Vice Visor** continues to use the normal update path. If the preview check fails after a rebuild, verify the installed pair, its local record and the preview’s own ViceHook copy.

### Keep Vice Visor separate from Americas Launcher rebuilds

When Americas Launcher rebuilds VODKA it can replace the runner in its own release folder. To keep Vice Visor independent, close the game and let any update finish. Copy your working Vice Visor runtime to `%LOCALAPPDATA%\ViceVisor\runtime`. Include the runner, the `mods` and `shader-replace` folders, runtime DLLs and their supporting folders. Keep the game and saves where they are.

Create an empty file named `vice-visor-local.txt` directly beside the copied `vodka.exe`. Then run the shortcut installation command above. The shortcut installer, regular Play, updater and rollback select this folder while the file exists. If a required file is missing, the launcher reports its path and stops. Repair the private copy before retrying. Without the marker, regular Play uses the default Americas Launcher folder. The Life preview always uses its own folder.

To check the selected path without launching the game or downloading an update, run `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check | Out-String` in PowerShell. The first line should end in `\ViceVisor\runtime\vodka.exe` for the private installation. With Mandy selected in the dashboard, a synchronized profile shows `\ViceVisor\mandy-play\vodka.exe` instead. Both read the game path from Americas Launcher.

## What happens on launch?

### Dashboard updates

Opening the installed **Vice Visor** shortcut checks the dashboard in the background. This also works with [direct play](#the-desktop-dashboard). You can close the dashboard while the download finishes. A verified update takes effect on the next normal start while the game is closed. There is no need to rebuild or download a new installer for each release.

The launcher reads `launcher.json` from the latest stable GitHub release and checks its signature using the [embedded publisher key](../launcher/ReleaseKey.xml). The descriptor names the release tag, launcher version, exact byte count and SHA-256. The only accepted download is **ViceVisor-Launch.exe** from that tag. A missing descriptor means the release has no dashboard update. Versions are compared separately from game releases. A newer game release can carry the same dashboard version.

From **1.2.4**, the launcher includes Mods Manager. The signed launcher download updates both. It won’t install Mandy Love, VISE or the clothes editor. The separate **ViceVisor-Mods.exe** from setup keeps its own version.

The current launcher checks the staged file again before installing it. A temporary copy of the installed launcher runs a startup check on the candidate, backs up the working executable as `launcher-previous.bin`, replaces the old file and checks the installed copy. A failed startup check keeps or restores the old version and marks that specific download so it is skipped on later starts. Rebuilding the launcher between download and restart invalidates that staged copy. An offline start can still use an already verified download.

### Studio updates

**0.4.4 has no Studio download.** These optional controls apply to a separately installed [Studio](vice-life-research.md#install-a-local-studio) on VODKA 0.7.3 with Modmee 0.31.21 and VISE 0.5.2. They only install a matching signed Studio package when one is published. A normal update cannot add the editor or create a private Life profile.

1. Close VODKA. In the dashboard choose **Vice Life guide → Enable updates**. The Studio card shows **AUTO**. Return to the guide to pause or resume.
2. Choose **Start Vice Life** or **Continue Vice Life**. Each start checks GitHub for a newer signed Studio build. If you are offline or the release has no Studio files, you can keep playing your existing build.
3. A successful update replaces the Studio runner, Vice Visor plugin and Modmee editor together. Your saves, outfits, bindings, graphics settings, VISE, ViceHook and regular game installation stay in place. If a swap is interrupted, choose **Recover Studio**. The launcher checks the backup and restores the previous build before starting.

![The Vice Life guide with Pause updates visible when Studio updates are enabled](art/studio-updates.png)

To check availability without installing or launching, run this in PowerShell with the game closed.

```powershell
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-studio-updates | Out-String
```

The same launcher accepts `--enable-studio-updates` and `--pause-studio-updates`. The first opt-in records the three local SHA-256 hashes and the minimum version 0.3.1 in `studio\updates-on.txt`. This records what you chose to keep. It does not authenticate your local build. Later installs require a signed `studio.json` for the `vice-life-studio` channel, a higher version, matching sizes and hashes, and a successful configuration check. A changed local file blocks automatic replacement. Pausing and resuming preserves the original record.

The signed receipt lives in `studio\studio-installed.json` and the recovery copy in `studio\studio-previous`. Keep these files if you see a recovery message. A pause file at `studio\updates-off` affects Studio alone. The global pause below takes precedence.

### Game updates

The following sequence applies to regular **Play Vice Visor**. Starting a runner directly or pressing Play in Americas Launcher skips both update checks.

**Mandy selected for Play?** The normal Play update runs first. The launcher then checks the private Mandy installation and synchronizes only `vodka.exe` and `mods\ViceVisor.asi` from the verified stable or enrolled local Story build. It checks both files again before launch. If verification fails, Play stops. Your two sets of saves stay separate.

1. The launcher refuses a duplicate start if VODKA is already running. It checks for an interrupted install before proceeding.
2. It checks for a locally staged signed package, then queries [GitHub's latest release asset](https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases). A draft, a normal push or a release missing the signed descriptor cannot install an update.
3. It verifies the descriptor with the [publisher's public key](../launcher/ReleaseKey.xml). A new version needs a higher three-part number. The launcher only accepts the two fixed file names below and checks their sizes and SHA-256 hashes against the signed descriptor.
4. It backs up the existing runner and plugin, installs the pair, checks both files again and runs `vodka.exe config`. A failed install triggers recovery. If recovery itself fails, the launcher stops to avoid starting a mixed pair. Keep the backup and check the update log.
5. If the network is offline or a package fails verification, the existing working version stays available.

The game update changes `vodka.exe` and `mods\ViceVisor.asi`. After your first signed game update, a local edit to either file blocks automatic replacement. Both update paths leave your game archives, saves, settings, ViceHook, the standalone Mods Manager, other mods and Studio installation alone. Changing the trusted key requires a manual installation from reviewed source.

The network check contacts GitHub and its asset delivery service. No GitHub login or game telemetry upload is needed. Local logs live under `%LOCALAPPDATA%\ViceVisor\logs`. Read `updates.log` for installation results. A successful configuration check does not test gameplay.

## Pause, recover or check manually

Close the game first. Use these commands in PowerShell as needed.

| Action | Command |
| --- | --- |
| Pause launcher, game and Studio updates | `New-Item "$env:LOCALAPPDATA\ViceVisor\updates-off" -ItemType File -Force` |
| Resume | `Remove-Item -LiteralPath "$env:LOCALAPPDATA\ViceVisor\updates-off"` |
| Check the dashboard version and signed availability | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-launcher \| Out-String` |
| Download a dashboard update for the next normal start | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --update-launcher \| Out-String` |
| Check and install an eligible game update without playing | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --update \| Out-String` |
| Restore the previous pair and pause | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --rollback \| Out-String` |

The previous game pair is under `%LOCALAPPDATA%\ViceVisor\previous`. One successful game installation replaces the prior rollback copy. The rollback command leaves the dashboard installed. For repeated launcher errors, pause updates, close all launcher and game windows, and [reinstall the shortcut](#install-the-shortcut) from a reviewed checkout. Resume updates when ready.

## Publish a stable update

These steps are for the maintainer. Players never need a private key. Sign from the original Windows signing profile. Its non-exportable private key stays in the Windows key container. Losing the profile or signing key requires a new trust pin and a manual launcher update for players. Keep the signing system protected.

1. For a new dashboard, increase `AssemblyVersion` in [ViceVisor.cs](../launcher/desktop/ViceVisor.cs). Use four numeric components ending in zero. For example, `1.1.0.0` ships as launcher **1.1.0**. Each changed dashboard needs a higher version. Commit this change first.
2. From a clean commit, run `.\scripts\Test-ViceVisorUpdates.ps1`, `.\scripts\Test-ViceVisorInstall.ps1`, `.\scripts\Test-ViceVisorMods.ps1`, `.\scripts\check-ram-assist.ps1` and `.\scripts\tests\vice-visor-build-id.ps1`. Stop on failure. Build the runner and story plugin together from the repository root. Use a fresh ID for every attempt, even when rebuilding the same commit.

```powershell
$ErrorActionPreference = 'Stop'
$commit = git rev-parse --verify HEAD
if ($LASTEXITCODE -or $commit -cnotmatch '\A[0-9a-f]{40}\z') { throw 'Expected a Git commit.' }
$changes = git status --porcelain
if ($LASTEXITCODE -or $changes) { throw 'Expected a clean checkout.' }
$buildId = $commit.Substring(0,12) + '-' + [DateTime]::UtcNow.ToString('yyyyMMddHHmmss', [Globalization.CultureInfo]::InvariantCulture)
Write-Output "Building $buildId"
$prior = $env:VODKA_BUILD_ID
try {
    $env:VODKA_BUILD_ID = $buildId
    cargo build --locked --release -p larp --bin vodka --target-dir .\target
    if ($LASTEXITCODE) { throw 'Runner build failed.' }
} finally {
    if ($null -eq $prior) { Remove-Item Env:VODKA_BUILD_ID -ErrorAction SilentlyContinue }
    else { $env:VODKA_BUILD_ID = $prior }
}
.\scripts\build-vice-visor-plugin.ps1 -BuildId $buildId
.\scripts\Assert-ViceVisorBuildId.ps1 -Path .\target\release\vodka.exe,.\target\vice-visor\ViceVisor.asi -ExpectedBuildId $buildId -Commit $commit
```

3. Review and test the binaries. In the same PowerShell session, choose a new **game release** version and a new output directory. Use `-ExpectedBuildId` to check both staged binaries against this build and the current commit before signing. If a build was interrupted, repeat step 2. The marker catches stale files but cannot authenticate their source. Existing external workflows can omit this check. To ship the dashboard too, build it, run the offline packaging checks and include `-LauncherPath`. That option writes an independent signed descriptor and verifies the embedded public key and assembly version.

```powershell
$ErrorActionPreference = 'Stop'
$gameVersion = '0.4.2' # Previous example. Replace with the next unused game release number.
.\scripts\Install-ViceVisorShortcut.ps1 -BuildOnly
.\scripts\Test-ViceVisorLauncherPackage.ps1
.\scripts\New-ViceVisorRelease.ps1 -Version $gameVersion -ExpectedBuildId $buildId -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi -LauncherPath .\target\vice-visor\desktop\ViceVisor-Launch.exe -OutputDirectory "..\vice-visor-v$gameVersion"
```

4. Create a [GitHub release](https://github.com/jthmz/Vice-Visor/releases/new) at the exact commit and tag printed by the packager. The tag uses the **game** version. Attach **vice-visor.json**, **vodka.exe** and **ViceVisor.asi** from the same package. With `-LauncherPath`, also attach **launcher.json** and **ViceVisor-Launch.exe**. Keep these two assets together. Older game updaters ignore them. Keep ViceHook, third-party mods, private keys, user data and game files out of the release.
5. Attach the matching `Vice-Visor-<game version>-source.zip` and `THIRD-PARTY-NOTICES.txt` following [the 0.4.1 release](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.4.1). Preserve upstream licenses and attribution files. Verify every asset, the notes and supported story build before publishing as latest stable. Include the current dashboard pair with each release if players on older versions should keep receiving it. Omit both optional paths for the five-asset game release workflow.

**Optional Studio channel.** Only include a tested 0.7.3 runner and plugin that work in both environments. Build the [matching editor](vice-life-wardrobe.md) from reviewed source. Add `-StudioEditorPath <build-folder>\modmee_core.dll` to the packaging command in step 3. Check the four additional files and attach them to the same release. They are `studio.json`, `studio-vodka.exe`, `studio-ViceVisor.asi` and `studio-modmee_core.dll`. Provide the complete corresponding source for the modified editor, its build instructions, upstream notices and license alongside that release. Keep the original loaders, game files and user profiles out of the package. Omitting these assets leaves existing Studio builds in place.

For offline game testing, copy **vice-visor.json**, **vodka.exe** and **ViceVisor.asi** together to an empty `%LOCALAPPDATA%\ViceVisor\pending` directory, then run the launcher with `--apply-pending`. This uses the same signature, version and file checks without contacting GitHub. For dashboard checks, run the two offline test scripts above. `--check-launcher` can verify public availability after a release goes live.
