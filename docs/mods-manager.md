# Vice Visor Mods

The **Vice Visor Mods** desktop shortcut opens a Windows companion for offline play. Its first supported mod is **Mandy Love**, which puts Mandy in Lucia’s role. Jason and the original voice performances stay the same. The [desktop dashboard](desktop-updates.md#the-desktop-dashboard) also has a **Mods Manager** button.

## Getting the manager

Use [Windows setup](install.md) from a source package that includes `launcher\desktop\mods`. Setup installs the manager and both shortcuts. Your game files, saves and character settings stay in place.

Already using Vice Visor? Version 0.3.1 includes the in-game controls. To add the manager, extract the [current source ZIP](https://github.com/jthmz/Vice-Visor/archive/refs/heads/main.zip) and open PowerShell in the folder containing `Install Vice Visor.cmd`. The following command only adds the manager and its shortcut. It also works with the [separate private runtime](desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds).

```powershell
.\scripts\Install-ViceVisorShortcut.ps1 -ModsOnly
```

## Play as Mandy

![Vice Visor Mods with the install button, nine outfit slots and backup status](art/vice-visor-mods.png)

1. Close VODKA. Open **Vice Visor Mods**. Check that it shows Xbox **1.0.2.1**. **Mods folder** shows where the plugin will go.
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
| **Shuffle** | Pick a different number. Use it as often as you like before saving. |
| **Shops & barber** | Allow the wardrobe, shops and barber to dress Mandy. Switch it off to stick with one look. |
| **Lucia’s clothes** | Use Lucia’s story and saved clothing on Mandy when shops and wardrobe are enabled. |
| **Swap story roles** | Let Lucia appear in Mandy’s usual scenes to avoid seeing two Mandys. |
| **Gallery / Add photo** | See all nine slots. Choose a JPG or PNG, or paste a copied screenshot. Check the full frame before saving. |

![The numbered outfit gallery with a full-frame preview area](art/vice-visor-gallery.png)

The mod supplies nine numbered looks without matching previews. For a consistent set, pick a well-lit spot, stand still and keep the same camera angle. In **F10 → Player → Mandy's outfit**, choose a number. Close F10 and wait for the clothes to change. Hide F9, take a screenshot and open **Gallery**. Check that the photo matches the selected slot, use **Paste** or choose a file, then confirm **Save photo** or **Replace photo**. Browsing the gallery leaves the active look alone.

The manager reads the clipboard only when you choose **Paste**. Each slot has its own local copy in `%LOCALAPPDATA%\ViceVisor\gallery\Mandy`. Removing a copy leaves your original intact. No photos are uploaded.

While VODKA is open, use the in-game menu for changes. Close the game and click **Refresh** to reload settings in the manager. A stale selection cannot overwrite changes made through F10.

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
