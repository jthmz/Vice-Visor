# Where to find it in Vice Visor

This guide covers the **Windows development branch** for offline story mode. Check the [signed release](https://github.com/jthmz/Vice-Visor/releases/latest) before assuming a feature is installed. These controls need a matching runner and plugin. Work on a copy of your saves. Story autosaves can keep outfit, inventory and cash changes.

## Start with the player

For the new Windows test controls, try [shuffle by outfit style](f10-outfits.md#shuffle-a-look-by-style), [shuffle a guest shortlist](spawn.md#story-guests-and-character-switching) or [track a city listing after closing F10](spawn.md#nearby-places).

Controls below are in **keyboard / Xbox / PlayStation controller** order.

- **Mandy or Jason** · In the Mandy profile, highlight **Life → Change clothes**. Press **F / Y / Triangle** for Mandy or **Enter / A / Cross** for Jason. **V / RT / R2** opens the gear setting for review. Mandy needs **Own + game gear** to wear store pieces.
- **Find a look** · Open [Find in F10](spawn.md#find-a-mod-in-f10) with **/**, or use **X / Square** on Spawn and **Y / Triangle** to type. With Mandy active, try `Mandy 02` or `Mandy leopard bikini` for the matching photo, `Mandy 777 crop black` for a quick pick, `Jason chronograph gunmetal` for a store item or `Jason midnight mile` for a complete preset. Locate opens a review. Confirm separately to apply.
- **Keep the shoes** · In **More store items**, add the shoes to your outfit and press **F / Y / Triangle** on **Shoes** to lock them. On **Random outfit**, **Enter / A / Cross** changes the unlocked pieces in the preview.
- **Keep the pieces, change the colors** · On that same **Random outfit** row, press **F / Y / Triangle** to [preview new colors](spawn.md#try-new-colors-on-the-same-outfit). Locked pieces and single-color items stay as they were. Confirm to keep the preview. **Wear outfit** is a separate step.
- **Pin guests** · Open [Player → Story guest](spawn.md#story-guests-and-character-switching). **Left / Right** browses all 32 names. Press **F / Y / Triangle** on each favorite, then **Up / Down** to jump between pins for this session. Confirm to invite one guest.
- **Find or shuffle a gesture** · Search for `hands up techno` to review that exact gesture. A broad search such as `dance` takes you to **Guest gestures**. While choosing, press **Up** to shuffle the preview or **Down** to recall your pinned gesture. Confirm to play.
- **Find nearby places** · Highlight **World → Teleport → Current location** and press **V / RT / R2**. [Nearby places](spawn.md#nearby-places) shows four street landmarks, seven hotel entrances and your loaded Benchmark checkpoints. **F / Y / Triangle** switches between Nearby and the [City directory](spawn.md#city-directory). Use **Left / Right** to change category in the directory. **Enter / A / Cross** selects the nearest listing without moving you. **Esc / B / Circle** returns to Current location.
- **Pin a place** · In **Find → Travel**, search by ID, name, district, area or short category. Try `L1199` for **Big Day Motel**. Press **Insert / RT / R2** on the read-only result to keep a session shortcut, then **Enter / A / Cross** to see the motel’s distance and compass direction with a live position. Your map marker stays put.
- **Jump to an objective** · In **World → Teleport**, press **Up** twice from **Map waypoint** for the current GPS objective. One press selects **Next objective**. Confirm to watch for the next destination for up to two minutes. An icon without a GPS route may require a manual pin. Use **Stop auto jump** to cancel.

## Coverage by menu section

The [Leonida PC port overview](https://libertycity.net/files/gta-6/250666-leonida-menu-pc-port-the-ps5-mod-menu.html) and [section directory](https://github.com/tunczzz/leonida-menu-pc/tree/v0.7-pc.6/scripts/lib/leonida/sections) give a common index for comparing the two menus. Each row below describes a Windows source path and a concrete limit. A similar name does not establish the same behavior.

| Reference section | Windows route | Limit or next check |
| --- | --- | --- |
| Self | [Player](spawn.md#god-mode-health-and-armor) → health, armor, movement, God Mode and Freshen up | Recheck changes after switching leads or entering a vehicle. |
| Player Model | [Player → Switch character, Story guest](spawn.md#story-guests-and-character-switching) and [Life → Change clothes](mods-manager.md#change-clothes-in-mandy-mode) | The game controls partner availability. Inviting one of 32 guests keeps the current lead. Taking control of a guest is a separate, timed preview requiring a disposable profile. |
| Stats | Player → Player stats and [Add story cash](spawn.md#add-story-cash) | Read health, armor and stars. The story cash action can affect both balances. The Life wallet remains separate. No general stat editor. |
| Wanted Level | [Player → Wanted level](spawn.md#player-and-photo-controls) | Opens on a status check. Clear or request a level from one to six. Story rules can override it. |
| Vehicle | [Spawn](catalog.md), [Garage and Vehicle](garage.md) | Base vehicles and configured builds have different counts. A part accepted by the game can still clip or be invisible. |
| Teleport | [World → Teleport](spawn.md#current-objective) | Walk back through up to ten departures with **Undo last trip**. A blocked destination stays in history. Home, Meetup and Stunt pins and queued stops stay separate. Travel is on foot, with pins limited to this character and session. |
| Weapon | [Player → Weapon sets, Refill ammo and Refill all ammo](spawn.md#ammo-and-weapon-sets) | Twelve sets. Partial inventory results are possible. No arbitrary loadout editor. |
| World | [World → My scenes](world-scenes.md), weather and Photo clock | Six saved scenes. Photo clock holds time for up to ten minutes. Verify how missions override weather. |
| Object Spooner | [Spawn → Props](spawn.md#which-vehicles-npcs-and-props-can-i-spawn) and Life → Home decor | Placement presets only. A full scene editor with transforms, grouping and reload remains open. |
| Bodyguard | Player → Story guest, then Player → Guest commands | Pin multiple names for the session. One invited companion at a time can follow, wait or regroup. No combat squad controls. |
| Animations | Player → Guest gestures | Twelve short requests for the invited guest, shuffle previews and one session favorite. A player animation browser and timeline remain open. |
| Fun | Spawn → Animal Storm, Vehicle and [Night cases](night-cases.md) | These are individual activities. A dedicated cemetery investigation remains open. |
| Inspector | World → Teleport → Current location, Vehicle → Inspect this ride, Player → Player stats | Check your position, fitted parts or vitals. The [City directory](spawn.md#city-directory) gives straight-line distances to 1,410 approximate map positions. The 11 [named jumps](spawn.md#named-jumps) remain separate. |
| Community XML | [My scenes](world-scenes.md) and local saved outfits | Local formats only. Community XML import and export remain open. |
| Misc / Settings | [Find in F10](spawn.md#find-a-mod-in-f10), Controls, Favorites, Recent models and F9 | Recent models reset each session. Verify keyboard, Xbox and DualSense behavior separately. |

## What the catalog counts mean

| Character in the Mandy profile | Quick choices | More store choices | Total |
| --- | ---: | ---: | ---: |
| Mandy | 304 | 1,551 | 1,855 |
| Jason | 96 | 2,000 | 2,096 |

Each color counts as a choice. The 3,951 entries are clothing options, with no guarantee that every piece fits. Mandy’s nine presets and Jason’s 36 combinations sit outside this count. Six quick slots and six store slots per lead save a top, bottoms and shoes. Apply accessories separately. The [catalog credits](../third-party/vise/NOTICE.md) identify VISE and Kerosene.

## What still needs a live pass

1. Verify both wardrobes after a cold load. Lock the shoes, preview colors and cancel. Repeat, keep the preview and check the fit in daylight. Confirm restoration after a failed change and after a switch.
2. Try a normal partner switch both ways. On a disposable save, verify manual and timed return from a guest trial. Check movement after each return.
3. Test a valid objective, a changed route, an overpass, an absent route, a blocked spot and a zero elevation reading. Confirm refused trips preserve the previous return point.
4. Compare Nearby places with known street landmarks and imported checkpoints. Pin `L1199` in Find, reopen it from Pinned and walk a block. Check the direction and distance, refresh the nearest result and verify that the map marker stays put. Check both lists when the position drops out.
5. Pin two guests, jump between them and confirm one invitation. Check that shuffling and recalling a gesture leave the guest alone until confirmation. Verify each command in free roam.

The Windows implementation is independent. The PS5 loader and game assets are not bundled. There is no PS5 release.
