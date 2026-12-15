# Vice Life · Keys to the Coast

To change what you're wearing, open **F10 → Life → Change clothes** in a session with the full wardrobe. You can dress the character you're playing before creating a resident.

| On the dashboard | What you play | Save location |
| --- | --- | --- |
| **Play Vice Life** or **Continue Vice Life** under **Your story** | Dedicated in-game creator, Side gigs, friends and homes | `studio-life` has its own game and editor saves |
| **Start Vice Life** or **Continue Vice Life** under **Studio** | Experimental character editing with [Modmee and VISE](vice-life-research.md#install-a-local-studio). The button appears after local setup. | A copy of story saves and settings, with a fresh Life wallet |
| **Local preview** or **Play Life preview** | Vice Life and the optional Mandy Love fitting room | Regular story saves and settings |
| **Play Vice Visor** with **F10 → Life → Change clothes** on the card | Local build with the full editor enabled and Mandy Love inactive | Regular story saves and settings |
| **Play Vice Visor** on stable 0.3.1 | Signed stable version with automatic updates. Release 0.3.1 predates Life. | Regular story saves and settings |

Press **F10 → Life**, between Player and Favorites. On a controller, hold Menu or Options and use the shoulder buttons to change tabs. The first F10 in a new Studio opens the creator directly.

![Example of a returning resident with a saved wallet and day](art/vice-life-continue.png)

Check the label above **Continue Vice Life**. **Your story** loads your dedicated `studio-life` profile. **Studio** loads classic `studio`. The dashboard displays the last saved resident, day and balance for that profile. The copied game save determines where you spawn.

## Your first night in Vice Life

![Vice Life dashboard guide showing character setup, side gigs and homes](art/vice-life-first-night.png)

Choose **Play Vice Life** under **Your story**. Once you have control, stand on foot and let go of the controls for about three seconds. On a fresh profile, the creator opens automatically once the game reports a steady location. You can open it immediately with **F10** or by holding **Menu / Options** for 0.6 seconds. The game starts from a copied story world. The underlying protagonist and missions still exist.

1. **Pick a look.** Choose **3D appearance** to open Clothes. From there, tap **LB / L1** three times for Hair or twice for Makeup and nails on Lucia. Keyboard players use **Page Up**. **SKETCH** means the card shows a style illustration. Check the actual outfit on the character. Choose **Resume movement** if you want to see the pose move again.
2. **Keep the look.** From Clothes, tap **RB / R1** four times, or use **Page Down**, for **Saved characters → Save current character**. Close the editor and return to **Life**. Choose a name, trait and career, then **Begin life**. This saves your resident separately from your 3D appearance. Switching residents leaves the live model alone.
3. **Earn your keys.** You start with $450. In **Side gigs**, choose **Market delivery** on foot and confirm. Close the menu, walk 125 m away, reopen **Side gigs** and confirm **Deliver on foot**. Repeat once from your new starting point. The deliveries pay $400 and $425, leaving $1,275.
4. **Or take a risk.** Start **Underground run** in the driver's seat. Entry costs $150. Collect $600 at 450 m or keep driving to 900 m for $1,150 at a cost of 20 Social. Pick one payout. These are straight-line distances from where you started. Cancelling forfeits the stake. Both job types cost 20 Energy and 10 Food.
5. **Find a place.** Pick a room you can walk into twice. Inside, choose **Homes → Sunset Courts** and confirm the $1,200 purchase. After two market deliveries you'll have $75 left. That saves this address as home. The listing sets the price tier. It cannot open a locked door. Try inviting a friend, placing a prop or sleeping until morning.

When you return, open **F10** or hold **Menu / Options**. Life highlights your active gig or shift. Between jobs it suggests Side gigs, Homes or a new shift based on your wallet and home ownership. You can leave the highlighted row without spending anything. To resume an unfinished run, open **Side gigs** and check the distance from your original starting point.

A local developer install uses `New-ViceLifeStudio.ps1 -LifeStory` with the matching dashboard build, the verified VISE and Modmee archives and the [custom wardrobe core](vice-life-wardrobe.md). It requires a new folder named `studio-life`. Use `ViceVisor-Launch.exe --check-life` to validate the launch plan without launching the game. The separate local build stays outside Studio updates. Original Studio remains available through `--studio`.

## Change clothes

In a regular Play session with the [full wardrobe](vice-life-wardrobe.md), **Change clothes** is the first row under **Life**. Hold **Menu** or **Options** for 0.6 seconds, switch to **Life** with the shoulder buttons, then press **A** or **Cross**. On a keyboard press **F10**, choose **Life** and press **Enter**. The editor opens on Clothes for the current character. Opening it leaves your resident, job, house and wallet alone.

**Appearance changes can carry into regular story saves.** Keep a backup and use a fresh save slot when trying a new look. Studio still uses a separate copy of your saves and has its own first-run creator.

With the original Modmee editor, close the Life menu and use the shortcut below. Find **Clothes** just below **Tattoos** on the left.

| Action | Controller | Keyboard |
| --- | --- | --- |
| Open the full editor from gameplay | Hold RB or R1 first, then tap D-pad Right | F5 |
| Switch pages | LB / RB or L1 / R1 | Page Up / Page Down |
| Change clothing category | D-pad left / right | ← / → |
| Preview a piece | D-pad up / down | ↑ / ↓ |
| Wear the piece | A or Cross | Enter |
| Close the editor | B or Circle | Esc or F5 |

### Try a random outfit

In regular Play with the updated editor, **Life → Random outfit** sits just below **Change clothes**. It opens a fitting for the character you're playing. Lucia's picks favor dresses and skirts when they fit. Jason's picks use the clothing pool for his current body. Your face, body, hair and Life profile stay the same.

Release the button while the preview loads. Once you're happy with the fit, choose **Keep this outfit** with **A**, **Cross** or **Enter**. Move off the row or close the editor to discard it. Keeping it changes what you wear. To put a copy in your collection, use **Outfits** below.

The editor's own **Clothes → Surprise me** applies a random outfit directly. **Look → Surprise me: everything** can change your entire character.

### Save and wear an outfit

1. Put on the clothes, jewelry and accessories you want to keep. Switch to **Outfits** with **LB/RB**, **L1/R1** or **Page Up/Page Down**.
2. Choose **Save what Lucia wears now as a new outfit** with **A**, **Cross** or **Enter**. The name changes with your character. Wait for **Saved as outfit** and a number. Each save makes a new entry.
3. To wear it again, return to **Outfits → Saved outfits**, highlight the set and press the same confirm button. If you switch from Lucia to Jason, the list shows outfits compatible with Jason. Switch back to see Lucia’s sets again.

An outfit leaves your face, hair and body settings alone. Under `%LOCALAPPDATA%\ViceVisor`, back up the Modmee folder for the session you use.

| Session | Outfit and character files |
| --- | --- |
| Dedicated Vice Life | `studio-life\plugins\modmee_saved` |
| Classic Studio | `studio\plugins\modmee_saved` |
| Regular Play with the full wardrobe | `runtime\plugins\modmee_saved` |

The [outfit gallery](mods-manager.md#three-photo-albums) stores pictures separately.

## Create your resident

![The Studio creator next to the regular Mandy preview](art/vice-life-studio.png) ![Regular Life preview creator with a Mandy outfits entry](art/vice-life-creator.png)

1. **Style your character.** Highlight **3D appearance**. Left or right cycles through six tips without changing your character. Press **Enter**, **A** or **Cross** to open **Clothes** in the [Modmee editor](https://github.com/Modmee/modmee-character-editor). If an older editor shows a shortcut prompt, select the row a second time to put your draft aside. Then press **F5**, or hold **RB / R1** and tap **D-pad Right**.
2. **Return to your draft.** Save your look under **Saved characters → Save current character**. Close Modmee with **Esc**, **B** or **Circle**, then press **F10** or hold **Menu / Options** for 0.6 seconds. Your Life draft reopens. Leaving that draft does not undo changes made in Modmee.
3. **Give your resident a name, trait and career.** Read the highlighted job's pay and travel requirement. Select **Begin life**. Return through **Life → Edit resident** in Studio. Finish or cancel an active shift before changing jobs.

**Try a face edit.** In **F5 → Face**, freeze the pose, move a jaw control and compare the outline. **Ctrl+Z** undoes the change. The current preview runner supports [live refresh for 17 jaw, chin, cheek, nose and lip sliders](vice-life-research.md#face-edits-and-outfit-checks). An older Studio runner can keep showing the previous shape even with the new launcher.

**Try a whole outfit.** Open **Look → Surprise me: everything** and give the preview a few seconds. The [optional wardrobe build](vice-life-wardrobe.md) checks for overlapping slots and tries alternatives for missing random picks. Look at the bottom of the editor for the result. **13/14 matched** means the preview confirmed 13 requested pieces. Check the named item, choose another one by hand or use **Undo**. Rotate the character before keeping a look, since layers can still cover each other.

**If the F5 preview looks empty or doubled**, close it and reopen it outdoors with clear space around your character. In a small motel room the full-body camera went behind a wall. The upper-body view brought the model back, but the original character could overlap it. Check your look before saving.

Select **Resident** to switch between three independent profiles. New dedicated profiles start with the editable names Alex, Sam and Jordan. Classic Studio and regular Play start with Lucia, Jason and Mandy. Each keeps its own wallet, jobs, homes and portrait. Switching residents leaves the live character in place. Use **Saved characters** in Modmee to load a different 3D look.

| Action | Keyboard | Controller |
| --- | --- | --- |
| Choose a row | ↑ / ↓ | D-pad up / down |
| Change trait, career or portrait style | ← / → | D-pad left / right |
| Edit name | Enter, then ← / → for position and ↑ / ↓ for letters | A or Cross, then the D-pad |
| Save your Life draft | Enter on **Begin life** or **Save changes** | A or Cross on that row |
| Leave the editor without saving | Esc | B or Circle |

### An optional portrait for your Life card

![The portrait editor with a full-length mirror and a face view](art/vice-life-portrait.png)

Open **Portrait** to design the pixel art that appears in menus and home scenes. **Shuffle look** keeps your name and trait. Choose **Use portrait** to return to the creator and save the draft there. These illustrated details are separate from your 3D character.

### See your outfit in the world

![The compact Mandy fitting room showing nine outfits and keyboard controls](art/vice-life-fitting.png)

Play Lucia as Mandy with the separate [Mandy Love mod](mods-manager.md) by DeathWeaver, based on Sweet-Victory's Protagonist Swap. In **F10 → Player**, choose **Play Lucia as → Mandy** and **Mandy wears → Her own outfit**. Follow the reload prompt if you changed those settings. Back up your story save first. The game can autosave a changed outfit. Jason keeps his own wardrobe.

In the regular **Local preview**, open **F10 → Life → Create a character → 3D appearance**. The menu slides over to the right so the character stays in view.

| Action | Keyboard | Controller |
| --- | --- | --- |
| Browse the nine outfits | ↑ / ↓ | D-pad up / down |
| Try the selected outfit | Enter | A or Cross |
| Compare with the original outfit | ← | D-pad left |
| Keep the outfit for this resident | → | D-pad right |
| Undo unkept changes | Esc or close F10 | B or Circle |

Allow a few seconds for the fabric and model to load. **ON** shows the current Mandy Love setting. **SAVED** marks the resident's previous pick if it differs. Keeping an outfit saves it independently of the portrait. Switching residents leaves the story character alone. Reopen the fitting room and try the highlighted outfit to wear that resident's choice.

Each try-on changes the mod's local outfit setting until you keep it or undo it. Exit the fitting room before quitting the game. If another app edits the settings during a try-on, Vice Visor leaves that edit alone. Check **Player** before trying again.

Your trait changes the cost of each shift. **Energizer** spends 18 energy instead of 25. **Foodie** uses 12 food instead of 18. **People person** spends 4 social instead of 10.

## Your first afternoon

![Vice Life career, home and daily activity menu](art/vice-life-today.png)

1. Find a house or motel room you can enter. Walk inside and open **Homes**. Once it says **Inside**, select **Sunset Courts** and confirm. In classic Studio you start with $1,450, so the $1,200 purchase leaves you $250. In the dedicated profile [earn the difference first](#your-first-night-in-vice-life).
2. Choose **Career → Foot courier**. Confirm **Start shift**. Close F10, walk a block and check **Finish shift**. When the counter reaches 100 m, confirm to collect your pay.
3. Follow the distance and heading under **Homes** to return. At home, try **Invite a friend** or **Home decor**. Stand on foot with at least five meters of open ground ahead. The guest or prop is a temporary story entity. Guests can walk away.
4. Eat or take a breather to recover. **Sleep until morning** starts a new Life day and restores energy. It leaves the story clock alone.

| Contact | Career | Minimum straight-line distance | Starting pay |
| --- | --- | ---: | ---: |
| Kiki Bell | Foot courier | 100 m | $320 |
| Jo Cruz | Night driver | 450 m | $680 |
| Sol Reyes | Location scout | 225 m | $480 |

The plugin checks your position at the start and finish. Both check-ins must be on foot for courier and scout jobs, or in the driver's seat for driving jobs. Driving a loop back to your starting point won't earn the payout. No route or travel history is recorded.

Each completed shift raises pay by $45 for that career, up to six raises. A Social score of 75 or more adds $80 per shift.

**Make a friend.** Finish three jobs for the same contact. Kiki counts foot courier shifts and market deliveries together. Jo counts night driver shifts and underground runs. Sol counts location scout shifts. Check **Invite a friend** for the badge. A house party fills Social for $50, or $25 once that resident has a friend. A $250 kitchen upgrade makes parties free and fills Food after sleeping at that address.

**Saving for a bigger place?** Highlight a locked listing in **Homes**. Its card estimates how many shifts you need at your current job. If you have $250 left after buying Sunset Courts, you need another $3,350 for Marina Lofts. Starting as a foot courier, eight shifts cover that gap with regular raises. Bonuses can shorten the wait. Takeout and parties can extend it.

## Add spending money

In the development build, open **F10 → Life** or hold **Menu / Options** and switch to **Life** with the shoulder buttons. From the first row press **Up** once to reach **Add Life money**.

1. Choose **$250**, **$1,000**, **$5,000**, **$25,000**, **$100,000** or **$1,000,000**.
2. Check the resident's name and the balance before and after the deposit. Back out to cancel or press **Enter / A / Cross** again to save.
3. Use the money for Vice Life homes, meals and upgrades. Only the selected resident receives the deposit. The balance limit is $99,999,999.

Story stores, the story wallet and the bank use a separate balance. Adding Life money won't change those.

**Controller check.** In an isolated story session, the preview showed a $250 deposit taking the resident from $250 to $500. A second press of **A** saved $500 to the test profile. The original wallet file stayed unchanged.

## Find your place

![The illustrated Marina Lofts home listing](art/vice-life-homes.png)

The three illustrations are price tiers for a building you find. **Sunset Courts** costs $1,200, **Marina Lofts** $3,600 and **Palma House** $7,800. Keep at least 80 m between homes. Choose a place you can enter again in free play. The game reports loaded interiors, including some businesses. You decide which to use as a home. The preview cannot open locked doors, build new structures or change the story's property rights.

**Tour before buying.** Select a listing outside the front door. Close F10, walk inside and select the same listing again within five minutes. Stay within 25 m of the door and six meters above or below it. Check the price and remaining balance, then confirm while standing in the same room. **Cancel tour** clears the mark for free. You can also start inside and use your room for directions.

**Test the door from the street first.** Walk in, back out and in again during free play. A room can load even when its entrance is boarded up. In our Studio test at the motel opposite Taco Bomb, the rooms behind the police tape were blocked on that save. The closest we got was 5.7 m from a previously saved room. Buying Sunset Courts there did not open the door. If your address is blocked, use the free move below at a place you can enter.

An outdoor walkway can overlap the building on the map. Vice Life now recognizes the walkway when the building is loaded, the player has no assigned interior, the ground reports no indoor room and the surface is marked outdoors. If these checks disagree, let the scene load or move a few steps before trying again.

**Come home.** Select an owned address as your base and follow the distance and compass heading in **Homes**. Enter on foot. Home activities work inside within 12 m of the saved spot and 2.5 m of its height. The preview uses the indoor signal and distance. Adjoining rooms can overlap. Use **Dream Garage** in a clear area outdoors.

**Already bought a place?** Your old pin still works. To move it, select it as your base, walk into the new home, choose **Homes → Move to a new home**, and confirm. The new address replaces the old one. You keep your kitchen upgrade and pay nothing.

## Your progress

Each confirmed Life change writes to `ram-assist\vice-life.txt` beside this title's `settings.ini`. For dedicated Vice Life the full path is `%LOCALAPPDATA%\ViceVisor\studio-life\data\7952987A\ram-assist\vice-life.txt`. The file holds three portraits, outfit choices, wallets, addresses, needs, careers, gig counts and active jobs. The Life wallet is separate from story money.

This build reads save versions 1, 2 and 3. It writes version 2 when no resident has gig data. An active side gig or a completed gig on any resident requires version 3. **Back up the file before trying gigs or switching builds.** Older builds that only understand versions 1 and 2 cannot load version 3.

If Life says it's waiting for a location, load a playable character and check that the preview runner, matching `mods\ViceVisor.asi` and ViceHook are installed together. The menu rejects stale location data. If another program edits the Life file, relaunch after checking it. Vice Visor refuses to overwrite a changed or unreadable file.
