# Vice Life · Keys to the Coast

To change what you're wearing, open **F10 → Life → Change clothes** in a session with the full wardrobe. You can dress the character you're playing before creating a resident.

> **Regular Play** has included guided home tours and return directions since 0.4.1. **Dedicated Vice Life** adds a separate save, Side gigs, a live job card and Starter address. That private setup is outside regular updates. The ten appearance shortcuts require a matching [optional wardrobe](vice-life-wardrobe.md). Some screenshots show earlier builds.

| On the dashboard | What you play | Save location |
| --- | --- | --- |
| **Play Vice Life** or **Continue Vice Life** under **Your story** | Dedicated in-game creator, Side gigs, friends and homes | `studio-life` has its own game and editor saves |
| **Start Vice Life** or **Continue Vice Life** under **Studio** | Experimental character editing with [Modmee and VISE](vice-life-research.md#install-a-local-studio). The button appears after local setup. | A copy of story saves and settings, with a fresh Life wallet |
| **Local preview** or **Play Life preview** | Vice Life and the optional Mandy Love fitting room | Regular story saves and settings |
| **Play Vice Visor** with the wardrobe shortcut or **Lucia · Regular saves** | Local build with the full editor enabled and Mandy Love inactive | Regular story saves and settings |
| **Mandy · Separate saves** in the [dashboard from 1.2.4 onward](mods-manager.md#switch-between-lucia-and-mandy) | Mandy replaces Lucia in a separate copy without the full editor | One-time copy of regular saves and settings, then independent progress |
| **Play Vice Visor** with the default Story profile | **F10 → Life** from 0.4.0 onward. Includes a resident portrait, jobs and homes. The full 3D editor is optional. | Regular story saves and settings |

[Signed game updates](desktop-updates.md#game-updates) can update both Story profiles. If you use the Lucia / Mandy switch, check the label above Play to see whose saves will open.

Press **F10 → Life**, between Player and Favorites. On a controller, hold **Menu / Options** for 0.6 seconds and use the shoulder buttons to change tabs. The first F10 in a new Studio opens the creator directly. If you still have 0.3.1, update the game on the dashboard to get Life.

![Example of a returning resident with a saved wallet and day](art/vice-life-continue.png)

Check the label above **Continue Vice Life**. **Your story** loads your dedicated `studio-life` profile. **Studio** loads classic `studio`. The dashboard displays the last saved resident, day and balance for that profile. The copied game save determines where you spawn.

## Your first night in Vice Life

![Vice Life dashboard guide showing character setup, side gigs and homes](art/vice-life-first-night.png)

Choose **Your story → Play Vice Life**. You start with **$450** in a separate Life wallet. The copied story world still has its original protagonist and missions. Once you have control, stand on foot and release the controls for about three seconds. The creator opens when your location is steady. You can also open it yourself.

| In Vice Visor | Keyboard | Xbox | PlayStation controller on PC |
| --- | --- | --- | --- |
| Open the menu | F10 | Hold Menu for 0.6 seconds | Hold Options for 0.6 seconds |
| Close the menu from any tab | F10 | Tap Menu | Tap Options |
| Switch tabs | Page Up / Page Down | LB / RB | L1 / R1 |
| Move between rows | ↑ / ↓ | D-pad Up / Down | D-pad Up / Down |
| Select or confirm | Enter | A | Cross |
| Back out of a review | Esc | B | Circle |

### Make your resident

On **3D appearance**, use Left and Right to browse the [ten sections](#find-a-section-in-3d-appearance). Select **Hair**, **Clothes** or **Accessories** to try a change. A **SKETCH** is an illustration. Check the fit on the character. Save the model in **Saved characters → Save current character**, then close the editor with **Esc**, **B** or **Circle**. Reopen Vice Visor to return to your draft.

The first time you return from the editor in a new story, the menu highlights **Name**. Press **Up** to revisit the same appearance tool, or **Left / Right** to try names. Choose your trait and career, then select **Begin life**. To try the default resident straight away, press **Up** once from **3D appearance** and select **Begin life**. You can return through **Life → Edit resident**. The resident and the 3D appearance have separate saves.

### Save for a $1,200 home

1. **Start near a doorway you know.** If you can already walk into a building, start your first delivery on the pavement nearby. Otherwise, any open street works. **Begin life** highlights **Side gigs**. Select it, select **Market delivery**, then confirm. Close the menu.
2. **Walk a little over 125 m away.** The top-right **Vice Life** card shows the job, payout, metres, progress bar and next action. Distance is measured in a straight line from where you started. Walking back makes the bar shrink. Stay on foot when you collect.
3. **Collect the first $400.** When the card says **READY**, stop and reopen the menu. Select **Deliver on foot** and confirm. If you changed tabs, use **Life → Side gigs**. Your balance is now **$850**. The game checks your distance and whether you're on foot again when you confirm.
4. **Take another Market delivery** from where you finished. Walk back toward your first starting point. Once you're 125 m from the second start, collect **$425** the same way. You now have **$1,275**. Each delivery costs 20 Energy and 10 Food and adds 10 Social.

**Prefer a shorter walk back?** With **Foot courier** as your career, finish one market delivery, go back from **Side gigs** and select **Start shift**. Confirm, close the menu and walk 100 m away. When ready, reopen **Life → Finish shift** and confirm. Your first delivery raised Social from 65 to 75, so the $320 shift gets an $80 bonus. You have **$1,250**, enough for the same home with **$50** left.

**Crossing the bay?** Since 0.4.1 the plugin blocks on-foot check-ins while you're swimming. If the card says **Finish on foot**, climb onto a dock or the shore. Stay beyond the job's distance target and wait for **READY** before collecting. Your job stays active.

### Turn a doorway into your home

**Sunset Courts is the $1,200 price tier.** You choose the building. Find an entrance you can walk through in free play. A locked or boarded door stays closed.

**House hunt on the Windows test branch.** In **Life → Homes**, press **F**, **Y** or **Triangle** to browse 18 residential leads from the [city directory](spawn.md#nearby-places). Finish or cancel any active walk first. The nearest leads appear first and the distances update while you move. Choose one with **Enter**, **A** or **Cross** to follow its compass for 15 minutes. At the street, reopen F10 and press **Esc**, **B** or **Circle** to return to your original price tier. Pick a door you can actually walk through and start the free tour. A lead can point to a shared lobby or a building that is closed in your save.

Press **F**, **Y** or **Triangle** again inside House hunt to switch between residential leads and your own local checkpoints. To use your own addresses, put one `Name|x|y|z` per line in `ram-assist/checkpoints.txt` beside the profile’s settings and choose **Bench → Reload checkpoints**. A price in a name is just a note. Only the separate purchase review in Homes can charge the resident. Changing lists ends the compass. Neither list replaces GPS or moves your character.

**Need a place to start?** Before your first purchase, go to **Life → Homes** and press **Up** from Sunset Courts to find **Starter address**. Select it for a free 15-minute compass guide to an apartment entrance. Park outside, get out, and return to **Starter address** on foot at street level. When it says **Tour free**, select it and continue with step 2. Access depends on your story. Press **Back** in Homes to stop directions and try another building.

**At the eastern waterfront**, watch for **Bridge access**. Head north to the road, then follow Rivo Bridge west. On this crossing, **Road**, **Ramp** and **Exit** show the distance to the next landmark. Stay on the sidewalk beside the green bike lane. If the barriers are down, wait for the bridge to reopen. The guide stays on. After the 50 m exit hint the compass points toward the door again. If you leave the path early, follow the road back to the bridge.

**Look for the sign that says Vice City Heights Apartments.** The working glass doors sit beside a green dumpster. After restarting, you may begin somewhere else in the story. Open **Homes → Sunset Courts → Guide me home**. Wait for **At your entrance** outside and walk through until you see **Welcome home**. The guide is free.

1. Stand outside on foot. From the first row in **Side gigs**, press **Up** once to reach **Homes**, or open **Life → Homes**. Select **Sunset Courts** once to start the free five-minute tour.
2. Walk inside until **Inside** appears, walk back out through the same door until **Last step**, then walk back in. Take a few steps past the threshold each time. Starting indoors also works if you can walk out and return. [Read the door prompts](#find-your-place) if the guide gets stuck.
3. At **Door checked**, stay inside by the entrance. Reopen the menu, select **Sunset Courts** to review, then confirm to pay. Two deliveries leave you **$75** after the purchase. To leave without buying, back out of the review and choose **Cancel tour**.
4. While **At home** appears, try **Grab a bite** for free. Select **Sleep until morning** and confirm to begin the next Life day with full energy. The story clock stays the same.

[Watch Nova Cruz walk through the lobby](https://jthmz.github.io/Vice-Visor/street-test/#nova). In one session we cancelled a free tour, tried again and bought the address with $50 left. The clip shows the doorway crossings. The lobby stays shared.

### Read the work card

The card appears during a shift or gig in dedicated Vice Life while the menu is closed. **READY** means you can collect by confirming in the menu. A full bar with **Finish on foot** or **Finish in the driver's seat** means you need to change how you're travelling. Home tours and directions take priority in the same corner. Finish or cancel the tour to see your active job again.

**Why does Underground run say READY at 50%?** Start in the driver's seat. You spend $150, 20 Energy and 10 Food. At 450 m you can choose **Cash out $600** for a $450 profit. If eligible, the bar now shows the optional 900 m goal. Keep driving and select **Push for $1,150** for a $1,000 profit at a cost of 20 Social. Pick one payout. Cancelling forfeits the stake.

When you return, open the menu. Life highlights your active gig or shift. Between jobs it suggests Side gigs, Homes or a new shift based on your wallet and home ownership. An unfinished job still measures from its original starting point.

A local developer install uses `New-ViceLifeStudio.ps1 -LifeStory` with a [matching 0.7.3 dashboard build](vice-life-research.md#install-a-local-studio), the verified VISE and Modmee archives and the [custom wardrobe core](vice-life-wardrobe.md). It requires a new folder named `studio-life`. Use `ViceVisor-Launch.exe --check-life` to validate the launch plan without launching the game. The separate local build stays outside Studio updates. Original Studio remains available through `--studio`.

### Find a section in 3D appearance

In the updated local creator, **01 / 10** means you’re on **Clothes**, the first of ten sections. The names beside the number show where Left and Right will take you. From **Clothes**, press **Left** once to reach **Save look**. Browsing leaves your appearance alone. Press **A**, **Cross** or **Enter** to open a section.

| Index | Section | What you can do |
| --- | --- | --- |
| 01 | Clothes | Try individual pieces. |
| 02 | Face | Adjust facial features. |
| 03 | Body | Change proportions and check your fit. |
| 04 | Hair | Choose a style or color. |
| 05 | Makeup | Browse makeup where available. |
| 06 | Nails | Try nail designs on supported characters. |
| 07 | Accessories | Check hats, jewelry and other details with your outfit. |
| 08 | Surprise me | Try a clothes-only fitting and keep it or back out. |
| 09 | Outfits | Save a set or wear one again. |
| 10 | Save look | Save the full 3D character, then return to Life to finish your resident. |

## Change clothes

**Playing as Jason in Mandy mode?** Stand on foot, open **F10 → Life → Change clothes** and select one of [12 outfits or 48 wardrobe items](mods-manager.md). Choose **Restore starting outfit** before switching characters. You can skip **Create a character**.

In regular Play or dedicated **Play Vice Life** with the [full wardrobe](vice-life-wardrobe.md), **Change clothes** is the first row under **Life**. Hold **Menu** or **Options** for 0.6 seconds, switch to **Life** with the shoulder buttons, highlight **Change clothes**, then press **A** or **Cross**. On a keyboard press **F10**, choose **Life → Change clothes** and press **Enter**. The editor opens on Clothes for the current character. Opening it leaves your resident, job, house and wallet alone.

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

In the updated local build, **Random outfit** sits directly under **Change clothes** in **F10 → Life** in both regular Play and dedicated **Play Vice Life**. Both need the full wardrobe. It opens a fitting for the character you're playing. Lucia's picks favor dresses and skirts when they fit. Jason's picks use the clothing pool for his current body. Your face, body, hair and Life profile stay the same.

Release the button while the preview loads. Once you're happy with the fit, choose **Keep this outfit** with **A**, **Cross** or **Enter**. Move off the row or close the editor to discard it. Keeping it changes what you wear. To put a copy in your collection, use **Outfits** below.

The editor's own **Clothes → Surprise me** applies a random outfit directly. **Look → Surprise me: everything** can change your entire character.

### Save and wear an outfit

1. Put on the clothes, jewelry and accessories you want to keep. Switch to **Outfits** with **LB/RB**, **L1/R1** or **Page Up/Page Down**.
2. Choose **Save outfit** on the **Clothes + accessories** row with **A**, **Cross** or **Enter**. From Clothes, Accessories or Outfits, **X**, **Square** or **Ctrl+S** takes you straight to that row. Confirm to save. Older builds say **Save what Lucia wears now as a new outfit** with your character's name. Wait for **Saved as outfit** and a number. Each save makes a new entry.
3. To wear it again, return to **Outfits → Saved outfits**, highlight the set and press the same confirm button. If you switch from Lucia to Jason, the list shows outfits compatible with Jason. Switch back to see Lucia’s sets again.

An outfit leaves your face, hair and body settings alone. Under `%LOCALAPPDATA%\ViceVisor`, back up the Modmee folder for the session you use.

| Session | Outfit and character files |
| --- | --- |
| Dedicated Vice Life | `studio-life\plugins\modmee_saved` |
| Classic Studio | `studio\plugins\modmee_saved` |
| Regular Play with the full wardrobe | `runtime\plugins\modmee_saved` |

The [outfit gallery](mods-manager.md#three-photo-albums) stores pictures separately.

## Create your resident

![Create a life menu with the ten appearance sections, from Clothes through Save look](art/vice-life-sections.png)

*In-game panel rendered by the development build with an example resident. The wallet shown is for classic Studio. Dedicated Vice Life starts at $450.*

1. **Style your character.** Highlight **3D appearance**. Left and Right browse **Clothes, Face, Body, Hair, Makeup, Nails, Accessories, Surprise me, Outfits** and **Save look**. Go left once from Clothes to reach Save look. The mint highlight follows your selection across both rows. Press **Enter**, **A** or **Cross** to open that section in the [Modmee editor](https://github.com/Modmee/modmee-character-editor). Makeup and Nails depend on the character. If you get the older editor prompt, select the row a second time to try Clothes. If it stays closed, press **F5**, or hold **RB / R1** and tap **D-pad Right**.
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
| Browse suggested names | ← / → on Name | D-pad left / right on Name |
| Spell your own name | Enter, then type up to 12 letters, digits, spaces, apostrophes or hyphens. Backspace erases. Enter accepts and Esc restores the old name. | A or Cross, then left / right to move and up / down to change a letter. A or Cross accepts. |
| Save your Life draft | Enter on **Begin life** or **Save changes** | A or Cross on that row |
| Leave the editor without saving | Esc | B or Circle |

### An optional portrait for your Life card

![The portrait editor with a full-length mirror and a face view](art/vice-life-portrait.png)

Open **Portrait** to design the pixel art that appears in menus and home scenes. **Shuffle look** keeps your name and trait. Choose **Use portrait** to return to the creator and save the draft there. These illustrated details are separate from your 3D character.

### See your outfit in the world

![The compact Mandy fitting room showing nine outfits and keyboard controls](art/vice-life-fitting.png)

Play Lucia as Mandy with the separate [Mandy Love mod](mods-manager.md) by DeathWeaver, based on Sweet-Victory's Protagonist Swap. In **F10 → Player**, choose **Play Lucia as → Mandy** and **Mandy wears → Her own outfit**. In the ride test build, choose **Fixed outfit** or [**Own + game gear**](spawn.md#helmets-with-mandy). Follow the reload prompt if you changed those settings. Back up your story save first. The game can autosave a changed outfit. Jason keeps his own wardrobe.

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

1. Select **Homes → Sunset Courts** on foot and [try the door](#find-your-place). Review and confirm inside once the door is checked. In classic Studio you start with $1,450, so the $1,200 purchase leaves you $250. In the dedicated profile [earn the difference first](#your-first-night-in-vice-life).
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

From 0.4.1 onward, open **F10 → Life** or hold **Menu / Options** and switch to **Life** with the shoulder buttons. From the first row press **Up** once to reach **Add Life money**.

1. Choose **$250**, **$1,000**, **$5,000**, **$25,000**, **$100,000** or **$1,000,000**.
2. Check the resident's name and the balance before and after the deposit. Back out to cancel or press **Enter / A / Cross** again to save.
3. Use the money for Vice Life homes, meals and upgrades. Only the selected resident receives the deposit. The balance limit is $99,999,999.

Adding Life money leaves your story wallet and BuckMe account alone. In builds after 0.4.4 with the matching plugin, [Player → Add story cash](spawn.md#add-story-cash) can change both story balances.

**Controller check.** In an isolated story session, the preview showed a $250 deposit taking the resident from $250 to $500. A second press of **A** saved $500 to the test profile. The original wallet file stayed unchanged.

## Find your place

![The illustrated Marina Lofts home listing](art/vice-life-homes.png)

The three illustrations are price tiers for a building you find. **Sunset Courts** costs $1,200, **Marina Lofts** $3,600 and **Palma House** $7,800. Keep at least 80 m between homes. Choose a place you can enter again in free play. The game reports loaded interiors, including some businesses. You decide which to use as a home. The preview cannot open locked doors, build new structures or change the story's property rights.

**Tour before buying.** The walk is free even if you don't have the money yet.

1. Find a building you can enter in free play. Stand outside its open door or start inside a room you can leave. Open **F10 → Life → Homes** on foot and pick a price tier. The menu closes and a small guide appears at the upper right. You have five minutes.
2. Outside, look for an open entrance. **Possible room NE** means a nearby loaded room was detected northeast of you. There may be a wall, a locked door or a business in that direction. You can try any other door. Only your own movement counts.
3. Walk in, out and back in through the same doorway. If you started indoors, walk out and back in. Take a few steps beyond the threshold each time and wait for the next instruction. Stay on the same floor. Getting into a vehicle, losing the location signal or leaving by another entrance can end the walk.
4. When you see **Door checked**, stay inside near the entrance. Reopen **Homes**. Select the same row to review the price and balance, then confirm to save. If you're still short, come back after a few shifts and repeat the walk. **Cancel tour** costs nothing.

**No direction yet?** The guide looks for nearby rooms on your floor out to 23 m. On an empty street, **Local search** appears after about 12 seconds. At 40 seconds it suggests another street. Walk closer to a building or choose **Homes → Cancel tour** before driving elsewhere. If you already have access to a home, try starting indoors. A direction is optional. The guide follows your actual steps either way.

**Lost the door?** Once you start crossing, the guide sets nearby room suggestions aside. If it says **Checking the room**, stay on foot while the interior loads. Follow the prompt to step farther in or out. After your first crossing, wandering more than 3 m from the entrance brings up a compass direction back to the side you visited. A height difference takes priority. These hints work while the menu is closed and in the active listing. You still need to find a clear path and use the same door.

**Test the door from the street first.** Walk in, back out and in again during free play. A room can load even when its entrance is boarded up. In our Studio test at the motel opposite Taco Bomb, the rooms behind the police tape were blocked on that save. The closest we got was 5.7 m from a previously saved room. Buying Sunset Courts there did not open the door. If your address is blocked, use the free move below at a place you can enter.

An outdoor walkway can overlap the building on the map. Vice Life now recognizes the walkway when the building is loaded, the player has no assigned interior, the ground reports no indoor room and the surface is marked outdoors. If these checks disagree, let the scene load or move a few steps before trying again.

**Guide me home.** In **F10 → Life → Homes**, highlight your home base. To visit another owned address, make it your base first. If the card says **Guide me home**, press **A**, **Cross** or **Enter**. The menu closes and the corner compass points toward the entrance you saved. You can drive there. Park nearby, approach the door on foot from the street and take a few steps inside. **Welcome home** appears after the guide sees you cross into your saved room. If the door is locked, use the free move below.

Select the same row again to stop guidance. It also ends on arrival, after 15 minutes, when switching residents or bases, or when you start a new tour. The guide never spends money, changes an address or moves your character. On older builds, follow the distance and compass heading in **Homes**.

Home activities still work inside within 12 m of the saved spot and 2.5 m of its height. You can use them without starting guidance. The preview uses the indoor signal and distance. Adjoining rooms can overlap. Use **Dream Garage** in a clear area outdoors.

**Already bought a place?** Your old pin still works. To move it, select it as your base. Near the new home, choose **Homes → Move to a new home** and take the same walk. Select **Move to a new home** again inside and confirm. The address changes only on confirmation. You keep your kitchen upgrade and pay nothing.

## Your progress

Each confirmed Life change writes to `ram-assist\vice-life.txt` beside this title's `settings.ini`. For dedicated Vice Life the full path is `%LOCALAPPDATA%\ViceVisor\studio-life\data\7952987A\ram-assist\vice-life.txt`. The file holds three portraits, outfit choices, wallets, addresses, needs, careers, gig counts and active jobs. The Life wallet is separate from story money.

This build reads save versions 1, 2 and 3. It writes version 2 when no resident has gig data. An active side gig or a completed gig on any resident requires version 3. **Back up the file before trying gigs or switching builds.** Older builds that only understand versions 1 and 2 cannot load version 3.

If Life says it's waiting for a location, load a playable character and check that the preview runner, matching `mods\ViceVisor.asi` and ViceHook are installed together. The menu rejects stale location data. If another program edits the Life file, relaunch after checking it. Vice Visor refuses to overwrite a changed or unreadable file.
