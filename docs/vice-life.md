# Vice Life · Keys to the Coast

Start an offline story session in the **Vice Life preview** with the matching Vice Visor plugin. Open **F10 → Life**, between Player and Favorites. From the first row in Spawn you can also press **↑** once and select **Vice Life**. On a controller, hold Menu or Options to open F10 and use the shoulder buttons to change tabs.

The dashboard's **Vice Life** tile is a quick guide. The public 0.3.1 runner predates the Life tab. If you have two play buttons, choose **Life preview** to use this feature.

## Create your resident

![F10 character studio showing a full-length mirror and an enlarged portrait](art/vice-life-creator.png)

Select **Resident** to choose Lucia, Jason or Mandy. The three slots have independent progress. You can play any profile with the character currently on screen. Picking a slot leaves that story character in place.

Open **Create a character**. The left mirror shows the whole outfit. The right mirror magnifies the face. Try different builds, skin tones, haircuts, hair colors, tops, accessories, bottoms, eye colors, face details and signature colors. **Shuffle look** keeps your name and trait.

| Action | Keyboard | Controller |
| --- | --- | --- |
| Choose a row | ↑ / ↓ | D-pad up / down |
| Preview a style | ← / → | D-pad left / right |
| Edit name | Enter, then ← / → for position and ↑ / ↓ for letters | A or Cross, then the D-pad |
| Keep your edits | Select **Save character** | A or Cross on **Save character** |
| Leave the editor without saving | Esc | B or Circle |

Your custom look appears in the F10 portrait and home scene. Editing the underlying 3D body, hair or face is outside this build. **Wardrobe** takes you to Player options. The separate [Mandy Love mod](mods-manager.md) handles Mandy's in-world outfits.

Your trait changes the cost of each shift. **Energizer** spends 18 energy instead of 25. **Foodie** uses 12 food instead of 18. **People person** spends 4 social instead of 10.

## Your first afternoon

![Vice Life career, home and daily activity menu](art/vice-life-today.png)

1. Pick a favorite street. Stop on foot at the address you want, open **Homes → Sunset Courts**, and confirm. You start with $1,450, so the $1,200 purchase leaves you $250.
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

## Find your place

![The illustrated Marina Lofts home listing](art/vice-life-homes.png)

Choose a spot you can revisit. Each illustrated home is a price tier you can assign to a real location. **Sunset Courts** costs $1,200, **Marina Lofts** $3,600 and **Palma House** $7,800. Your next address must be at least 80 m away from your other homes. Buying a spot records your location and unlocks Life activities there. It does not create a building, unlock doors or transfer story ownership.

You can set any owned home as your base for free. Stand within 30 m horizontally and 8 m vertically to use home activities. Open **Dream Garage** for the actual three-car display controls. Find a wide, clear outdoor area first.

## Your progress

Each confirmed change writes to `ram-assist\vice-life.txt` beside this title's `settings.ini`. The file holds the three portraits, wallets, addresses, needs, careers and any open shift. Back it up with the game closed. The Life wallet is separate from story money. The game itself can still autosave during play.

If Life says it's waiting for a location, load a playable character and check that the preview runner, matching `mods\ViceVisor.asi` and ViceHook are installed together. The menu rejects stale location data. If another program edits the Life file, relaunch after checking it. Vice Visor refuses to overwrite a changed or unreadable file.
