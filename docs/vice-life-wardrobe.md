# Vice Life wardrobe preview

This is an optional local build of [Modmee Character Editor 0.31.21](https://github.com/Modmee/modmee-character-editor/tree/v0.31.21) for a separate offline preview. It changes the **whole-character Surprise me** action. Choosing a shirt by hand, rolling a single page, or loading a saved outfit still uses Modmee's original behavior.

## What changed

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

The script checks both ZIPs, `creator.inc`, `wear_ui.inc` and `plugin.cpp` against pinned SHA-256 values, stages source and notices, runs a synthetic wardrobe test, and then compiles only `modmee_core.dll`. It installs nothing. Add `-PrepareOnly` to inspect the staged source without invoking the compiler, and use a different output path for a later full build. A digest mismatch stops the build. Check the revision and source before changing any pins.

## Try it and roll back

Use [an isolated Studio](vice-life-research.md#install-a-local-studio) already set up with Modmee 0.31.21 and VISE 0.5.2. Close the game. Back up `%LOCALAPPDATA%\ViceVisor\studio\plugins\modmee_core\modmee_core.dll` outside the plugin folder. Replace just that DLL with the one at the output root. Keep the original loader, settings and profile. Leave any numbered `live_*.dll` copies alone. The loader creates them for each session.

1. Open the character editor, choose **Surprise me** on the whole character, and wait for the preview to settle.
2. Check the front and back of the model. Repeat for several looks. Check `plugins\modmee.log` for `vice wardrobe: conflict`, `vice wardrobe: prior miss`, `vice wardrobe: readback changed`, `vice wardrobe: missing kind` and the final `creator: surprise done` counts. No conflict or retry lines are expected on a clean roll.
3. Check that one Undo returns to the earlier look. Try a shirt by hand and confirm no substitute appears.
4. To roll back, close the preview and restore the original DLL from the backup.

## Credit and source

The modifications are GPL-3.0-or-later. The staged `source` directory keeps the modified Modmee source, the build script, tests, SDK headers, the [Modmee license](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/LICENSE), its three credit notices and the [VISE MIT license](https://github.com/letilav0/VISE/blob/v0.5.2/LICENSE). Keep those files with the build. Include complete corresponding source and these notices if redistributing a modified core.

Credit goes to **Modmee** for the editor and wardrobe logic, **letilav0** for VISE, **KLVS and Z-ROX** for the item tables, and **ACDevkit and the Kerosene contributors** for catalog work. See [Modmee's full credits](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/NOTICE.md), [wardrobe notices](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/NOTICE-wardrobe.md) and [Z-ROX attribution](https://github.com/Modmee/modmee-character-editor/blob/v0.31.21/NOTICE-Z-ROX.md).
