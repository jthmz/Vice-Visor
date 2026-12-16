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

[Modmee’s release documentation](https://github.com/Modmee/modmee-character-editor/tree/v0.31.21) describes character previews, face controls and a wardrobe. Its authors report gameplay checks on VODKA 0.6.3. Studio uses 0.7.3. Regular Play in Vice Visor 0.4.3 uses 0.7.6. Hair, face and clothing support can differ between characters and builds. Back up your saves even if you only plan to try one look.

The [Modmee creator input code](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/source/src/creator.inc#L11982-L11996) handles a foreground hotkey. We found no supported external command for setting sliders. Vice Visor handles **F5** by releasing F10 input and keeping the draft. Modmee receives the player’s own hotkey. On controller, select **3D appearance** to release F10 first, then use the editor’s shortcut. This keeps the two menus from driving each other. Studio reserves F5 for Modmee, leaving VODKA’s normal F5 behavior available in other sessions.

### Face edits and outfit checks

On the original 0.7.3 preview, the editor could change the shape in memory while the graphics card kept drawing an older copy. Modmee disabled the refresh for **17 mesh sliders** covering the jaw, chin, cheeks, nose and lips. The separate head, eyes, ears, teeth and neck controls use another path.

The updated source build answers [Modmee’s versioned renderer request](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/source/src/face_display.inc#L219-L248). The runner checks the address and length against its streaming memory, looks up the matching live vertex buffers, and queues the changed portions for the next submission. A missing, unreadable or retired buffer can make the editor wait for a retry. The runner keeps no pointers to an old character.

In Studio, open F5 and move a jaw control. Check `plugins\modmee.log` for the latest **face display** line in this session. **refresh 1 (renderer API)** means the renderer accepted the upload. Check the face on screen as well. **refresh pending** means the upload hasn't been accepted yet. **refresh disabled** on an older copy can mean Studio still points to the previous runner. Updating the launcher alone leaves Studio’s runner unchanged.

**Studio tests, December 14, 2026.** On Windows with VODKA 0.7.3 and Modmee 0.31.21, one temporary Lucia preset set all 17 mesh controls to nonzero values. The renderer accepted the refresh. Modmee reported 4,789 of 8,983 vertices moved, with a maximum displacement of 10.8 mm. The original character file was restored and its SHA-256 matched.

In a second session we moved each of the 17 controls in F5. Each change produced a fresh mesh update. The first jaw adjustment moved 1,844 vertices. These measurements tell us the geometry changed. How natural the results look at different angles, and how other models respond, still need visual checks.

Outfits have a separate failure mode. In the original whole-character randomizer, three of four sampled rolls reported missing items, including the Velasco jersey and three cosmetics. Some purchases expand to several pieces, and a jacket can occupy a slot a shirt needs. The [optional wardrobe build](vice-life-wardrobe.md) checks the pieces, prioritizes core clothing and allows a bounded second fitting on random rolls. Manual picks stay under the player’s control.

[Kerosene’s wardrobe implementation](https://github.com/ACDevkit/Kerosene/blob/fa6cc9adc9f4b1e6673873126b0fb9be2789e404/src/wardrobe.cpp#L740-L751) also illustrates why changing an outfit involves more than a list of items. Its implementation depends on a separate live dressing step. Vice Visor does not copy that implementation or edit the base game’s archives. The [Mandy fitting room](vice-life.md#see-your-outfit-in-the-world) works through the existing mod’s configuration. A conflicting edit by another app stops the fitting.

### Why both VISE and ViceHook

The [VISE compatibility layer](https://github.com/letilav0/VISE/blob/v0.5.2/docs/compat-layer.md) models an older ViceHook API. Vice Visor uses [ViceHook 0.9.0](install.md#verify-vicehook-090). The [VISE core](https://github.com/letilav0/VISE/blob/v0.5.2/core/src/core_dll.cpp#L5169-L5195) recognizes an external ViceHook installation. Studio keeps the original hook in `mods`, installs Modmee under `plugins` and omits the VISE ViceHook shim, trainer and unrelated scripts. The profiles here target game build 1.0.2.1.

### What makes a home real

A walkthrough of [Safehouses](https://vicemods6.com/mods/opensource/safehouses) gives a useful precedent for using places the player can enter. Vice Life uses a local, player-chosen address. The three pictures represent price tiers. Walk into a room you can revisit before paying.

The [story plugin](../plugins/vice-visor/life.hpp) asks the game which interior contains the character and checks that it is valid and loaded. When the game has assigned no interior to the character, the plugin compares the room at the player’s position with the room reported by the floor collision. To count as inside, both must identify the same valid, loaded interior and the surface must pass the indoor check. A building on the map alone is insufficient. In a Studio test, two points in a damaged house returned a building ID while the floor registered as outside. The plugin withheld confirmation at both spots.

Older plugins can still send positions. Unknown, stale and vehicle samples cannot approve a purchase. The [deed checks](../crates/larp-hle/src/settings/menu/life/homes.rs) check the location again when you confirm. The door helps you navigate back. A room check gates home activities. The game may recognize some businesses as interiors too. Vice Life cannot identify a legal owner, unlock a door or guarantee access after a mission. Nearby rooms and different floors can fall within the same distance and height limits.

**Purchase test, December 14, 2026.** In a separate Studio save, a temporary test plugin positioned Lucia on a loaded motel floor and logged the game’s room readings. The character, position and floor all identified the same indoor space. We used the ordinary **F10 → Life → Homes** menu to buy the **Sunset Courts** tier there. The review showed $1,200 and a $250 balance after payment. Confirmation changed the card from **For sale** to **Owned**, showed **At home** and made home cooking free. The dashboard read back the $250 balance after a restart.

We restored the original outdoor story save and restarted Studio with the regular Vice Visor plugin. **Continue Vice Life** showed the same balance. In F10 the property still read **Owned**. The Homes row gave the distance and compass direction back to the room, sleep was unavailable and meals switched from free cooking to $25 takeout.

**Street test, same save.** We placed Lucia in the outdoor lot, walked out to the roadworks opposite Taco Bomb, then walked back from the roadside past the office to rooms 07 and 06. The test plugin supplied walking inputs without moving the character across the threshold or changing door collision. The road query returned zero even at the street, so we used the visible barriers and pavement to identify the start. Plywood and police tape covered the entrances. Forward movement and the interaction button left Lucia outside. The nearest recorded sample was 5.71 m from the saved spot. No sample on the walk had a room assigned to the character or an indoor floor. F10 showed **Owned** with sleep still restricted. This tests one story state. The regular plugin has no test positioning or walking controls.

The driveway also exposed an overlap between the building bounds and outdoor paving. When the character and floor both lack an interior, the plugin now accepts a point inside those bounds as **Outside** only if the region is valid and ready and the surface reports outdoors. Loading or inconsistent readings stay inconclusive. Check a door both ways before paying. You can [move an existing home for free](vice-life.md).

## Install a local Studio

This is optional developer setup for Windows x64. The stable release and launcher updater do not contain or install the two third-party native mods. Review both projects before installing. Separate saves reduce accidental overlap, but native plugins still run with your Windows account’s access.

1. Close the game. Have the current dashboard, verified runtime files, ViceHook 0.9.0 and existing story saves. Studio needs a separate **VODKA 0.7.3** build. Keep your working Studio copy if you already have one. A regular Play build from 0.4.3 uses 0.7.6 and will fail this check.
2. Download the two original archives from [VISE 0.5.2](https://github.com/letilav0/VISE/releases/tag/v0.5.2) and [Modmee 0.31.21](https://github.com/Modmee/modmee-character-editor/releases/tag/v0.31.21) to one folder. Leave them zipped.

| Archive | SHA-256 checked by the setup script |
| --- | --- |
| `VISE-Runner-Bundle-0.5.2-windows-x64.zip` | `715c8f97e31bfd4db2ae50a44c9996ab4cdf128b8e2601503694243ea89fef4e` |
| `ModmeeCharacterEditor-0.31.21.zip` | `f197bf17dcd0de3af202c95d06bd4aae7bca78d8473840c0be33b07e6e475f9a` |

**Build a compatible Studio pair.** Extract the [0.4.2 source ZIP](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.4.2) into a separate folder. In the dashboard, choose **Updates → Advanced → Choose folder**, select that folder and check for **VODKA 0.7.3**. After **Build** finishes, choose **Open builds** and copy the full path of the completed build folder containing `vodka.exe`. Open PowerShell in the current Vice Visor checkout to run setup. Keep the completed build and its `test-engine.txt` together. The example assumes Downloads contains the two archives. If a story save already contains a swapped character, append `-SaveSource 'D:\Backups\before-swap\saves'` to the setup command using your own earlier backup.

```powershell
$build = (Read-Host 'Path to the completed build').Trim('"')
.\scripts\New-ViceLifeStudio.ps1 -ArchiveDirectory "$HOME\Downloads" -BuildDirectory $build
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-studio | Out-String
```

Setup takes the executable, story plugin and shaders from the selected build. It looks for verified dependencies in the existing preview, otherwise in the private runtime or stock installation. Use `-RuntimeDirectory` to specify the folder that contains your runtime DLLs, bindings and `mods\ViceHook.dll`.

**Using an installed development preview.** If your preview already has the matching 0.7.3 replacement shaders, you can use the original [0.4.2 runner and plugin](https://github.com/jthmz/Vice-Visor/releases/tag/vice-visor-v0.4.2). Keep the two files in a separate folder. Setup checks both hashes. Run these commands in the current checkout.

```powershell
$pair = (Read-Host 'Folder containing the original 0.4.2 runner and plugin').Trim('"')
.\scripts\New-ViceLifeStudio.ps1 -ArchiveDirectory "$HOME\Downloads" -RunnerPath (Join-Path $pair vodka.exe) -PluginPath (Join-Path $pair ViceVisor.asi)
& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-studio | Out-String
```

[Setup](../scripts/New-ViceLifeStudio.ps1) creates a dated backup of current regular saves and settings, then seeds a new folder at `%LOCALAPPDATA%\ViceVisor\studio`. Existing destinations are refused. The play button checks the local pair, the hook, the original VISE configuration and the isolated data tree. Unexpected mods or redirected data directories block launch. The dashboard never silently switches a broken Studio to your main saves.

Open **Vice Visor → Start Vice Life**. **Continue Vice Life** appears after the first successful Life save. The data folder shown by `--check-studio` should end in `ViceVisor\studio\data`. Use regular Story mode to return to the main profile. Keep the Studio folder if you want to return later. No saves are synchronized in either direction.

## Credits

- [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor/tree/v0.31.21) by Modmee, GPL-3.0-or-later. The author credits KLVS and Z-ROX for research and data. Setup keeps the license and attribution files in `licenses\Modmee`.
- [VISE](https://github.com/letilav0/VISE/tree/v0.5.2) by letilav0 and contributors, MIT. Its license stays in `licenses\VISE.txt`.
- [Mandy Love](https://github.com/UnrisenWeaver/mandy-love-vodka) by DeathWeaver builds on [Protagonist Swap](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory. It stays in its own installation.
- [Vice Visor project credits](../README.md#credits) cover the base runner, plugin SDK and original contributors. The launch art, resident and housing UI are part of Vice Visor. The third-party mods, save files and game assets remain outside this repository.
