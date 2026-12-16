# Vice Life wardrobe

This is an optional local build of [Modmee Character Editor 0.31.21](https://github.com/Modmee/modmee-character-editor/tree/v0.31.21) for offline play. It includes a shortcut to Clothes, a loading fix and changes to **whole-character Surprise me**. Manual choices, single-page rolls and saved outfits still use Modmee's original fitting logic.

## Open the wardrobe

When the **Play Vice Visor** card shows the wardrobe shortcut, choose **F10 → Life → Change clothes**. It's the first row, even before you've created a resident. **Enter**, **A** or **Cross** opens Clothes directly. The request carries no outfit or character data. Older editor builds show [instructions for opening Clothes manually](vice-life.md#change-clothes). **F5** and **RB or R1 followed by D-pad Right** open the full editor from gameplay.

**Regular Play uses your usual saves.** Back them up and try changes in a new slot. Keep Mandy Love inactive in this installation. The separate **Studio** button uses its own saves, editor settings and outfit collection. First-time Studio setup still opens the creator.

**Seeing Mandy above the Play button?** In the [launcher from 1.2.4 onward](mods-manager.md#switch-between-lucia-and-mandy), close VODKA and choose **Switch character → Lucia → Close Mods**. Check for **Lucia · Regular saves** before starting Play. Mandy keeps her separate progress.

The regular wardrobe is an opt-in local setup. The launcher checks the editor files at startup, excludes extra native plugins and keeps the signed game update check on the regular runner. A regular game update covers the runner and Vice Visor plugin. The optional third-party editor files remain local.

### If Lucia appears without a face

After switching to Lucia, stand on foot in free play and let the character finish loading. A wardrobe-enabled session can restore missing body pieces. The bike-only test profile has no editor and cannot perform that repair.

**When Lucia is beside you** · In a December 15 test we could see her clothes and mouth while Jason was the active character. The game reported a visible actor, but the four main body pieces were missing. The earlier check only covered the character you controlled. An absent face by itself doesn't tell us whether the story save is damaged.

The experimental companion check waits for a single stable Lucia in free roam. It compares her clothes and appearance for at least 1.5 seconds. If all four body parts are absent, it requests the native meshes and checks the loaded wardrobe against the expected result. A character switch, an outfit change, a save in progress or conflicting layers can cancel the attempt. The check leaves your saved editor looks alone. The game can still autosave a live change. Verify the result before saving over a good slot.

On December 14 we saw the same four empty slots on a switch and a fresh load. The face, head, upper and lower body were missing even though the outfit had 44 or 50 pieces. Both times the previous editor waited about 2.07 seconds to request the repair. Its live check passed. That check alone says nothing about what your next save will load.

The wardrobe checks Lucia in free roam as soon as her story model and street outfit are ready. Two readings at least 100 ms apart must match on the same character. A missing face alone, an incomplete read, a different look or a new outfit request cannot trigger the faster path. Ambiguous cases keep the regular delayed check. The existing live outfit repair leaves the stored appearance alone.

On December 15 the same four slots were empty in both the 50-piece live outfit and the 45-piece stored appearance in repeated bike-lab loads. The log showed the replacement outfit applied about 0.35 seconds after the free-roam capture and confirmed all four parts at the next check. That explains why the symptom can return on reload. We haven't identified how those slots became empty. Avoid saving over the only copy of your story while investigating.

For a repeatable test, reload a copied save, then switch away and back. In `plugins/modmee.log` compare `startup capture`, `vice arrival` and `verified on played body`. Check the face on screen too. A stored count of zero can mean the read was unavailable. Keep the original save intact until a fresh load works.

Once her face is visible, hold **Menu** or **Options** for a second, release it, then use **RB** or **R1** to reach **Life → Change clothes**. Browse with the D-pad. Select a piece to wear it, or choose **Surprise me** inside Clothes for an outfit. Wait for the preview to settle, then close with **B** or **Circle**. Check the look in the street before saving. If her body is still missing, keep your previous save and avoid overwriting it. A successful repair in one session does not guarantee that an older save will load correctly without the editor.

The panel highlights your current tab in mint. The three segments on the preview card represent creating the preview, fitting clothes and finishing the look. The card reflects actual progress, so a second clothing request can bring it back to fitting.

**Why the editor could take 20 seconds.** When Jason had his original appearance, the loading screen could wait for an alternate look that was never going to arrive. That wait could follow you back to Lucia. The preview now checks who is loading and whether Jason actually has a look pending. It still waits for genuine clothing requests and hidden models. You can close with **B** or **Esc** if a preview stalls.

## Go straight to a 3D feature and save a look (separate wardrobe)

These controls need the **matching local runner and wardrobe core**. Vice Visor has included the runner changes since 0.4.1. The wardrobe core needs a separate build and verification in your own setup. They apply to the editor on Windows, including a connected PlayStation controller.

1. In the Life character creator, highlight **3D appearance**. Press **Left/Right** to choose **Clothes**, **Face**, **Body**, **Hair**, **Makeup**, **Nails**, **Accessories**, **Surprise me**, **Outfits** or **Save look**. From **Clothes**, one press left goes straight to **Save look**.
2. Press **Enter**, **A** or **Cross** to open that page. Browsing leaves your appearance alone. The editor stays on your current character. If the section is unavailable, confirm again to close F10. If Clothes stays closed, press **F5** or hold **RB / R1** and tap **D-pad Right** from gameplay.
3. Use **Up/Down** to browse and **Left/Right** to adjust a slider or switch clothing categories. **Page Up/Down**, **LB/RB** or **L1/R1** switch pages. Click the right stick to cycle camera views. When a card says **Trying on**, confirm to wear it or move away to discard it.
4. Use the table below to keep a copy. The shortcut only moves the highlight. **Enter**, **A** or **Cross** on the save row creates a new entry.

| What you want to keep | Where to start | Keyboard | Xbox | PlayStation | Confirm on |
| --- | --- | --- | --- | --- | --- |
| Clothes and accessories for a compatible body | Clothes, Accessories or Outfits | Ctrl+S | X | Square | Save outfit |
| The full appearance, including face, hair and body | Other character pages, including Saved | Ctrl+S | X | Square | Save current character |

If you use a custom editor shortcut that includes **X** or **Square**, use the **Outfits** or **Saved** page directly. The editor leaves your custom button combination available. Finish or discard a temporary preview before saving.

**Full looks get a number first.** When the name field appears, the character is already saved. Type a name and press **Enter**, or press **Esc**, **B** or **Circle** to keep the number. The editor has up to 40 character slots per story character. **Outfits** uses a separate collection and labels entries from their clothing.

**Return to your resident.** Close the editor with **Esc**, **B** or **Circle**. The first press can clear a search or leave the name field. Open the menu again with **F10**, hold **Menu** on Xbox or hold **Options** on PlayStation. Your Life draft has its own **Begin life** or **Save changes** button. Saving a look and saving your resident are separate actions. Backing out of the draft does not undo changes already worn in the editor.

**Check the back before you wear it.** In the next local wardrobe build, click **L3** (left stick) or press **Ctrl+R** for the next angle. From the front, two taps show the back. Two more take you through the other side and back to the front. The garment stays selected and the camera keeps its zoom. After a free turn with the right stick or mouse, the first tap faces front again. **R3** still changes the body area. If your custom editor shortcut uses L3 or R, use the other input.

**Makeup and Nails** share one tab. Each shortcut opens its own category. With automatic framing on, Nails uses the same view as rings and bracelets. A pose can still hide the hands. Rotate the preview to check both sides. Available styles depend on the body and catalog. Makeup and nail designs made for Lucia may be missing or invisible on Jason.

## What changed

**Fitting room** lets the preview move naturally by default. The camera keeps its last aim for up to 0.45 seconds if the preview jumps vertically while changing clothes. A deliberate zoom, new view or different character gets fresh framing.

Choose **Hold still** for a short pose on Hair, Makeup, Nails, Tattoos, Clothes, Accessories or Outfits. If a sleeve or bracelet drifts away from an arm, select **Resume movement** before judging the fit. Opening the editor again starts in motion. Let the preview finish dressing before using Save outfit or Save character.

With the updated runner and editor together, the editor keeps controller and keyboard input away from gameplay until the story character is visible again. Release any buttons you held while leaving the editor before pressing them in the game. This includes **Y**, **Triangle** and your keyboard binding for entering a vehicle. If the editor stops responding, the runner releases the input hold after 1.5 seconds without a signal.

**Random outfit** in regular Play opens a temporary fitting on the Clothes page. On Lucia's usual body, the button favors dresses, skirts and shorts. The preview waits up to 18 seconds for the current character and catalog.

1. Wait for **Checking the fit** to change to **Keep this outfit**. The count covers the new clothes and shoes. It leaves existing accessories, hair and makeup out. A wardrobe kit only counts when its parts match. The editor checks twice, at least 0.3 seconds apart.
2. Look at the sleeves, shoes and face before pressing **A**, **Cross** or **Enter**. The game can report the right item IDs while a mesh is still invisible. The editor checks the pieces again when you press Keep. Undo can take you back.
3. To cancel, move off the row. If the clothes fail the checks for eight seconds the temporary fitting cancels itself. Once **Keep** appears you can take your time. Changing character or leaving the rack also cancels the preview.

**Waiting for Lucia** means the stock preview reported all four core body pieces missing. If that persists, leave the editor and check Lucia in the street. The preview never requests a body repair on the playable character. Regular Clothes and whole-character Surprise actions retain their own controls.

After **Surprise me**, the note at the bottom of F5 shows how many pieces matched. For example, **13/14 matched. Soft E-Girl is missing. Try again or Undo.** The note names the first missing design when the catalog provides a name. **Unconfirmed** means the editor ran out of time or could not confirm the result. A newer menu action keeps its own message.

- The game sometimes replaces one shop kit with several different item IDs. The preview now counts all the parts together. A partial kit still shows up as incomplete.
- Some jackets and tops want the same spot on the character. The randomizer checks the slots of known items first. It gives the main clothing priority, tries another item of the same kind, and skips an optional layer if no fit turns up. It keeps a main garment even if a better alternative is unavailable.
- A new face and its clothing can arrive separately. Lucia's preview gives the character's original outfit up to 2.25 seconds after model selection to finish loading before it sends new clothes. A second request arriving out of order could otherwise undo a fresh outfit.
- During a fitting, Lucia's unchanged F5 preview can defer a new background outfit request for up to 7.3 seconds. The camera, body updates and any request already loading keep running. Once two complete outfit readings agree, the background updater respects that exact preview, including its colors. A different item, character, model, edit or load releases it. The story character outside the editor and manual selections retain the normal handling.
- An early read can miss makeup that arrives a moment later. The editor checks the preview again half a second later. When two readings agree, it can try a second fit for up to three missing random choices, including nails and tattoos. If a first reading looks complete and a piece disappears, the later reading takes precedence. The original single Undo step stays in effect.
- A makeup retry could move an item to the end of the clothing list and knock out another layer. When the same character is still wearing the same pieces, the retry now restores the ordering of the new random layers. It checks that every ID and color in the outgoing request is still present. For example, a replacement T-shirt goes back under the selected sweatshirt. Sets with multiple parts move together only when each part has a single owner in the request.
- We also saw the editor flip between two incomplete looks several times a second. After a retry, it can now leave a dressed character alone when two identical readings show the correct head and clothing and only newly rolled accessories or cosmetics are missing. F5 still reports those misses. A manual edit releases the preview.
- The editor examines up to 32 candidates per replacement, using Modmee's existing list for the current body. It prefers simple pieces the game can identify directly.
- Five hairstyles disappeared on particular characters in testing. **Short Straight Ponytail**, **Shoulder Length Textured Bob**, **90s Beachy Waves**, **High Top Knot & Bangs** and **Braided Cornrows** remain eligible. If a newly rolled cut is missing on both checks, the editor can try a single-piece style that fits the body, hat and separate dye. A matching haircut ID with an incomplete kit stays put and the missing part still counts. The editor also prefers named nail designs over unnamed catalog entries such as Nails 3.
- If random makeup disappears on a female character, the retry checks designs that worked in the current session first. It can then try two makeup IDs that matched across several characters in earlier Studio tests. Both still have to fit this character, be in the available catalog and pass the usual exclusion checks. This does not change the first random selection or a design picked by hand.
- **Previous test results** are built into the randomizer. On female bodies it favors alternatives to nine catalog IDs associated with failures during VODKA 0.7.3 testing. Those include Silver French Tips, New Money and Colored Eastern Dragon. Some names cover two variants the logs could not distinguish. Either variant can still be chosen manually.
- **This session** adds a separate, temporary list. A random pick missing on two matching checks is remembered for that body type until the editor plugin is unloaded. The randomizer also respects Modmee's current list of skipped items. A retry favors up to eight previously confirmed options per category and body type, checked again against the current wardrobe. Manual choices remain available. When no alternative fits, a failed choice stays in the requested set for an honest final count. Only optional layers with known slot conflicts can be left out before sending a request.
- The extra pass stops if the preview changes, the editor closes, a try-on begins, or the wardrobe has been edited. The original Surprise action still replaces your look. Back up the preview profile first.

A match means the editor read the requested IDs back from the preview character. An item can still be hidden by another garment or fail to render. Unknown slots, a catalog still loading, an incompatible model or a slow preview can prevent a substitution. The extra checks stop at the earlier of **7.3 seconds after the wardrobe write** and **10 seconds after the button press**. The check can finish after the camera reappears. A retry needs more than 1.5 seconds left and waits for Lucia's separate outfit request to finish. The log records remaining misses and the reason the checks stopped under `vice wardrobe: ... unresolved`.

## What we saw in Studio

**Six live fittings on December 14, 2026.** We replayed five previously failing outfits in a test build, including the Tourist twice with a character switch in between. We supplied the starting choices and ran the ordinary whole-character checks. All six matched, with **79/79 final items** after substitutions and two skipped earring selections. The regular Studio build leaves the random choices to the editor.

| Initial combination | Final match | What changed |
| --- | ---: | --- |
| Black Basic Sweatshirt and Kitsch Illustration | 14/14 | The randomizer switched the shirt underneath and replaced missing makeup. Both sleeves showed. |
| 90s Beachy Waves, baseball cap and Black & Silver Snakeskin | 19/19 | A makeup retry kept the original hair, cap and nails. |
| High Top Knot & Bangs and Gold Tiger Print | 15/15 | The retry kept the hair and nails when replacing makeup. |
| Braided Cornrows | 13/13 | The original style loaded on the first pass. |
| Tourist unitard, body chain and two sets of hoops | 9/9 twice | Each fitting started with ten choices. The randomizer substituted a shell necklace and skipped the conflicting second set of hoops. The unitard stayed on. |

We saw the sweatshirt, cap and hairstyles on screen during these tests. The nail patterns and shirt under the sweatshirt were confirmed by item ID only. A match after substitution does not guarantee that every original item can be worn on every character.

In one outdoor session on VODKA 0.7.3, six full looks matched **82 of 86** requested pieces. The counts were 14/15, 10/10, 14/14, 16/17, 16/16 and 12/14. Three looks matched completely. The four misses were Gold Tiger Print, High Top Knot & Bangs, Basic Sweatshirt - Black and Kitsch Illustration. These are results for one character in one session. They describe the items the game reported, so check the mirror too.

**Check the sleeves in the mirror.** A later test matched all 15 item IDs, but the arms vanished between the cuffs and wrists. We saw this on the **Vagrant Shirtless Mixed Low AA woman 00** look with two prints of the Hawaiian Shirt and two of the Cuban Shirt. Trying the **Cruz 11 Jersey** in Pewter & Hot Pink brought both arms back on that same look.

The whole-character randomizer now tries that jersey first when it picks either shirt design for this look on Lucia. If the jersey conflicts with another piece, the editor looks for another compatible shirt. It keeps the original if nothing fits. The automatic change restored both arms when we replayed the 15-piece outfit in Studio. You can still select any of the shirts by hand. If an older saved look has this problem, open **Clothes → Shirts** and try the jersey. Changing the print alone did not help in our tests.

**A shirt under a sweatshirt.** On the Medical Staff look, the Stained White T-shirt disappeared twice under the black Basic Sweatshirt. When both are new random choices for that look, the editor tries a compatible striped shirt underneath instead. If that exact alternative is unavailable or conflicts with another selection, the pair stays in the initial request. The ordinary missing-item checks still apply.

**One-piece outfits and jewelry.** On one Tourist look, a silver body chain and a second set of hoops competed with the one-piece garment and large silver hoops. Changing the order alone still left two of ten choices missing. For a new roll on this look the editor tries a Cowrie Shell Necklace in place of the body chain if compatible. It skips the chain if the necklace cannot fit, and avoids the extra competing earlobe hoops. F5 reports jewelry swaps and skips separately. The count covers the pieces actually requested from the game.

If a small room blocks the camera or you see two characters, close F5 and try again outside. A clear view makes it easier to tell a missing piece from a hidden one.

## Build in a separate folder

Use Windows PowerShell 5.1 or newer, Visual Studio x64 C++ Build Tools with C++20 support and a Windows SDK. Close VODKA first. Download the two official **source ZIPs** into the same folder and keep the names below.

| File | Source revision |
| --- | --- |
| [modmee-character-editor-0.31.21.zip](https://codeload.github.com/Modmee/modmee-character-editor/zip/refs/tags/v0.31.21) | `5e26cc043afcd8c012a77709fd7e0427e0df55c1` |
| [VISE-0.5.2.zip](https://codeload.github.com/letilav0/VISE/zip/refs/tags/v0.5.2) | `f817cae2ab812838534d7d5a4d6b139b20a5b031` |

From the Vice Visor repository root, point the script at those ZIPs and choose a **new** output folder.

~~~powershell
.\scripts\Build-ViceLifeWardrobe.ps1 -ArchiveDirectory C:\src -OutputDirectory C:\build\fit
~~~

The script checks both ZIPs and the five upstream source files it changes against pinned SHA-256 values. It stages source and notices, tests the wardrobe, loading logic and shortcut, and compiles `modmee_core.dll`. It installs nothing. Add `-PrepareOnly` to inspect the staged source without invoking the compiler, and use a different output path for a later full build. A digest mismatch stops the build. Check the revision and source before changing any pins.

## Try it and roll back

Use [an isolated Studio](vice-life-research.md#install-a-local-studio) already set up with Modmee 0.31.21 and VISE 0.5.2. Close the game. Back up `%LOCALAPPDATA%\ViceVisor\studio\plugins\modmee_core\modmee_core.dll` outside the plugin folder. Replace just that DLL with the one at the output root. Keep the original loader, settings and profile. Leave any numbered `live_*.dll` copies alone. The loader creates them for each session.

1. Open the character editor, choose **Surprise me** on the whole character, and wait for the preview to settle.
2. Check the front and back of the model. Repeat for several looks. Check `plugins\modmee.log` for `vice wardrobe: conflict`, `vice wardrobe: prior miss`, `vice wardrobe: readback changed`, `vice wardrobe: missing kind` and the final `creator: surprise done` counts. No conflict or retry lines are expected on a clean roll.
3. Check that one Undo returns to the earlier look. Try a shirt by hand and confirm no substitute appears.
4. With the matching runner, stand beside a parked bike. Open **Life → Change clothes** and try several rapid rolls. Check the pose toggle, then close with vehicle entry held. The character should stay on foot until you release and press it again. Check that F10 opens after the handoff. Repeat on the keyboard.
5. In a Life draft, open **Nails** and **Makeup** in turn, then **Outfits** and **Save look**. Keep the opening button held through the transition. Check the selected page, framing and first action. No entry should be created until a fresh confirmation. Check both save shortcuts, skip naming once and confirm the numbered entry remains. Reopen F10 to finish the same draft.
6. To roll back, close the preview and restore the original DLL from the backup.

## Credit and source

The modifications are GPL-3.0-or-later. The staged `source` directory keeps the modified Modmee source, the build script, tests, SDK headers, the [Modmee license](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/LICENSE), its three credit notices and the [VISE MIT license](https://github.com/letilav0/VISE/blob/v0.5.2/LICENSE). Keep those files with the build. Include complete corresponding source and these notices if redistributing a modified core.

Credit goes to **Modmee** for the editor and wardrobe logic, **letilav0** for VISE, **KLVS and Z-ROX** for the item tables, and **ACDevkit and the Kerosene contributors** for catalog work. See [Modmee's full credits](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/NOTICE.md), [wardrobe notices](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/NOTICE-wardrobe.md) and [Z-ROX attribution](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/NOTICE-Z-ROX.md).
