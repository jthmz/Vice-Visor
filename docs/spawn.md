# GTA 6 vehicles, motorcycles, wildlife and props for VODKA

Vice Visor adds a **vehicle spawner** and story controls to VODKA’s **F10** menu. In Grand Theft Auto VI offline story mode, choose a car, bike, civilian or prop, check the placement, then confirm. The plugin targets **Windows x64, story build 1.0.2.1 and ViceHook 0.9.0**. Bring your own game files.

[Garage and Movie cars](garage.md) · [All spawn categories](catalog.md) · [Windows installer](install.md)

**Joe Martin** · [Project](../README.md) · [Build and install](#install-the-story-plugin) · [Performance and benchmarking](vice-visor.md)

## Find a mod in F10

**Pin a result** with **Insert / RT / R2** while browsing search results. Left twice from All opens **Pinned**. Keep up to 32 shortcuts until the game closes. Press the same button to unpin. Opening a shortcut only navigates to the matching row or preview. Exact guest names, gestures, photos, garment colors and [styled outfits](f10-outfits.md) keep their individual selections. Unavailable rows stay hidden.

In this test build **Find in F10** searches the current catalog, installed electric rides, Player, World, Life and settings. **Locate** usually highlights the original row. An exact gesture or outfit match can open a review directly. Release the button and confirm separately to act.

| Action | Keyboard | Xbox | PlayStation controller on PC |
| --- | --- | --- | --- |
| Open Find while browsing | / | X on Spawn | Square on Spawn |
| Start typing | Type directly | Y | Triangle |
| Choose a letter | A–Z, 0–9 | D-pad, A | D-pad, Cross |
| Erase, clear or space while typing | Backspace, Delete, Space | X, LB, RB | Square, L1, R1 |
| Leave the keypad | — | B | Circle |
| Change section | Left or Right | D-pad left or right | D-pad left or right |
| Skip a screen of results | Page Up or Down | LB or RB | L1 or R1 |
| Locate the highlighted row | Enter | A | Cross |
| Leave Find | Esc | B | Circle |

Try **helmet**, **money**, **Light Bee**, **teleport** or **scene**. You can also type a model code. Finish or cancel any active edit, confirmation or ride request first. World now has [six saved weather and time slots](world-scenes.md).

Try `Raul` to select a name, then open **Story guest** to review it. Search for `hands up techno` to open that gesture directly. With Mandy active, `Mandy 02` and `Mandy leopard bikini` open the same photo review. Going back leaves your outfit unchanged.

**Recent models** · Open Find and press **Left** once from **All**. Recent lists up to ten different models confirmed by the Spawn catalog this session, newest first. A repeat moves to the top. Canceled or failed placements, Garage builds and E-Moto trials stay out. Type to narrow the list. **Locate** highlights the original row, where you can pin the model or review another placement. Restarting clears Recent.

## How to spawn a car in GTA 6 story mode

Start on foot in an open, level parking lot. Look at the direction your character is facing. Leave at least a car length of room. The menu uses the character's direction, which can differ from the camera.

1. Press **F10** or, with [controller support](vice-visor.md#controller-shortcuts) in 0.4.0 or later, hold **Menu ☰** or **Options** for about **0.6 seconds**. If you're on another page, press **S**, Xbox **X** or PlayStation **Square** to open **Spawn**.
2. Choose **Vehicles → Sports & supercars → Banshee**. Press **Enter**, **A** or **Cross** to open each row.
3. Check the placement, distance and seat. Press the same button again to send one request. **Esc**, **B** or **Circle** cancels. Holding the button cannot repeat the request.
4. Look at the result near the bottom of the panel. Close F10 and walk over to the car. If you prefer to get in automatically, change **After spawning a vehicle** to **Enter vehicle** before picking your next car.

**No route, timer or RAM preset is required.** The game supplies the stock models. A model can be refused, placed badly on a slope, or unavailable in a particular scene. Check the space yourself, especially near walls or traffic.

<a id="parking-several-vehicles-in-the-next-build"></a>

### Parking several vehicles

Leave **After spawning a vehicle** on **Stay on foot**. At the confirmation screen, press **Left / Right** for the side and **Up / Down** for distance. The D-pad works too. These changes apply to one ride. Confirming or backing out returns to your usual placement.

The plugin checks the spot for vehicles and people, then tries up to four nearby spaces. It also remembers successful placements for two seconds while the game registers them. If all five are blocked, **No clear space** means nothing was spawned. Try another direction or move to a bigger lot. The check cannot guarantee clearance from walls, long trailers or moving traffic. No existing vehicles are moved or removed.

**Queued** means the plugin has yet to pick up the request. **Loading** means the plugin is working on it. Wait for the result before choosing another car. Repeating an identical request during loading or within 0.6 seconds of a successful spawn keeps the original result. A different model, build or position can be requested as soon as the first one finishes.

![Vice Visor’s F10 Spawn menu showing vehicle count, placement, distance and seat controls](visor-menu.png)

*Menu preview from a test with a simulated plugin connection.*

## Which vehicles, NPCs and props can I spawn?

| Spawn | Pick from | Example |
| --- | ---: | --- |
| Vehicles | 206 in 0.4.4, 327 in the next build | Sports cars, classics, pickups and 17 motorcycles. [Next-build groups](catalog.md#find-a-ride) include aircraft, boats and emergency vehicles. |
| E-Moto | 4 conversions | Light Bee X and Volta 72 on the Sanchez, Ultra Bee and Ember MX on the Manchez |
| Wildlife | 32 | American alligator, Bengal tiger, raccoon, flamingo and Maltese |
| Civilian NPCs | 36 | A barista, a motocross racer or a [nightlife look](catalog.md#civilian-npcs) |
| Props | 12 | A bench, suitcase or street sign |

**Looking for the Surrons?** In 0.4.4, open [**F10 → Spawn → E-Moto**](e-moto.md#ride-in-regular-play-or-mandy-mode) below **Movie bikes**. Pick **Light Bee X** or **Ultra Bee** and choose **Spawn parked**. Keep the bike in view, then select **Ride this bike → Confirm & mount**. To change rides, get off and choose **Restore original** first. All four electric models come with regular Play and work in Mandy mode.

**Looking for the standing scooter?** On foot, open **F10 → Spawn → Vehicles → Bicycles & scooters → FAN-E**. Confirm placement and get on. It starts with standard power. The **Boomazoom scooter** in the same list is the seated model.

**Experimental 72V mode** needs a matching runner and plugin from 0.4.1 or later. While riding the FAN-E, open **F10 → Vehicle → FAN-E scooter / 72V → On / 68 mph target**. Close F10 and wait briefly in third person on level pavement for the wider deck. It sits over the original footboard, which can still show through. Roll straight and hold at least three-quarters throttle. **F9** shows actual speed. Braking, turning or leaving the ground pauses the assist. Dismounting ends it. [See how the target, deck and previous tune work](garage.md#fan-e-scooter-72v).

**Want the Skyline-inspired finish?** Open **Movie cars → Skyline / Silver Rush**. Pick **Spawn this build** to review its placement, or save it with **Add to Garage**. Press **V** on a compatible vehicle for the studio. [Browse the Garage](garage.md).

**Check the build in F10, then drive with F9.** The earlier 0.3.1 release uses **Quick 5x** acceleration and **Headlights → On** for all 12 movie presets. From 0.4.0, choose [Movie bikes](garage.md#movie-cars-and-night-rides) for the Manchez, Sanchez and Enduro supermotos at **Sport 2x**, or the Carbon RS at **Quick 5x**. You can spawn one parked and climb in later. F9 shows the game's speed reading in mph and km/h alongside the active power multiplier when you're driving. [Compare acceleration settings](garage.md#how-to-check-your-acceleration-with-f9).

**Wildlife** · Stand on foot facing open, level ground. Try **F10 → Spawn → Wildlife → Wild mammals → Polar bear**. Choose **Ahead** and confirm once. [See all 32 animals and how older polar bear favorites work](catalog.md#wildlife).

**Animal Storm** · From the first Wildlife group, press **Up**, then **Enter / A**. Try two small animals on a clear shop floor for 15 seconds. **Start Animal Storm** opens a review. Confirm again to send the request. **Stop & clear** ends this wave. To place one small animal 2.5 meters away without the timer, use **Single nearby**. [Check spacing and all six mixes](animal-storm.md).

### What if I hear the animal but can't see it?

Check the F10 status before trying again. For a regular Wildlife pick, Vice Visor gives the game about four seconds to load the selected animal before requesting a single spawn. Once the game creates an animal or civilian, the plugin asks the game to show it and checks visibility and readiness to draw for up to two seconds.

| F10 status | What to do |
| --- | --- |
| **Animal model unavailable on this game build** | Pick another animal. The game didn't recognize this model as a character. |
| **Animal model still loading** | Give the game a moment, then try again. Vice Visor stopped before requesting a spawn. |
| **Visibility unconfirmed** | Look around first. The game created the animal and it may appear late. Vice Visor won't create a second one automatically. |
| **Spawned** | Both visibility checks passed. Look in the direction your character was facing. The animal may have moved behind you or underwater. |

For troubleshooting, find the **wildlife** and **ped model** lines with the same request number in `mods\ViceHook.log` beside the runner. The first records the wait time, whether the model loaded and whether the game recognized it as a character. The second records the visibility checks. A count of zero means the request stopped before that step. Share only those two lines if needed.

On a slope, Vice Visor checks for nearby ground at the chosen spot to keep small animals above the terrain. If the game cannot find the surface or reports a height difference of 4 meters or more, the original position is kept. Flat open ground works best.

A new animal or civilian turns to face you. Vice Visor asks the game to keep your eight most recent ones in the world. When you spawn a ninth, the oldest returns to the game's normal cleanup.

### Shuffle a civilian look

Open **Spawn → Civilian NPCs**, choose a group, then **Shuffle look**. You see a preset name before you commit. Back out and roll again for another look, or press Enter or A to place that civilian. The game supplies the entire appearance. This leaves your player alone and gives no separate control over hair or makeup.

An NPC is a person controlled by the game. A prop is an object you place in the scene. Picking a person adds a civilian and leaves your character alone. The [full catalog](../crates/larp-hle/src/settings/menu/spawn/catalog.rs) lists model names and keys.

Press **F** or controller **Y** on a model to pin it to **Spawn favorites**. A star marks saved models. The list is kept beside your settings in `ram-assist/spawn-favorites.txt`. You can browse and pin even if the plugin is missing. **Placement** offers ahead, left or right. **Distance** offers 5, 8 or 12 meters. These choices last for the session.

## Leonida road trips

Leonida has six regions, and each one looks best in its own light. **Spawn → Leonida road trips** sits just above **Vice Life**. Press **Up** twice from Vehicles to reach it. Open a region and choose a scene.

1. Choose **Set the scene** and confirm. The clock and weather change together. The status line reads **Sent to game** with the scene's name once both have gone through.
2. Pick a model below it and confirm the placement, exactly as you would from the full catalog. **F / Y** pins it to Spawn favorites.

| Region | Scene | Clock and weather | On the shelf |
| --- | --- | --- | --- |
| Vice City | Vice City neon | 22:00, Clear | Itali RSX, Thrax, Banshee, Cypher, a tourist, a hotel valet and a suitcase |
| Leonida Keys | Keys golden hour | 18:00, Sunny | Manana, Coquette, Cruiser, a beach local, a cooler, a beach ball and a bodyboard |
| Grassrivers | Grassrivers fog | 06:00, Fog | Rebel, Bison, Rancher, Sanchez and a cardboard sign |
| Port Gellhorn | Port Gellhorn storm | 20:00, Thunderstorm | Dominator, Ruiner, Buccaneer, Bobcat XL, a dock worker and a street bench |
| Ambrosia | Ambrosia haze | 14:00, Mixed | Contender, Deviant, Phoenix, Enduro and a delivery driver |
| Mount Kalaga | Kalaga dawn | 07:00, Clear | Granger, Toros, Scorcher, BMX, a cyclist and a garden bench |

**A trip never moves you.** A scene dresses the street you are standing on, so drive to the region first, or enjoy a Port Gellhorn storm over Vice City. The pairings are my own picks from the existing catalog. No extra models are involved.

The six scenes are also together under **World → Leonida scene**. To go back, choose **World → Weather → Automatic**. The clock keeps running from the scene's hour. If the game refuses the clock, the weather is left alone and the status line shows the reason.

On the Windows development build, [**World → My scenes**](world-scenes.md) lets you save six custom combinations of hour and weather. You can review, copy or change a scene before applying it.

## Thunderstorms

**Windows development build · VODKA 0.8.1.** These choices need the matching runner and Vice Visor plugin. Start outdoors in offline free roam.

1. Open **F10 → World → Weather**. On a controller, hold Menu or Options to open Vice Visor.
2. Choose **Heavy rain** for a wet drive or **Thunderstorm** for the game's storm. **Lightning flashes** can occur in storms.
3. For stronger weather, press Left from **Automatic** to highlight **Max thunderstorm**. Confirm with A, Cross or Enter. This adds gale wind and drives the falling rain effect to 100% when VODKA confirms a wet sky and rain correction is available. Extra lightning follows the game clock, with at least nine seconds between additional strikes. Back cancels before activation.
4. Choose **Automatic** to stop the extra effects and return weather to the story. The clock keeps running. Switching directly to a milder sky also stops the added wind and flashes.

**If the sky changes but rain is missing**, check **F10 → HDR & FX → Rain Fix override (F10)**. Default lets the wet presets request rain while active. Off explicitly disables Vice Visor’s rain correction. The plugin checks that the game accepted the sky. Individual raindrops can still depend on the renderer. Missions and cutscenes take priority.

The weather flags and type names follow Kerosene’s [weather research](https://kerosene.gg/research/world/weather/) and [type catalog](https://kerosene.gg/research/database/weather/). The rain setting uses VODKA’s existing free-roam rain correction, credited in [rain.rs](../apps/larp/src/rain.rs).

## Teleport

The travel shortcuts were inspired by Leonida Menu. Vice Visor implements them independently with its own Windows plugin and landing checks.

**Experimental on Windows since 0.4.1** · Requires a matching runner and Vice Visor plugin. Start in offline free roam with a backed-up save. Close the editor. If a custom electric bike is still parked, choose **Restore original** in its bike menu before teleporting.

### Current objective

**Undo last trip** in the test build retraces up to ten confirmed trips on foot, one departure at a time. The game checks the ground again. A blocked or unconfirmed return keeps that entry. Undo leaves your pins, queued stops and both Return points alone. History belongs to the current character and session.

In the test build, **F10 → World → Teleport → Current objective** uses the end of the game's active objective GPS route. A map icon or an instruction on screen may have no route. For a pin you placed yourself, choose **Map waypoint**.

When parked in the driver’s seat, **Driving** shows the straight-line distance if the game exposes a complete route. This is a preview only. Some tasks, including the Schafter delivery in Meet Raul, replace the destination with a prompt to return to the car when you step out. Follow those routes in the required vehicle. Vice Visor checks the current route again before every jump.

Stand still outdoors on foot. Press **Enter / A / Cross** once to review and again to confirm. Vice Visor looks for a clear, dry landing within seven meters of the route's end. It also checks the height against the route to avoid landing under a bridge. A missing or changing route, uncertain level or unloaded ground can prevent a jump.

Each request follows one route. Your waypoint and queued stops stay intact. The game decides when an objective is complete and which route comes next. Jumping past an encounter or leaving a required vehicle behind can interrupt a mission. Keep automatic jumps off during missions.

### Next objective and current location

From **Map waypoint**, press **Up** once for **Next objective** or twice for **Current objective**. Confirm **Next objective** on foot in free roam to watch for a different GPS destination for up to two minutes. The new endpoint must be at least 15 meters from the previous one. Stand still for one second when the route appears. The watch makes one attempt. **Stop auto jump**, opening the map or losing focus cancels it. If map tracking is unavailable, use **Current objective** manually.

Route height must agree with the measured floor to within three meters. A route reporting zero elevation is treated as missing height. That can also reject a real destination at sea level. Set your own map pin on an open street nearby if that happens.

**Current location** shows recent X, Y and Z coordinates in meters with travel guidance. Selecting this line cannot save a pin or move you. Use **Mark this spot** to keep a pin for the session.

### Nearby places

In the Windows test build, highlight **F10 → World → Teleport → Current location** and press **V / RT / R2** for **Nearby places**. Press **F / Y / Triangle** to open **City directory**. Both lists are read-only. Browsing leaves your character, map marker, route and Benchmark timer alone.

| Action | Keyboard | Xbox | PlayStation controller on PC |
| --- | --- | --- | --- |
| Browse places | Up / Down | D-pad up / down | D-pad up / down |
| Switch between Nearby places and City directory | F | Y | Triangle |
| Change source in Nearby or category in the directory | Left / Right | D-pad left / right | D-pad left / right |
| Sort by distance and select the nearest | Enter | A | Cross |
| Start or stop the city compass | V | RT | R2 |
| Return to Current location | Esc | B | Circle |

**Follow a place on foot or by vehicle.** Highlight a listing and press **V / RT / R2**, then close F10. The top-right compass shows its name, straight-line distance and direction for up to 15 minutes. It leaves your GPS route and map marker alone. Walks and jobs take priority in that corner. If the position signal drops, the compass waits for a fresh reading. Distance alone cannot confirm access to a building or floor.

To stop tracking, press **V / RT / R2** in either list, even on a different row. Press it again to track the new selection. Use this when a jump is refused or you want to drive the route yourself.

With a live story position, distances and compass directions update as you move. The highlighted place stays selected until you browse, change the filter or refresh the sort. If Nearby shows **No live position** or the directory shows districts in place of distances, wait for a fresh reading and press **Enter / A / Cross** to find the nearest place in the current filter.

In **Nearby places**, choose **Vice Life** for the waterfront approach, both ends of Rivo Bridge and the Vice City Heights entrance. **Hotels** shows seven surveyed entrances. To add your own places, use [Benchmark → Reload checkpoints](vice-visor.md#give-the-stops-names), then reopen the list. **Local**, **Kerosene** and **WorldSmith** appear when those sources have usable points. The numbers match the Benchmark list.

#### City directory

Browse 1,410 places across 12 categories. To find the closest hotel, switch to **Hotels & Motels** and press **Enter / A / Cross**. Distances are straight lines across the map. The [community map positions](../third-party/kerosene/NOTICE.md) are approximate and give no floor or entrance information.

To find a specific place, open [Find in F10](#find-a-mod-in-f10) and select **Travel**. Search by ID, name, district, area or short category such as `Lodging`.

1. Type `L1199` or `Big Day`. The motel also has a separate jump row, so highlight the **Big Day Motel** result marked **L1199** and **read only**.
2. To keep this exact listing in **Pinned** for the session, press **Insert / RT / R2** in Find. This saves a shortcut without placing a waypoint.
3. Press **Enter / A / Cross** to locate the motel in the directory. Check for **Ambrosia** in the details. Press **F / Y / Triangle** to return to Nearby or **Esc / B / Circle** to go straight back to Current location.

#### Named jumps

For a jump, use the 11 separate rows after **Undo last trip** in **World → Teleport**. The four street landmarks and seven surveyed hotel entrances also appear in Find. Try `hotels`, `Ocean Beach` or `Port Gellhorn`. Stand still outdoors on foot, stop auto jump and confirm the destination. A clear path near the entrance is required. Building access depends on the story.

The hotel entrance coordinates come from [Kerosene’s 0.14.1-alpha map survey](https://github.com/ACDevkit/Kerosene/blob/v0.14.1-alpha/data/locations_surveyed.txt) by ACDevkit and contributors, under the [MIT license](../third-party/kerosene/LICENSE).

### Map waypoint and return trips

1. Stand still on foot outdoors on level ground. On the game map, set a waypoint on a nearby open street. Close the map.
2. Open **F10 → World → Teleport → Map waypoint**. Press **Enter / A / Cross** to review, then press again to confirm. **Esc / B / Circle** cancels the review. Vehicles stay behind.
3. Stay still while Vice Visor checks for a walkable spot within seven meters of the waypoint. A distant street may need more scenery than the game can load from your position. If the check fails, choose a closer street.
4. Choose **Return** to go back. After another successful jump, Return points to the place you just left.

**New in the test build** · Choose **Teleport forward** to move eight meters in the direction your character faces. Stand still on foot and face open ground away from traffic. The plugin checks the center and four edges of the landing twice. If the spot stays blocked, the jump stops there without moving you or changing your route.

**Return to start** remembers where you stood before the first successful jump of this session. Even after eight stops, you can go straight back if the original ground is clear and loaded. Choose **Return** afterward to revisit the stop you just left. Loading a save or changing characters clears both return points.

**Mark this spot** saves your position and the ground height under your feet. **Go to my pin** can bring you back to that spot even if the game has no pedestrian path there. You can change the map waypoint without losing the pin. Marking a new spot replaces the old pin. Changing characters, loading a save or closing the game can clear both the pin and Return.

**Home, Meetup and Stunt pins** · Keep three more places during the same session. Stand still outdoors on foot and choose **Save Stunt pin** to mark where you are, then **Go to Stunt pin** when you want to return. Confirm each action separately. F10 checks the ground again before moving you. Changing characters, loading a save or exiting clears all three. The Home label works anywhere and has no effect on Vice Life property or money. For a repeat jump with the same heading, use **Mark jump run-up** instead.

**Roadside stops** · When the game has no pedestrian path to a marker within 90 meters, Vice Visor looks for a dry, level patch off the road near your elevation. It checks the center and four edges of that patch and requires two matching readings before moving you. For a long trip, try shorter hops along an open street.

### Jump when I close the map

1. Stand still outside in offline free roam. Choose **World → Teleport → Jump on next marker**. Confirm, then close Vice Visor.
2. Open the game map. Put a **new** destination on a nearby street and close the map. Stay still for a moment. An unchanged marker does nothing.
3. The one-use option expires after two minutes or one attempt. **Every new marker** stays on for later map visits until you choose **Stop auto jump**, leave the session, change character, start a bike trial or lose focus. A rejected landing will not automatically retry.

If you see **Map tracking unavailable**, use **Map waypoint** manually after closing the map. The automatic options need the matching Windows runner with map input support. They start off and are never saved. End automatic travel before starting a mission or opening the wardrobe.

<a id="visit-several-objectives-in-order"></a>

### Queue your own map stops

In free roam, place your marker beside a point of interest, close the map and choose **Queue map stop**. Repeat in the order you want to visit, up to eight stops. Keep automatic travel off while planning.

**Next stop** visits the first remaining marker. If you arrive or are already there, the next one moves to the front. A failed landing leaves the queue intact. Walk closer or choose **Clear stops** to start over. Your separate saved pin and Return point are unaffected by clearing the queue. Loading a save or changing characters clears the route.

The plugin checks the gameplay camera, visibility, movement, water, slope, collision, interiors and occupied space. Those checks cannot identify every mission or guarantee a clear landing. If arrival is unconfirmed, check your position before trying again.

## Vehicle customization, weather and player controls

**Left / Right** and the controller shoulders switch tabs while browsing. **Up / Down** selects a row. Use **Enter / A** to review a choice, arrows to change it and **Enter / A** again to confirm. Back out with **Esc / B**.

| Tab | What you can do |
| --- | --- |
| **Garage** | Press **G** to open saved builds, Movie cars and themes. **Q** recalls the last vehicle from the current session. |
| **Vehicle** | Take the driver's seat to repair, wash, change paint, tint, neon or rims, set headlights or change acceleration. Try a newly spawned vehicle first. An owned vehicle can keep cosmetic changes. |
| **World** | Set the hour, select weather or choose Automatic to clear the override. **Match my clock** uses your PC’s hour. **Leonida scene** sets clock and weather together. **Street profile** opens Drive for crowd and traffic controls. The test build also has [Photo clock](#player-and-photo-controls) and [Nearby places](#nearby-places). |
| **Player** | Set [God Mode, health and armor](#god-mode-health-and-armor) or adjust movement on foot. Freshen up removes dirt, wetness and stains. With the Mandy Love mod installed, [play as Mandy](#play-as-mandy-in-place-of-lucia) and choose her outfit. |
| **Favorites** | **Home** opens pinned settings. Model favorites live under Spawn. Guest and gesture pins stay in [Player](#story-guests-and-character-switching) for the session. |
| **Performance** | **P** opens picture settings. **R** jumps straight to [RAM Assist](ram-assist-explained.md). **F9** cycles through [live stats and frame times](vice-visor.md#how-to-show-fps-ram-and-vram-in-game). |
| **Benchmark** | **End** opens the optional stopwatch, splits and saved checkpoints. |
| **Drive, Controls, Labs** | Existing keyboard driving, auto-centering, bindings and advanced settings remain available. |

**From 0.4.0**, **Vehicle → Inspect this ride** reads the current vehicle and its fitted parts from the driver's seat. **Vehicle → Nitrous** offers a double-tap boost and a separate kit on supported vehicles. The [power and parts guide](garage.md#power-nitrous-and-shop-parts) explains what the 1×–10× choices mean and how to check measured speed in F9.

**Acceleration** pauses when you get out and resumes when you drive that ride again. Choose **Vehicle → Acceleration → Normal 1x** to clear that tune. **Bike CVT** has its own Off choice. Both Bike CVT and FAN-E 72V end on dismount. **Movement** on foot ends when you enter a vehicle or switch characters. **Sent to game** means the game received a request. Story scenes can override it.

**Tires missing on a saved car?** Spawn a fresh copy after updating. Older numbered wheel sets are ignored so the game keeps its factory wheel positions. **Rims** still changes the look. [Read the wheel fix](garage.md#why-did-my-tires-disappear).

## God Mode, health and armor

![F10 with God Mode on, using a simulated plugin response](f10-player.png)

Open **F10 → Player** with a playable character in offline story mode. Press **Enter / A** once to toggle God Mode. For the other rows, press again to confirm.

| Choice | What to expect |
| --- | --- |
| **God Mode** | Check for **On** to confirm damage protection for your current character. Toggle it off, switch characters or restart to end it. |
| **Restore health** | Refills the current character's health once. |
| **Restore armor** | Refills armor you're already wearing. Equip a vest first. |
| **Refill both** | Restores health and refills any equipped armor. Without a vest, you still get the health refill. |
| **Drop health kit** | Stand on foot facing an open spot. A mint cross marks the kit 3 meters ahead. Walk over it when injured. It lasts up to two minutes. Dropping a new kit replaces the last one. |

## Add story cash

In builds after 0.4.4 with the matching story plugin, open **F10 → Player → Add story cash**, just below God Mode. Use a backup save first. Once you have control in offline story mode, press **Enter / A / Cross** to review, then confirm **Run cash cheat once** or cancel with **Esc / B / Circle**.

**Both carried cash and BuckMe can change.** In a VODKA 0.7.6 test with Jason in Mandy mode, one confirmation took his cash from $15 to $20,000 and his BuckMe account from $676 to $100,000. These were the ending balances. Check both numbers on the HUD before saving.

Vice Visor calls [ViceHook's story cash helper](https://github.com/0x000NULL/vicehook/blob/v0.9.0/sdk/inc/main.h#L108-L112) once. **Cash cheat ran** means the cheat executed. The game determines the payout. Repeated requests within two seconds are blocked.

On 0.4.4 with ViceHook 0.9.0, you can also use the [native console](https://github.com/0x000NULL/vicehook/blob/v0.9.0/README.md#native-console). Press the backtick key left of 1, type `cash` and press Enter. This runs the cheat immediately.

Both changes can carry into a story save. To fund a resident's home or meals without changing either story balance, use [Life → Add Life money](vice-life.md#add-spending-money).

## Ammo and weapon sets

Open **F10 → Player** in offline story mode. These actions need a matching runner and story plugin. Try them on a separate save first. Inventory changes may persist when you save. These controls have been tested offline with simulated game responses.

**Refill all ammo** checks the items you already own in the supported in-game catalog. Confirm **Fill all reserves** to top up each shared reserve once. It keeps your selection and checks the counts afterward. An unsupported item or a reserve the game refuses to change can leave the refill incomplete.

**Refill ammo** requests one refill for your current in-game selection. Choose the item in the game first, open the row, then confirm **Refill once**. The game decides how much to add. A full or unsupported selection can decline the request.

**Weapon sets** opens a preview. Use **Left / Right** or the D-pad to browse. Check the three items, then confirm with **Enter / A** or cancel with **Esc / B**. The original four choices are **Neon Strip**, **Bayfront**, **Dust County** and **Beach Day**.

Version **0.4.0** expands the offline catalog to 12 sets and remembers the last submitted selection until you restart. The eight new choices are **Explosives**, **Ocean Drive**, **After Hours**, **Little Havana**, **High Tide**, **Night Market**, **Starfall** and **Sunset Run**. They require the matching runner and plugin. The game can decline individual items. A result such as **2 of 3 confirmed** reports the latest inventory check, including items already owned.

Vice Visor requests only missing items. The game decides which items stay in your inventory. If the first check is incomplete, the next plugin checks again for a short time without repeating the request. If a set is partial or interrupted, check your inventory before retrying. The plugin stops if your character changes.

The [inventory plugin](../plugins/vice-visor/loadouts.hpp) uses game item identifiers from the [ViceHook 0.9.0 catalog](https://github.com/0x000NULL/vicehook/blob/v0.9.0/menu/weaponlist.h) under the [MIT license](../third-party/vicehook/LICENSE).

## Story guests and character switching

**Shuffle the cast.** In **Story guest** or the separate **Play as guest** preview, use **V / RT / R2** to highlight a different name. Press **F / Y / Triangle** on two or more names to limit shuffling to that shortlist for this session. Press it again to unpin a name. Release the buttons and confirm separately to invite or try the highlighted guest.

In the test build, stand still on foot in an open spot in free roam. End any bike trial first. Open **F10 → Player**.

- **Story guest** · Press **Enter / A / Cross** to see a name. **Left / Right** browses all 32 guests. Confirm again to invite one walking companion or replace your current guest. You keep playing your lead. Some models may be unavailable in the current scene. The Mandy slot can look like Lucia.
- **Pin guest names** · While choosing a name, press **F / Y / Triangle** to pin or unpin it. Try pinning Cal and Raul. **Up / Down** jumps between your pins in cast order. Pins survive closing F10 and clear when you restart the game. Browsing pins never sends an invitation.
- **Guest commands** · Check your guest’s name and distance, ask them to follow or wait, or choose **Regroup** to ask them to walk closer.
- **Guest gestures** · **Left / Right** browses 12 actions. **Up** shuffles the preview, skipping the current choice and the previous shuffle. **F / Y / Triangle** pins one gesture for this session. Press again on that gesture to unpin it. **Down** or reopening the chooser recalls your pin. Confirm separately to request up to eight seconds of movement from the invited guest. The game decides which actions play. Choose **Guest commands → Follow** to resume walking.
- **Dismiss guest** · Select the row and confirm to send your temporary guest away. Getting into a vehicle, switching characters or moving more than 60 meters apart can also end the visit.
- **Switch character** · Stand clear of interactions. Press **Enter / A / Cross** to review, press again to confirm, then release the controls. Vice Visor asks the game's Partner menu to switch between Jason and Lucia, or Jason and Mandy when Mandy Love is active. The game decides whether your partner is available.

### Player and photo controls

**Player → Player stats** reads health, equipped armor and stars. **Wanted level** opens on a read-only check. Choose Clear or a level from one to six and confirm to make one request. Story rules can limit the result.

**World → Photo clock** opens on a status check. Choose **Hold for photos** in free roam to keep the current light for up to ten minutes while characters can still move. Seconds may drift slightly. **Resume clock** ends the hold early. Setting another hour or leaving free roam can also end it.

### Try a guest in a separate test profile

The **Play as guest** and **Return to lead** rows appear only in a separate offline preview launched with `VICE_VISOR_CAST_PREVIEW=1`. Keep a disposable copy of your saves. The preview changes who you control. Story scripts and phone contacts can assume you are playing a protagonist. Avoid the phone, missions, weapons, vehicles and saving during a trial.

While unarmed and standing still in free roam, choose **Play as guest**. Left and Right browse the 32 names. Up and Down cycle your Story guest pins. Confirm a name to invite or replace your companion and request control. To use the guest you already invited, stay within eight meters and choose **Invited guest**.

Close F10 and walk a few steps. The lead stays behind. The plugin requests a return after 15 seconds, if you move more than 15 meters from the lead or if it detects a conflict. To finish earlier, open F10 and confirm **Return to lead**. Check that you can move as the original character. If the return fails, retry **Return to lead** or close the disposable session without saving.

### Change clothes without starting a new character

In the Mandy profile, highlight **F10 → Life → Change clothes**. **F / Y / Triangle** opens Mandy’s store clothes. **Enter / A / Cross** opens Jason’s. **V / RT / R2** opens a separate review of **Own + game gear**, which Mandy needs to wear store clothes. These shortcuts leave you in control of the current character.

As Jason, use **Left / Right** on **Jason's outfit** to browse 36 combinations. Press **F / Y / Triangle** to test the three pieces on a copy, or **Enter / A / Cross** to wear them. A successful check means the game accepted the pieces. Look for gaps and overlaps before saving. **Restore starting outfit** works until you switch characters or reload.

For Mandy and Jason, see [how to search store colors, shuffle individual pieces and save outfits](mods-manager.md#change-clothes-in-mandy-mode).

In the full wardrobe profile, **F / Y / Triangle** on **Change clothes** opens saved outfits on matching editors. If the shortcut is missing, open Clothes and move two sections to Outfits.

### Try new colors on the same outfit

In the test build, open **More store items** in Mandy’s or Jason’s wardrobe. The **Random outfit** row inside this store has two actions. **Enter / A / Cross** picks new pieces. **F / Y / Triangle** keeps the same products and previews other available colors.

1. Choose a category, item and color. Use **Add to outfit** for each piece you want to include. To keep your shoes unchanged, press **F / Y / Triangle** on **Shoes**. The same lock works on **Top** and **Bottoms**.
2. Highlight **Random outfit** and press **F / Y / Triangle**. On **Keep these colors?**, read the three colors. Press the same button to try another combination. Locked slots and pieces with only one color stay put.
3. Press **Esc / B / Circle** to discard the colors, or **Enter / A / Cross** to keep them in the preview. Keeping them takes you to **Wear outfit**. Your character’s clothes and saved outfits are still unchanged.
4. On **Wear outfit**, press **F / Y / Triangle** to check the set on a copy. **Enter / A / Cross** wears it on the matching character. **V / RT / R2** opens saved outfits. Inspect the fit and use **Restore starting outfit** before saving your game.

Locks last for the session and are separate for Mandy and Jason. They affect both actions on **Random outfit**. Manual edits and loading a saved preview can still replace a locked piece. Accessories are worn separately.

## Play as Mandy in place of Lucia

**One-click setup** is available in [Vice Visor Mods](mods-manager.md). Close VODKA, choose **Mods Manager → Characters → Install Mandy Love** and start the game when you see **Installed** and **Enabled**. The manager backs up saves first. The PowerShell steps below cover manual installs.

Vice Visor gives you an in-game switch for [Mandy Love](https://github.com/UnrisenWeaver/mandy-love-vodka), a separate GPL-3.0-or-later mod maintained by DeathWeaver and built from the [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory. That mod shows Mandy wherever the game shows Lucia during play, in missions and in cutscenes. Jason stays Jason and voices do not change. It targets Xbox build 1.0.2.1 only.

**Close VODKA and back up your saves first.** Mandy Love runs third-party native code on your PC. Use it only with Xbox build 1.0.2.1. Disable any other character swap mod before proceeding.

From the Vice Visor source folder, run the [optional PowerShell helper](../scripts/Install-ViceVisorMandy.ps1). The first command checks the same location as the desktop shortcut without downloading anything. It chooses the private runtime when `%LOCALAPPDATA%\ViceVisor\runtime\vice-visor-local.txt` exists as a file and otherwise uses Americas Launcher. If the displayed path is correct and you want to install the plugin, run the second command.

```powershell
.\scripts\Install-ViceVisorMandy.ps1
.\scripts\Install-ViceVisorMandy.ps1 -AcceptNativeMod
```

For another installation, add `-RunnerPath 'D:\VODKA\vodka.exe'` to both commands, using your actual path. The helper downloads only `mandy-love.asi` from [the pinned Mandy Love revision](https://github.com/UnrisenWeaver/mandy-love-vodka/tree/e72b195ef71d8f527fcd70b20117cdd44d3de22b). It checks SHA-256 before placing the file in `mods` beside `vodka.exe`. It leaves existing files, settings and saves alone. If it finds a conflicting swap file, check that mod's removal instructions before continuing.

Enable native mods and Mandy Love on the launcher's **Mods** page. Start VODKA once so the plugin creates `protagonist-swap.ini` beside itself. Open **F10 → Player → Play Lucia as** and select **Mandy**. To keep your original save, use a new slot when saving the change.

| Row | Choices | What it changes in `protagonist-swap.ini` |
| --- | --- | --- |
| **Play Lucia as** | Lucia, Mandy | `mod = off` for Lucia. `mod = on` and `lucia = mandy` for Mandy. |
| **Mandy's outfit** | Outfit 1 to 9 | `lucia_look`, from 0 to 8 |
| **Mandy wears** (ride test build) | Lucia's wardrobe, Own + game gear, Fixed outfit | `wardrobe` and `lucia_clothes` together |
| **Beachwear** (0.4.0 and later) | [02 Leopard bikini, 05 Red wrap + shorts, 08 Pink bikini top + shorts](mods-manager.md#beachwear) | `lucia_look` only, set to 1, 4 or 7 |
| **Streetwear** (ride test build) | [01 Knotted tank, 07 Grey cami + denim, 09 Orange tie tee](mods-manager.md#mandys-f10-gallery) | `lucia_look` only, set to 0, 6 or 8 |
| **Activewear** (ride test build) | [03 Ribbed tank, 04 Clay crop tee, 06 Blue hoodie set](mods-manager.md#mandys-f10-gallery) | `lucia_look` only, set to 2, 3 or 5 |

**Shuffle Mandy outfit** picks a different preset for review. Confirm to save it. The shuffle uses the same setting as **Mandy's outfit**.

**F10 → Player → Undo character settings** shows your previous Lucia or Mandy setting. Review the value and confirm to undo the most recent change in Player. You get one undo per change during this session. If another editor changed `protagonist-swap.ini`, Undo leaves it alone. Reload your save if the character still looks the same. Jason’s outfit restore and story saves are separate.

The mod rereads its file every second, so a choice applies without a restart. **After switching character or wardrobe, save your game and load that save once.** The mod's author asks for this so the game's wardrobe follows the change. Before removing the mod for good, follow the removal steps in its README, which start with switching back to Lucia here.

**Not installed** means Vice Visor couldn't find a usable Mandy Love setup. Check that native mods are enabled (`LARP_NO_MODS=1` disables them). Vice Visor looks for `mandy-love.asi` in `LARP_MODS_DIR` first, then in `mods` beside `vodka.exe`. Only the first copy counts. Its own folder must contain a readable `protagonist-swap.ini` file of 64 KiB or less. These rows work without the story plugin or ViceHook.

Vice Visor preserves comments and unrelated settings. If your file uses the older `look` spelling for `lucia_look`, the outfit choice updates both spellings wherever they appear. If the file moves or changes while you're choosing, open the row again to review the latest settings before saving.

The install check verifies the plugin file. To check the actual swap, load a scene as Lucia and look for Mandy. If the model stays the same, check `protagonist-swap.log` beside the plugin and consult [Mandy Love's notes](https://github.com/UnrisenWeaver/mandy-love-vodka). Avoid running the full Protagonist Swap Mod or another character editor alongside it.

### Helmets with Mandy

Start on a regular motorcycle and get on normally. In the **Mandy** profile, check **Pause → Settings → Gameplay → Auto Equip Helmet**. To try it manually, close F10, hold **LB** and tap **RB** (PlayStation **L1** then **R1**). Choose **Items → Headgear → Helmet** and follow the prompt. On keyboard use your Loadout and Items bindings. See the [in-game helmet guide](https://allthings.how/gta-6-helmets/). Some vehicles may have different equipment.

If the helmet disappears when the outfit refreshes, the ride test build has a new option under **F10 → Player → Mandy wears**. Back up your save before trying it. No option changes the game's Auto Equip Helmet preference.

| Choice | What Mandy can wear |
| --- | --- |
| **Fixed outfit** | Keeps the preset, with shops and barber off. This is the starting mode on a fresh Mandy profile. |
| **Own + game gear** | Keeps Mandy's preset as the base and lets the game apply compatible gear, shops and barber changes. Lucia's story clothing stays off. |
| **Lucia's wardrobe** | Also lets the mod apply Lucia's story and saved clothes to Mandy. |

Confirm once to change modes. Check her face and clothes before saving. If they look right, use a spare slot and reload once. If pieces go missing, return to **Fixed outfit** and reload your known-good save. The [mod's outfit rules](https://github.com/UnrisenWeaver/mandy-love-vodka/blob/e72b195ef71d8f527fcd70b20117cdd44d3de22b/source/src/wears.rs#L720-L792) distinguish whole outfits from individual accessories. Whether a particular helmet stays visible still needs checking in game.

## Install the story plugin

The Windows x64 game integration targets **offline story build 1.0.2.1** and **ViceHook 0.9.0**. Make a backup of saves you care about before trying mods. Native plugins run with the same user permissions as the game. Use the [official ViceHook release](https://github.com/0x000NULL/vicehook/releases/tag/v0.9.0). The settings menu, route timer and RAM cache work independently of the plugin.

If you already use Americas Launcher with the supported ViceHook runtime, follow the [one-click setup](install.md). To build the plugin manually, use the following steps.

1. [Build this fork's executable](../README.md#build-this-fork). From the project root in PowerShell, run `.\scripts\build-vice-visor-plugin.ps1`. It uses the installed Visual Studio x64 C++ tools and downloads the SDK headers and import library, then checks their hashes before use. To use the release ZIP's SDK offline, add `-SdkDir C:\path\to\SDK`.
2. Compare the SHA-256 from `Get-FileHash .\ViceHook-0.9.0-windows-x64.zip` with the release digest. The ZIP used here was `3816da41e86a65f8e4149c56a2b759e54ff674dae5b39995fd063743f2fd771f`.
3. Close the game. Place **only** the ZIP's `bin\ViceHook.dll` and your built `target\vice-visor\ViceVisor.asi` in `mods` beside the custom `vodka.exe`. You do not need ViceMenu or the global installer. Check that your launcher permits native mods.
4. Start your offline game and open **F10** in free play. To disable the integration, close the game and move the ASI outside the mods folder. Remove the host only if no other plugins use it.

## Why is the F10 spawn menu missing or offline?

**F10 opens the standard settings menu.** Check which `vodka.exe` your launcher starts. The custom runner supplies the Spawn tab. Installing the plugin files alone won't add it to a stock build. [Build and launch the Vice Visor runner](../README.md#build-this-fork) before checking the plugin.

**Spawn appears, but nothing happens.** Read the status line after confirming the model. You can browse the catalog before the game is ready to accept a request.

- **Offline** means no recent plugin response. Check the two filenames, the active runner folder and whether native mods are enabled. A stock launcher update can replace the custom executable.
- **Needs ViceHook 0.9.0 and story build 1.0.2.1** means the plugin reported a version mismatch. Check both versions before retrying.
- **Waiting for a playable character** means you need to finish loading and enter story mode. A missing or unsupported host never queues actions for later.
- **Vehicle spawned. Enter the vehicle manually.** The vehicle is already there. Walk over to it instead of spawning a second one.
- **Game declined** means the SDK didn't confirm the request. Choose a different model on open ground. Consult the local ViceHook log. The plugin logs action numbers and results, without coordinates or character names.
- **No reply** means a submitted action took more than 20 seconds. Look around before retrying. A slow request may still finish. Vice Visor never automatically retries it.

## For contributors

The [F10 controller](../crates/larp-hle/src/settings/menu/spawn.rs) submits one confirmed action to a [single-request queue](../crates/larp-hle/src/settings/visor.rs). A scene is two existing actions under one label. The weather request leaves only after the plugin confirms the clock. An optional ViceVisorDriveV1 callback reports driver speed, active power and the God Mode toggle. The [Mandy rows](../crates/larp-hle/src/settings/menu/spawn/lead.rs) edit a settings file and make no game call. No code or data from that mod is included. The [trip list](../crates/larp-hle/src/settings/menu/spawn/trips.rs) refers to catalog models by code, and a test rejects unknown or repeated picks. The [plugin](../plugins/vice-visor/plugin.cpp) polls the exported `ViceVisorPollV1` on the SDK script thread. The ABI returns a 24-byte structure by value. Pending actions expire after two seconds without delivery. A reply must match its request ID. No external commands, file watcher or network service are involved.

Use the [focused Rust checks](../scripts/check-ram-assist.ps1) and compile each [C++ test file](../plugins/vice-visor/tests) separately with a C++17 compiler. The tests exercise simulated SDK responses. They do not load a game or third-party DLL.

Model and vehicle part identifiers and example parameters come from [ViceHook by Ethan Aldrich](https://github.com/0x000NULL/vicehook/tree/v0.9.0) under its [MIT license](../third-party/vicehook/LICENSE). ViceHook's generated SDK wrappers adapt the [ScriptHook VI NativeDB](https://github.com/modpapi/scripthook-vi) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). See the [upstream notice](../third-party/vicehook/NOTICE.md). This project distributes no game assets or ViceHook binaries.
