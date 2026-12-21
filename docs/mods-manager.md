# Vice Visor Mods

Open **Vice Visor → Mods Manager**. Choose **Characters** for Mandy Love or **Outfit gallery** to browse Mandy, Lucia and Jason without changing outfits. **Backups** and **Mods folder** open the corresponding folders on this PC.

**Which screen do you see?** If you see nine outfit slots and **Install Mandy Love**, follow [Play as Mandy](#play-as-mandy). If the manager says the full clothes editor is active in Play, keep those files together and leave Mandy out of that folder. The [Lucia / Mandy switch](#switch-between-lucia-and-mandy) is available on compatible setups in dashboard **1.2.4**.

![Mods Manager showing Characters, Outfit gallery, Backups and Mods folder](art/vice-visor-library.png)

## Getting the manager

Use [Windows setup](install.md) from the [latest release ZIP](https://github.com/jthmz/Vice-Visor/releases/latest). Normal setup puts one Vice Visor shortcut on your desktop. Upgrades back up the original unmodified Mods shortcut. Your game files, saves and character settings stay in place.

**Upgrading from 0.3.1?** That version includes in-game controls. To add the manager, extract the [latest release ZIP](https://github.com/jthmz/Vice-Visor/releases/latest) and open PowerShell in the folder containing `Install Vice Visor.cmd`. Use `.\scripts\Install-ViceVisorShortcut.ps1` for the complete dashboard. For an older launcher, the following optional command adds just the manager and its separate shortcut. It also works with the [separate private runtime](desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds).

```powershell
.\scripts\Install-ViceVisorShortcut.ps1 -ModsOnly
```

## Switch between Lucia and Mandy

**Launcher 1.2.4 and later.** For the new outfit default, open your main **Vice Visor** shortcut. If it shows an earlier version than 1.2.5, let the [signed launcher update](desktop-updates.md#dashboard-updates) finish, then reopen the shortcut with VODKA closed. The switch needs an existing [private Play installation](desktop-updates.md#keep-vice-visor-separate-from-americas-launcher-rebuilds) with the registered regular [clothes editor](vice-life-wardrobe.md). A separate Studio or Vice Life installation alone does not enable it.

[![The launcher with Lucia selected, Regular saves highlighted and Mandy available on the right. Open the Mandy example.](art/play-lucia.png)](art/play-mandy.png)

**Lucia uses your regular saves.** [See the switch with Mandy selected](art/play-mandy.png) to compare the separate-save label. These screenshots show the launcher. Opening them leaves your game unchanged.

1. Save once in regular Play and close VODKA. Choose **Switch character** below **Play Vice Visor**, or **Mods Manager → Characters**. If you also see **Local preview**, the shorter button reads **Character**.
2. Select **Lucia** or **Mandy**. With the switch focused, **Left** picks Lucia and **Right** picks Mandy. **Space** or **Enter** toggles the selection. The change starts immediately.
3. The first time you select Mandy, wait for the backup and setup to finish. Vice Visor uses a verified copy of [DeathWeaver’s Mandy Love](https://github.com/UnrisenWeaver/mandy-love-vodka) from Americas Launcher if available. Otherwise it downloads and verifies the native plugin. This code runs on your PC when you play as Mandy.
4. Choose **Close Mods**. Check the name and save type above **Play Vice Visor**, then press Play. Load a scene where you control Lucia to see the change. Jason stays Jason.

| Story selection | Saves and settings | Clothes |
| --- | --- | --- |
| **Lucia** | Your regular progress | **F10 → Life → Change clothes** or **F5** |
| **Mandy** | A one-time copy of your regular saves and settings, then her own progress | **F10 → Player → Mandy’s outfit** or the [fitting room](vice-life.md#see-your-outfit-in-the-world) |

**Seeing floating clothes or a missing face?** While controlling Mandy, go to **F10 → Player → Mandy’s outfit**. Choose a different preset and confirm. Wait until she is visible, then select your original outfit again. Check the result before saving. In our VODKA 0.7.6 test, changing 01 to 02 and back to 01 restored the missing body. Switching just the wardrobe setting during play left the incomplete look on screen.

**Want to ride as Mandy?** With Vice Visor 0.4.4 and dashboard 1.2.6, choose Mandy and start Play. Open [**F10 → Spawn → E-Moto**](e-moto.md#ride-in-regular-play-or-mandy-mode) for the same four built-in bikes as regular Play. Save a fit in each story if you want different rims or paint.

### Change clothes in Mandy mode

**Windows development branch, after 0.4.4.** Use a matching runner and plugin in a backed-up offline story. Stand on foot as the person you want to dress. Story autosaves can keep changes. Use **Restore starting outfit** before switching characters, changing Mandy presets, loading or saving.

| Who you’re playing | Where to start in F10 | Quick choices | More store items |
| --- | --- | ---: | ---: |
| Mandy | **Player → Mandy wears → Own + game gear**, then **Player → Mandy store clothes** | 304 | 1,551 |
| Jason | **Player → Jason’s clothes** or **Life → Change clothes** | 96 | 2,000 |

**Shortcut from Life → Change clothes** in the Mandy profile

| Action | Keyboard | Xbox | PlayStation controller on PC |
| --- | --- | --- | --- |
| Browse Mandy’s wardrobe | F | Y | Triangle |
| Browse Jason’s wardrobe | Enter | A | Cross |
| Review Mandy’s **Own + game gear** setting | V | RT | R2 |

The gear shortcut opens **Player → Mandy wears** with **Own + game gear** highlighted. Confirm separately to allow store clothes, shops and barber, or cancel to leave the setting alone. Return to Life or use **Mandy store clothes** on Player. Changing gear mode can affect your next autosave.

These counts include colors. Fit can vary across character models. Mandy’s nine presets remain under **Mandy’s outfit**. Jason has 36 named combinations. Inside either wardrobe, two presses of **Up** from the first row take you to the other wardrobe shortcut. Browsing leaves the active character in place.

1. For a quick look, press **Up** once from the first row to reach **Random outfit**. Use **Left / Right** to reroll all three pieces. For individual choices, change **Tops**, **Bottoms** and **Shoes**, then use **Wear my mix**.
2. To browse the larger collection, press **Up** three times from the first row for **More store items**. Choose category, item and color. **RT / R2 / V** skips ten products on **Item**. Search in Find for a product or color, for example `Mandy chug pink`. Selecting a result opens that exact color.
   The test build also searches the 400 quick picks by product and color, plus Jason’s 36 named outfits. Try `Mandy 777 crop neon orange`, `Jason quick white crew tee` or `Jason midnight mile`. Select the result to review it before applying.
3. **Add to outfit** changes one part of the preview. On **Top**, **Bottoms** or **Shoes**, **Left / Right** rolls just that part. Press **F / Y / Triangle** on one of those three rows to keep it through **Random outfit**. Press again to unlock it. These locks last for the session and are separate for each character. Manual edits and recalling a saved look can still change a locked piece. Hats, eyewear, chains and watches are worn separately.
4. On **Wear this piece**, **Wear outfit** or a quick set, **F / Y / Triangle** checks a copy. This checks whether the game accepts the items. You still need to inspect the fit. **Enter / A / Cross** wears the choice. Quick single pieces apply immediately on confirmation.
5. To save a set, press **V / RT / R2** on **Wear outfit**, a named quick outfit, **Wear my mix** or a quick **Random outfit**. Choose an empty slot, then confirm. On a filled slot, **Enter / A / Cross** recalls a preview and **F / Y / Triangle** reviews a replacement. Confirm separately to replace it.

Each character has six quick slots in `ram-assist/vice-outfits.txt` and six store slots in `ram-assist/vice-store-outfits.txt`. These files keep tops, bottoms and shoes. They don’t store faces, accessories or story progress.

If the camera moves on its own and black bars appear, close F10, nudge the right stick or mouse, then retry in free roam. The full character editor stays in the Lucia profile.

**Since dashboard 1.2.5.** New separate Mandy profiles start with her own complete preset, with the in-game shops and wardrobe option off. Some story saves supply only clothes. On a fresh copy of the same saves, this setting restored the portrait, face and body on the first switch. Existing profiles, Lucia’s editor and Americas Launcher settings stay as configured.

Switching back resumes the selected story. Later saves never merge. The dashboard reads RAM Assist and changes Dual GPU for the selected profile. Studio, dedicated Vice Life and any separate Americas Launcher installation keep their own setup. If **Americas Launcher settings** appears, it manages an existing swap in that other installation.

**Need to get back to Lucia?** Use the dashboard switch. The in-game **Play Lucia as** row only edits the active mod’s settings. If you turned Mandy off there, select **Lucia**, then **Mandy** in the dashboard to resume her separate copy. No repeat setup is needed for a healthy copy.

**Can’t switch?** Close the game and choose **Refresh**. Check the explanation under the switch. Play verifies the supported offline game build (1.0.2.1) again before starting Mandy. If the private Mandy files fail verification, leave them in place and select Lucia to return to a verified regular installation. Preserve `%LOCALAPPDATA%\ViceVisor\mandy-play\data\7952987A` before troubleshooting. It contains Mandy’s saves and settings.

## Hide or remove Mandy

- **Hide mods** in the dashboard hides the shortcut. **Show mods** restores it.
- **Hide character mod** in Mods Manager hides the character page and Mandy album while leaving the Lucia and Jason albums, backups and folder available. **Show character mod** restores them.
- **Americas Launcher mod…** appears when your regular Play uses a private runtime and the separate Americas Launcher folder already contains Mandy. Choose this button to review that copy. When restoring Lucia, start VODKA from Americas Launcher so the game reads the settings you changed. **Done** returns to the manager without starting a game.
- Hiding shortcuts leaves your saves and the selected character unchanged. From 1.2.4 onward, either hide option also hides **Switch character**. To restore it, choose **Show mods**, then **Show character mod** in the manager if needed.
- To remove a recognized standalone swap, first show the character page and disable the swap. Restore your usual character in the game before saving. Close the game, choose **Uninstall…** and review the confirmation for the selected runtime. [Check your backups](#backups-and-troubleshooting) if you saved an outfit while the swap was active. Selecting Lucia on the new switch leaves the private Mandy profile available.

Launcher 1.2.3 opens the separate manager installed by [Windows setup](#getting-the-manager). From 1.2.4 onward, the manager opens inside the launcher and updates with it. An old standalone shortcut can still open the earlier manager.

## Play as Mandy

Use this path on a setup **without the full clothes editor**. This installation uses the selected runtime’s story saves. Back them up first.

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

## Mandy's F10 gallery

In the ride test build, open **F10 → Player → Mandy's outfit** and browse with Left and Right. The photo follows the highlighted number. Press **A / Cross / Enter** to wear it or **B / Circle / Esc** to cancel. The fitting room also shows a photo beside its list. **ON** is the current mod setting. **SAVED** is a different look kept for your resident.

| Player filter | Included looks |
| --- | --- |
| **Streetwear** | 01 knotted tank and denim · 07 grey cami and cutoffs · 09 orange tie-front tee and white shorts |
| **Activewear** | 03 ribbed tank and running shorts · 04 clay tee and bike shorts · 06 blue hoodie set |
| **Beachwear** | 02 leopard bikini · 05 red wrap and shorts · 08 pink top and shorts |

These filters share the original nine slots. If a collection is locked, select **Mandy** and choose **Fixed outfit** or **Own + game gear** under [**Mandy wears**](spawn.md#helmets-with-mandy). F10 uses the included gameplay shots. Your personal gallery imports stay in the desktop app.

### More outfits

For in-game clothing shops, use **Own + game gear**. For Lucia's story outfits on Mandy, choose **Lucia's wardrobe**. Check her appearance, save to a spare slot and reload it once.

Alter's separate [MandyLove++ 0.1.3 wardrobe](https://github.com/ALter-114514/MandyLovePlusPlus/tree/v0.1.3#use) lists 300 outfits, including [a cocktail dress](https://github.com/ALter-114514/MandyLovePlusPlus/blob/v0.1.3/src/roster.rs) and [biker jackets with jeans](https://github.com/ALter-114514/MandyLovePlusPlus/blob/v0.1.3/src/special_roster.inc). It needs its own VISE and Luau setup. Both character mods use the same settings filename and control the same protagonist. Keep them in separate installations. Vice Visor has not verified that wardrobe on the ride build.

## Beachwear

![Beachwear with three pixel-art fabric swatches](art/vice-visor-beachwear.png)

Open **Mods Manager → Characters → Mandy → Beachwear**. The numbers match the gallery. A saved photo replaces the fabric swatch on your PC. Select a look and choose **Save changes** with VODKA closed.

| Outfit | Look |
| --- | --- |
| **02** | Leopard-print bikini with pink trim |
| **05** | Red wrap halter, white cutoffs and sunglasses |
| **08** | Pink bikini top, white shorts and sunglasses |

These are three of the nine outfits in the supported Mandy Love build. **All 9** takes you back to the full collection. Clothing from a save can appear when you first load. If that happens, try another number and switch back before taking a photo.

Vice Visor 0.4.0 also includes **F10 → Player → Beachwear**. Choose **Mandy** and **Her own outfit** first if Lucia’s clothes are taking priority. In the ride test build, choose **Fixed outfit** or [**Own + game gear**](spawn.md#helmets-with-mandy). Press **A / Enter**, browse with left and right, then confirm or cancel with **B / Esc**. Only confirmation writes the outfit number. Older runners can select the same numbers under **Mandy's outfit**.

## Updates, repair and removal

These controls apply to the standalone plugin in the selected runtime. They do not remove a separate Story profile.

- **Update** moves a recognized older build to the version checked into the manager’s catalog. It stays disabled on the current build. Updates preserve the INI. New upstream files need a reviewed catalog change.
- **Repair** downloads the pinned plugin again and keeps the current settings. It can restore a missing plugin beside recognized Mandy settings or create missing settings for the verified plugin. An unknown binary or conflicting mod stops the operation for review.
- **Uninstall** first helps you turn Mandy off. **Leave the plugin installed for the recovery step.** Start the game as Lucia, save in a new slot, reload, play once as Lucia and once as Jason, save again and quit. Then reopen the manager, select **Uninstall** and confirm you completed those steps. The manager backs up and removes the plugin and settings. The log and gallery remain. See [the author’s removal instructions](https://github.com/UnrisenWeaver/mandy-love-vodka#removing-the-mod).

## Backups and troubleshooting

Installing or changing the standalone plugin takes a fresh backup under `%LOCALAPPDATA%\ViceVisor\backups\Mandy`. **Backups** opens the folder. The manager copies the current `%LOCALAPPDATA%\larp\data\7952987A\saves` tree and existing Mandy plugin and INI into a dated folder. It verifies every copied file before making a change. The 1.2.4 switch backs up saves and settings when first preparing Mandy. Returning to an existing profile resumes its own data. F10 edits and the [standalone PowerShell installer](spawn.md#play-as-mandy-in-place-of-lucia) do not make these backups.

- If a backup fails, close any program holding a save open, check free space and try again. A folder ending in `.partial` is incomplete.
- To recover a previous save, first close the game and make another copy of the current saves. Open the dated backup from before the change. Copy the needed slot files from its `saves` folder to the corresponding location under the active `saves` folder, keeping the directory structure. Preserve your current copy until you have loaded the recovered slot successfully.
- Check **Mods folder** if the manager sees the wrong files. It follows the desktop launcher’s private-runtime marker and checks for conflicting copies in `LARP_MODS_DIR`. Native mods must be enabled. Avoid junctions and symbolic links in these folders.
- The manager checks the game executable’s header against the mod’s Xbox build identifiers. If you see **Review setup**, read the message and check the selected game in Americas Launcher.
- A download or SHA-256 failure leaves your existing setup in place. The manager accepts only [the pinned Mandy Love revision](https://github.com/UnrisenWeaver/mandy-love-vodka/tree/e72b195ef71d8f527fcd70b20117cdd44d3de22b) with SHA-256 `3A9ED87FAF2335F580DACA17C58D6E64F51EA125722999C5A770AB65E7981FE3`. The mod itself is downloaded separately.

For a read-only status report in PowerShell, use the command for your dashboard.

| Version | Command |
| --- | --- |
| **1.2.3** with the standalone manager | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Mods.exe" --check \| Out-String` |
| **1.2.4 or later** with the built-in manager | `& "$env:LOCALAPPDATA\ViceVisor\ViceVisor-Launch.exe" --check-mods \| Out-String` |

On a registered wardrobe setup the built-in manager reports the selected Play character and whether you can switch. To run the offline manager tests from this source tree, use `.\scripts\Test-ViceVisorMods.ps1`.
