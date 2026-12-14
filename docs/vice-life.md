# Vice Life · Keys to the Coast

Choose your offline session first. Create your character once the world loads.

| On the dashboard | What you play | Save location |
| --- | --- | --- |
| **Start Vice Life** or **Continue Vice Life** | Experimental character editing with [Modmee and VISE](vice-life-research.md#install-a-local-studio). The button appears after local setup. | A copy of story saves and settings, with a fresh Life wallet |
| **Local preview** or **Play Life preview** | Vice Life and the optional Mandy Love fitting room | Regular story saves and settings |
| **Play Vice Visor** | Signed stable version with automatic updates. Release 0.3.1 predates Life. | Regular story saves and settings |

Press **F10 → Life**, between Player and Favorites. On a controller, hold Menu or Options and use the shoulder buttons to change tabs. The first F10 in a new Studio opens the creator directly.

![Example of a returning resident with a saved wallet and day](art/vice-life-continue.png)

The launcher reads the last saved resident, day and balance from the Studio profile. It leaves the profile alone. **Continue Vice Life** starts Studio with its own game saves. The story decides where the character spawns.

## Create your resident

![The Studio creator next to the regular Mandy preview](art/vice-life-studio.png) ![Regular Life preview creator with a Mandy outfits entry](art/vice-life-creator.png)

1. **Style your character.** In Studio, highlight **3D appearance** and press **F5**. Vice Visor steps aside for the [Modmee editor](https://github.com/Modmee/modmee-character-editor). On a controller, select the row, then hold RB and press D-pad Right. Wait for the editor to open before changing anything. Appearance options depend on the character and build.
2. **Return to your draft.** Finish in Modmee, close it with F5, and reopen F10. If you pressed Enter on the first row, the panel closes and waits for you to open Modmee with F5. The two editors save their changes separately. Leaving a Life draft does not undo a change made in Modmee.
3. **Give your resident a name, trait and career.** Read the highlighted job's pay and travel requirement. Select **Begin life**. You can come back through **Life → Create a character**. Finish or cancel an active shift before changing jobs.

**Try a face edit.** In **F5 → Face**, freeze the pose, move a jaw control and compare the outline. **Ctrl+Z** undoes the change. The current preview runner supports [live refresh for 17 jaw, chin, cheek, nose and lip sliders](vice-life-research.md#face-edits-and-outfit-checks). An older Studio runner can keep showing the previous shape even with the new launcher.

**Try a whole outfit.** Open **Look → Surprise me: everything** and give the preview a few seconds. The [optional wardrobe build](vice-life-wardrobe.md) checks for overlapping slots and tries alternatives for missing random picks. Look at the bottom of the editor for the result. **13/14 matched** means the preview confirmed 13 requested pieces. Check the named item, choose another one by hand or use **Undo**. Rotate the character before keeping a look, since layers can still cover each other.

**If the F5 preview looks empty or doubled**, close it and reopen it outdoors with clear space around your character. In a small motel room the full-body camera went behind a wall. The upper-body view brought the model back, but the original character could overlap it. Check your look before saving.

Select **Resident** to choose a Lucia, Jason or Mandy profile. They have independent progress. Switching profiles leaves the current story character in place.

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

1. Find a house or motel room you can enter. Walk inside and open **Homes**. Once it says **Inside**, select **Sunset Courts** and confirm. You start with $1,450, so the $1,200 purchase leaves you $250.
2. Choose **Career → Foot courier**. Confirm **Start shift**. Close F10, walk a block and check **Finish shift**. When the counter reaches 100 m, confirm to collect your pay.
3. Follow the distance and heading under **Homes** to return. At home, try **Invite a friend** or **Home decor**. Stand on foot with at least five meters of open ground ahead. The guest or prop is a temporary story entity. Guests can walk away.
4. Eat or take a breather to recover. **Sleep until morning** starts a new Life day and restores energy. It leaves the story clock alone.

| Contact | Career | Minimum straight-line distance | Starting pay |
| --- | --- | ---: | ---: |
| Kiki Bell | Foot courier | 100 m | $320 |
| Jo Cruz | Night driver | 450 m | $680 |
| Sol Reyes | Location scout | 225 m | $480 |

The plugin checks your position at the start and finish. Both check-ins must be on foot for courier and scout jobs, or in the driver's seat for driving jobs. Driving a loop back to your starting point won't earn the payout. No route or travel history is recorded.

Each completed shift raises pay by $45 for that career, up to six raises. Three shifts earn that contact's friend badge. A Social score of 75 or more adds $80 per shift. A house party fills Social for $50. A $250 kitchen upgrade makes parties free and fills Food after sleeping at that address.

**Saving for a bigger place?** Highlight a locked listing in **Homes**. Its card estimates how many shifts you need at your current job. If you have $250 left after buying Sunset Courts, you need another $3,350 for Marina Lofts. Starting as a foot courier, eight shifts cover that gap with regular raises. Bonuses can shorten the wait. Takeout and parties can extend it.

## Find your place

![The illustrated Marina Lofts home listing](art/vice-life-homes.png)

The three illustrations are price tiers for a building you find. **Sunset Courts** costs $1,200, **Marina Lofts** $3,600 and **Palma House** $7,800. Keep at least 80 m between homes. Choose a place you can enter again in free play. The game reports loaded interiors, including some businesses. You decide which to use as a home. The preview cannot open locked doors, build new structures or change the story's property rights.

**Tour before buying.** Select a listing outside the front door. Close F10, walk inside and select the same listing again within five minutes. Stay within 25 m of the door and six meters above or below it. Check the price and remaining balance, then confirm while standing in the same room. **Cancel tour** clears the mark for free. You can also start inside and use your room for directions.

**Test the door from the street first.** Walk in, back out and in again during free play. A room can load even when its entrance is boarded up. In our Studio test at the motel opposite Taco Bomb, the rooms behind the police tape were blocked on that save. The closest we got was 5.7 m from a previously saved room. Buying Sunset Courts there did not open the door. If your address is blocked, use the free move below at a place you can enter.

An outdoor walkway can overlap the building on the map. Vice Life now recognizes the walkway when the building is loaded, the player has no assigned interior, the ground reports no indoor room and the surface is marked outdoors. If these checks disagree, let the scene load or move a few steps before trying again.

**Come home.** Select an owned address as your base and follow the distance and compass heading in **Homes**. Enter on foot. Home activities work inside within 12 m of the saved spot and 2.5 m of its height. The preview uses the indoor signal and distance. Adjoining rooms can overlap. Use **Dream Garage** in a clear area outdoors.

**Already bought a place?** Your old pin still works. To move it, select it as your base, walk into the new home, choose **Homes → Move to a new home**, and confirm. The new address replaces the old one. You keep your kitchen upgrade and pay nothing.

## Your progress

Each confirmed change writes to `ram-assist\vice-life.txt` beside this title's `settings.ini`. The file holds three portraits, outfit choices, wallets, addresses, needs, careers and any open shift. This preview reads the first save format and writes version 2 on your next Life save. Keep a copy of the original before switching versions. Older previews cannot read the new format. The Life wallet is separate from story money.

If Life says it's waiting for a location, load a playable character and check that the preview runner, matching `mods\ViceVisor.asi` and ViceHook are installed together. The menu rejects stale location data. If another program edits the Life file, relaunch after checking it. Vice Visor refuses to overwrite a changed or unreadable file.
