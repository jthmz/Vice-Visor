# Vice Visor Mods

Open **Vice Visor → Mods Manager**. Choose **Characters** for Mandy Love or **Outfit gallery** to browse Mandy, Lucia and Jason without changing outfits. **Backups** and **Mods folder** open the corresponding folders on this PC.

![Mods Manager showing Characters, Outfit gallery, Backups and Mods folder](art/vice-visor-library.png)

## Getting the manager

Use [Windows setup](install.md) from the [latest release ZIP](https://github.com/jthmz/Vice-Visor/releases/latest). Normal setup puts one Vice Visor shortcut on your desktop. Upgrades back up the original unmodified Mods shortcut. Your game files, saves and character settings stay in place.

**Upgrading from 0.3.1?** That version includes in-game controls. To add the manager, extract the [latest release ZIP](https://github.com/jthmz/Vice-Visor/releases/latest) and open PowerShell in the folder containing `Install Vice Visor.cmd`. Use `.\scripts\Install-ViceVisorShortcut.ps1` for the complete dashboard. For an older launcher, the following optional command adds just the manager and its separate shortcut. It also works with the [separate private runtime](desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds).

```powershell
.\scripts\Install-ViceVisorShortcut.ps1 -ModsOnly
```

## Hide or remove Mandy

- **Hide mods** in the dashboard hides the shortcut. **Show mods** restores it.
- **Hide character mod** in Mods Manager hides the character page and Mandy album while leaving the Lucia and Jason albums, backups and folder available. **Show character mod** restores them.
- **Americas Launcher mod…** appears when your regular Play uses a private runtime and the separate Americas Launcher folder already contains Mandy. Choose this button to review that copy. When restoring Lucia, start VODKA from Americas Launcher so the game reads the settings you changed. **Done** returns to the manager without starting a game.
- Neither switch changes a save, disables an active swap or uninstalls a file. To remove a recognized installation, first show the character page and disable the swap. Restore your usual character in the game before saving. Close the game, choose **Uninstall…** and review the confirmation for the selected runtime. [Check your backups](#backups-and-troubleshooting) if you saved an outfit while the swap was active.

The separate manager ships with setup. If you only updated the dashboard and the character switch is missing, [install the updated manager](#getting-the-manager).

## Play as Mandy

![Vice Visor Mods with the install button, nine outfit slots and backup status](art/vice-visor-mods.png)

1. Close VODKA. Open **Vice Visor → Mods Manager → Characters**. Check that it shows Xbox **1.0.2.1**. **Mods folder** shows where the plugin will go.
2. Select **Mandy**. Choose one of nine outfits or use **Shuffle**. You can keep the default settings to get started.
3. Select **Install Mandy Love** once. The manager checks the download, backs up any existing saves, then puts the plugin and its settings in the selected runtime. Opening the manager alone downloads nothing.
4. When you see **Installed** and **Enabled**, choose **Play Vice Visor**. Load story mode, save in a **new slot**, then load that new save once. This lets the wardrobe pick up the character change while preserving your old slot.

Already installed? The manager reads your current choices. Use **Save changes** after editing. **Installed** means the plugin file is present. **Enabled** means your settings select Mandy. These indicators describe the files on disk. You can confirm the appearance in-game.

[Mandy Love by DeathWeaver](https://github.com/UnrisenWeaver/mandy-love-vodka) is a separate native plugin based on [Sweet-Victory’s Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod). It runs code on your PC when the game launches. Use it only with the supported offline build. Avoid other character replacements, including The Vicky Mod, full Protagonist Swap and Menyoo Wear’s appearance mode.

## Try looks and build a gallery

![The installed state with Mandy enabled and Outfit 07 selected](art/vice-visor-mandy.png)

| Control | What happens |
| --- | --- |
| **Mandy / Lucia** | Mandy takes Lucia’s role in the story. Choosing Lucia switches the mod off, keeping the files ready for later. |
| **01–09** | Pick an outfit. The file counts from zero, so Outfit 07 corresponds to `lucia_look = 6`. Selecting a number chooses Mandy’s clothes. |
| **All 9 / Beachwear** | Show all outfits or just the three beach looks. Switching filters leaves your choice alone. |
| **Shuffle** | Pick another look from the current filter. Use it as often as you like before saving. |
| **Shops & barber** | Allow the wardrobe, shops and barber to dress Mandy. Switch it off to stick with one look. |
| **Lucia’s clothes** | Use Lucia’s story and saved clothing on Mandy when shops and wardrobe are enabled. |
| **Swap story roles** | Let Lucia appear in Mandy’s usual scenes to avoid seeing two Mandys. |
| **Gallery / View photo** | Browse three albums. Each has nine numbered photo slots. Select a photo to see a larger preview. |

![The numbered outfit gallery with a full-frame preview area](art/vice-visor-gallery.png)

### Three photo albums

**Mandy** opens with nine **Included** reference shots from Joe Martin’s gameplay session using [DeathWeaver’s Mandy Love](https://github.com/UnrisenWeaver/mandy-love-vodka), based on [Sweet-Victory’s Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod). You can browse them offline before installing the mod. **View full size** shows the original gameplay frame, including the HUD. Your saved screenshots take priority over these examples.

**Lucia** and **Jason** each start with nine empty slots for your own screenshots. Pick any number to organize an outfit you like. Browsing, adding and removing photos leaves the character, outfit and game save alone.

1. In the game, find good light and face the camera. For Mandy, select the matching number in **F10 → Player → Mandy’s outfit**, close F10 and wait for the clothes to change.
2. Since 0.4.0, use the game's **Photo Mode** shutter. In **Mods Manager → Outfit gallery**, select the character and slot. **Choose file** opens the Photo Mode directory when it's present. For an older build, hide F9, press **Win + Shift + S**, frame the outfit and choose **Paste**.
3. Check the preview. Choose **Save photo** or **Replace photo** to keep it, or **Esc** to cancel. **Remove copy** restores Mandy’s included photo or empties the selected Lucia or Jason slot. Your original screenshot stays intact.

The manager reads the clipboard only when you choose **Paste**. Your copies stay in separate `Mandy`, `Lucia` and `Jason` folders under `%LOCALAPPDATA%\ViceVisor\gallery`. No photos are uploaded.

<a id="photo-mode-in-the-source-preview"></a>

### Photo Mode

Press **Win + R**, paste `%LOCALAPPDATA%\ViceVisor\Photos` and press **Enter**. Each successful shot creates a new date-stamped PNG at the game's scene resolution. The runner reads the game scene directly. Separate menu layers and desktop windows are excluded. Anything drawn into the scene itself can appear. HDR scenes are converted to SDR for the PNG. There is no Xbox upload or capture library.

This needs the updated runner. A launcher update alone cannot change an older runner's screenshot support. If you still see **Screenshot not saved**, look for **Photo Mode** in the run log. Wait for the scene to finish loading and try again. A failed save leaves existing photos in place.

While VODKA is open, use the in-game menu for changes. Close the game and click **Refresh** to reload settings in the manager. A stale selection cannot overwrite changes made through F10.

## Beachwear

![Beachwear with three pixel-art fabric swatches](art/vice-visor-beachwear.png)

Open **Mods Manager → Characters → Mandy → Beachwear**. The numbers match the gallery. A saved photo replaces the fabric swatch on your PC. Select a look and choose **Save changes** with VODKA closed.

| Outfit | Look |
| --- | --- |
| **02** | Leopard-print bikini with pink trim |
| **05** | Red wrap halter, white cutoffs and sunglasses |
| **08** | Pink bikini top, white shorts and sunglasses |

These are three of the nine outfits in the supported Mandy Love build. **All 9** takes you back to the full collection. Clothing from a save can appear when you first load. If that happens, try another number and switch back before taking a photo.

Vice Visor 0.4.0 also includes **F10 → Player → Beachwear**. Choose **Mandy** and **Her own outfit** first if Lucia’s clothes are taking priority. Press **A / Enter**, browse with left and right, then confirm or cancel with **B / Esc**. Only confirmation writes the outfit number. Older runners can select the same numbers under **Mandy's outfit**.

## Updates, repair and removal

- **Update** moves a recognized older build to the version checked into the manager’s catalog. It stays disabled on the current build. Updates preserve the INI. New upstream files need a reviewed catalog change.
- **Repair** downloads the pinned plugin again and keeps the current settings. It can restore a missing plugin beside recognized Mandy settings or create missing settings for the verified plugin. An unknown binary or conflicting mod stops the operation for review.
- **Uninstall** first helps you turn Mandy off. **Leave the plugin installed for the recovery step.** Start the game as Lucia, save in a new slot, reload, play once as Lucia and once as Jason, save again and quit. Then reopen the manager, select **Uninstall** and confirm you completed those steps. The manager backs up and removes the plugin and settings. The log and gallery remain. See [the author’s removal instructions](https://github.com/UnrisenWeaver/mandy-love-vodka#removing-the-mod).

## Backups and troubleshooting

Each manager change takes a fresh backup under `%LOCALAPPDATA%\ViceVisor\backups\Mandy`. **Backups** opens the folder. The manager copies the current `%LOCALAPPDATA%\larp\data\7952987A\saves` tree and existing Mandy plugin and INI into a dated folder. It verifies every copied file before making a change. A new profile can have no saves yet. F10 edits and the [standalone PowerShell installer](spawn.md#play-as-mandy-in-place-of-lucia) do not make these backups.

- If a backup fails, close any program holding a save open, check free space and try again. A folder ending in `.partial` is incomplete.
- To recover a previous save, first close the game and make another copy of the current saves. Open the dated backup from before the change. Copy the needed slot files from its `saves` folder to the corresponding location under the active `saves` folder, keeping the directory structure. Preserve your current copy until you have loaded the recovered slot successfully.
- Check **Mods folder** if the manager sees the wrong files. It follows the desktop launcher’s private-runtime marker and checks for conflicting copies in `LARP_MODS_DIR`. Native mods must be enabled. Avoid junctions and symbolic links in these folders.
- The manager checks the game executable’s header against the mod’s Xbox build identifiers. If you see **Review setup**, read the message and check the selected game in Americas Launcher.
- A download or SHA-256 failure leaves your existing setup in place. The manager accepts only [the pinned Mandy Love revision](https://github.com/UnrisenWeaver/mandy-love-vodka/tree/e72b195ef71d8f527fcd70b20117cdd44d3de22b) with SHA-256 `3A9ED87FAF2335F580DACA17C58D6E64F51EA125722999C5A770AB65E7981FE3`. The mod itself is downloaded separately.

For a read-only status report, run `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Mods.exe" --check | Out-String` in PowerShell. To run the offline manager checks from this source tree, use `.\scripts\Test-ViceVisorMods.ps1`.
