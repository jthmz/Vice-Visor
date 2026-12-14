# Vice Life Studio · How it works

The character on screen is the starting point. The launcher picks a save and starts a session. The player creates a resident inside the game. [Read the controls and first afternoon guide](vice-life.md).

## Where the work lives

| Layer | Responsibility | What survives closing it |
| --- | --- | --- |
| Dashboard | Choose Story mode, a shared preview or a separate Studio. Display the active Studio resident. | Reads the local Life file. The dashboard never writes character data. |
| VODKA and Vice Visor | Render the F10 creator over gameplay. Handle the name, traits, work, portrait and purchase decisions. | A local Life book contains three residents, wallets, jobs, homes and optional outfit choices. |
| ViceHook and the Vice Visor plugin | Report current position, travel mode and whether a usable interior is loaded. | A confirmed home includes a room location and optionally an outside door. No route history is stored. |
| Modmee with VISE | Provide the experimental live 3D character editor through F5 in Studio. | The editor and game control those changes. A Life profile is independent of a Modmee preset. |
| Mandy Love | Apply one of nine complete outfits in the regular preview when Mandy replaces Lucia. | A kept fitting updates the mod setting and the resident’s saved outfit choice. The original is restored on an ordinary cancel. |

### Why use a separate editor

[Modmee’s release documentation](https://github.com/Modmee/modmee-character-editor/tree/v0.31.21) describes character previews, face controls and a wardrobe. Its authors report gameplay checks on VODKA 0.6.3. This project uses 0.7.3. Hair, face and clothing support can differ between characters and builds. Back up your saves even if you only plan to try one look.

The [Modmee creator input code](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/source/src/creator.inc#L11982-L11996) handles a foreground hotkey. We found no supported external command for setting sliders. Vice Visor handles **F5** by releasing F10 input and keeping the draft. Modmee receives the player’s own hotkey. On controller, select **3D appearance** to release F10 first, then use the editor’s shortcut. This keeps the two menus from driving each other. Studio reserves F5 for Modmee, leaving VODKA’s normal F5 behavior available in other sessions.

**Observed on the local 0.7.3 build.** The first F10 opened the creator. F5 handed off to Modmee. Its initial preview matched all 51 pieces of the on-screen character. Randomizing a whole look changed the visible 3D model and clothing. Some combinations omitted an item. The editor also disabled display refresh for **17 mesh sliders** because this renderer differs from the version it expects. Check `plugins\modmee.log` for `face display` if a jaw, chin, cheek, nose or lip adjustment looks unchanged. These two symptoms can happen even when Modmee starts successfully. Confirm the result in the world before relying on a saved look.

[Kerosene’s wardrobe implementation](https://github.com/ACDevkit/Kerosene/blob/fa6cc9adc9f4b1e6673873126b0fb9be2789e404/src/wardrobe.cpp#L740-L751) also illustrates why changing an outfit involves more than a list of items. Its implementation depends on a separate live dressing step. Vice Visor does not copy that implementation or edit the base game’s archives. The [Mandy fitting room](vice-life.md#see-your-outfit-in-the-world) works through the existing mod’s configuration. A conflicting edit by another app stops the fitting.

### Why both VISE and ViceHook

The [VISE compatibility layer](https://github.com/letilav0/VISE/blob/v0.5.2/docs/compat-layer.md) models an older ViceHook API. Vice Visor uses [ViceHook 0.9.0](install.md#verify-vicehook-090). The [VISE core](https://github.com/letilav0/VISE/blob/v0.5.2/core/src/core_dll.cpp#L5169-L5195) recognizes an external ViceHook installation. Studio keeps the original hook in `mods`, installs Modmee under `plugins` and omits the VISE ViceHook shim, trainer and unrelated scripts. The profiles here target game build 1.0.2.1.

### What makes a home real

A walkthrough of [Safehouses](https://vicemods6.com/mods/opensource/safehouses) gives a useful precedent for using places the player can enter. Vice Life uses a local, player-chosen address. The three pictures represent price tiers. Walk into a room you can revisit before paying.

The [story plugin](../plugins/vice-visor/life.hpp) asks the game for the character’s current interior, checks validity and readiness, and reports outside, inside or unknown. Older plugins can still send positions. Unknown, stale and vehicle samples cannot approve a purchase. The [deed checks](../crates/larp-hle/src/settings/menu/life/homes.rs) check location again on confirmation. The door helps you navigate back. A room check gates home activities. The interface can detect some businesses as well as homes and cannot identify a legal owner, unlock a door or guarantee access after a mission. Coordinates and height tolerances distinguish nearby locations imperfectly.

## Install a local Studio

This is optional developer setup for Windows x64. The stable release and launcher updater do not contain or install the two third-party native mods. Review both projects before installing. Separate saves reduce accidental overlap, but native plugins still run with your Windows account’s access.

1. Close the game. Have the current dashboard, verified runtime files, ViceHook 0.9.0 and existing story saves. Use either a matching [dashboard build](desktop-updates.md#signed-updates-and-local-builds) from this checkout or a working [local preview](desktop-updates.md#play-a-local-preview).
2. Download the two original archives from [VISE 0.5.2](https://github.com/letilav0/VISE/releases/tag/v0.5.2) and [Modmee 0.31.21](https://github.com/Modmee/modmee-character-editor/releases/tag/v0.31.21) to one folder. Leave them zipped.

| Archive | SHA-256 checked by the setup script |
| --- | --- |
| `VISE-Runner-Bundle-0.5.2-windows-x64.zip` | `715c8f97e31bfd4db2ae50a44c9996ab4cdf128b8e2601503694243ea89fef4e` |
| `ModmeeCharacterEditor-0.31.21.zip` | `f197bf17dcd0de3af202c95d06bd4aae7bca78d8473840c0be33b07e6e475f9a` |

**Using Updates → Build.** In the launcher, choose **Updates → Choose folder** and select this checkout. After **Build** finishes, choose **Open builds** and copy the full path of the completed build folder containing `vodka.exe`. Open PowerShell in this checkout. The example assumes Downloads contains the two archives. If a story save already contains a swapped character, append `-SaveSource 'D:\Backups\before-swap\saves'` to the setup command using your own earlier backup.

```powershell
$build = (Read-Host 'Path to the completed build').Trim('"')
.\scripts\New-ViceLifeStudio.ps1 -ArchiveDirectory "$HOME\Downloads" -BuildDirectory $build
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-studio | Out-String
```

Setup takes the executable, story plugin and shaders from the selected build. It looks for verified dependencies in the existing preview, otherwise in the private runtime or stock installation. Use `-RuntimeDirectory` to specify the folder that contains your runtime DLLs, bindings and `mods\ViceHook.dll`.

**Using an installed development preview.** If the installed preview already has matching replacement shaders, you can build the two binaries directly instead.

```powershell
cargo build --locked --release -p larp --bin vodka
if ($LASTEXITCODE) { throw 'Runner build failed' }
.\scripts\build-vice-visor-plugin.ps1
.\scripts\New-ViceLifeStudio.ps1 -ArchiveDirectory "$HOME\Downloads" -RunnerPath .\target\release\vodka.exe -PluginPath .\target\vice-visor\ViceVisor.asi
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-studio | Out-String
```

[Setup](../scripts/New-ViceLifeStudio.ps1) creates a dated backup of current regular saves and settings, then seeds a new folder at `%LOCALAPPDATA%\ViceVisor\studio`. Existing destinations are refused. The play button checks the local pair, the hook, the original VISE configuration and the isolated data tree. Unexpected mods or redirected data directories block launch. The dashboard never silently switches a broken Studio to your main saves.

Open **Vice Visor → Start Vice Life**. **Continue Vice Life** appears after the first successful Life save. The data folder shown by `--check-studio` should end in `ViceVisor\studio\data`. Use regular Story mode to return to the main profile. Keep the Studio folder if you want to return later. No saves are synchronized in either direction.

## Credits

- [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor/tree/v0.31.21) by Modmee, GPL-3.0-or-later. The author credits KLVS and Z-ROX for research and data. Setup keeps the license and attribution files in `licenses\Modmee`.
- [VISE](https://github.com/letilav0/VISE/tree/v0.5.2) by letilav0 and contributors, MIT. Its license stays in `licenses\VISE.txt`.
- [Mandy Love](https://github.com/UnrisenWeaver/mandy-love-vodka) by DeathWeaver builds on [Protagonist Swap](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory. It stays in its own installation.
- [Vice Visor project credits](../README.md#credits) cover the base runner, plugin SDK and original contributors. The launch art, resident and housing UI are part of Vice Visor. The third-party mods, save files and game assets remain outside this repository.
