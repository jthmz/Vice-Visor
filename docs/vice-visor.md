# GTA 6 FPS overlay and driving benchmarks with Vice Visor

Press **F9** to see FPS, memory use and file reuse while playing Grand Theft Auto VI offline through the [Vice Visor build of VODKA](../README.md#build-this-fork). Use **F10** to adjust traffic, try a different cache size or time a drive. These tools work without the optional [story plugin and vehicle spawner](spawn.md).

**By [Joe Martin](https://github.com/jthmz)** · [Home](../README.md) · [Route planner](../tools/route-planner.html) · [RAM Assist Lab](../tools/ram-assist-lab.html) · [How the cache works](ram-assist-explained.md)

**Chasing a hitch?** [Start with the GTA 6 FPS tweaks guide](gta-6-fps-larp-vodka-americas-launcher.md) for frame caps, upscaling, traffic, VRAM pressure and locked launcher settings.

## How to show FPS, RAM and VRAM in game

Starting with the overlay hidden, press **F9** once for the compact display, twice for diagnostics and a third time to hide it. You can leave the stopwatch off. Detailed F9 adds a short suggestion after readings settle for at least two seconds. Treat it as a clue. A full VRAM budget alone cannot tell you whether the graphics processor is busy.

**New in 0.3.0** · [Leonida road trips and scenes](spawn.md#leonida-road-trips) · [Sightings board](#chase-what-everyone-is-posting) · [Optional Mandy Love settings](spawn.md#play-as-mandy-in-place-of-lucia)

**Garage update · 0.2.0** · [Personal Garage and Movie cars](garage.md) · [Motorcycles and wildlife](catalog.md) · [Smart cache](smart-cache.md)

| What you want to check | Where to look |
| --- | --- |
| Is the game running smoothly? | Check **FPS** and **1% low**. A much lower second number points to slow frames that the average can hide. |
| Is the game reusing files? | Look at **File cache** for data held now and **Reuse rate** for how fast the game is reading it back. **F10 → R** opens [RAM Assist](ram-assist-explained.md#how-auto-chooses-a-limit). |
| How much memory is in use? | **PC RAM** covers the whole computer. **Game private RAM** covers the game's private resident pages. **VRAM budget** compares graphics memory usage with the budget Windows currently gives the game. |
| Did a hitch happen near a cache miss? | With Auto or a 16–128 GiB preset active, compare **Frame times** and **File misses** on the full display. A spike in both is a clue. The game can finish the read several frames later. |

**Is the text too small?** Open **F10 → P → Performance overlay size**. Choose 75%, 100%, 125%, 150% or 200%. Large panels shrink to fit the window. If the setting is locked, check for a `LARP_PANEL_SCALE` override.

## Compare two drives

Pick two landmarks you can recognize at speed. A bridge and a pier will do. Drive from the bridge to the pier, turn around, and come back. If a corner feels smoother on the way back, you now have a way to find that part of the drive in your performance log.

### Six Leonida laps to try

Each region asks something different of the cache. These are starting points for your own two-lap comparisons. I haven't measured them.

| Region | A lap worth timing | What to watch on F9 |
| --- | --- | --- |
| Vice City | A few dense blocks, there and back | Whether the file cache fills before you turn around |
| Leonida Keys | Out along the islands and home again | Reuse on the return leg, since every street repeats in reverse |
| Grassrivers | A long straight through open wetland | How little the cache needs when the scenery changes slowly |
| Port Gellhorn | Town to coast and back | Misses at the edge of town, where the scenery changes |
| Ambrosia | A loop around the industrial side | The same loop twice, then once in reverse |
| Mount Kalaga | Up a trail and back down | Draw distance against frame times on the climb |

With the [story plugin](spawn.md#leonida-road-trips) installed, **Spawn → Leonida road trips** sets a matching clock and weather for each region. Use the same scene for both laps. Weather changes what is drawn, so a foggy first lap and a clear second lap are not a fair pair.

## Start a timer without making any files

1. Stop at the bridge. Press **F10**, then **End** for **Benchmark**. Highlight **Start run** and press **Enter**. Close the panel with **F10**.
2. At the pier, press **F10** again. With no saved points, the cursor is on **Mark free split**. Press **Enter**, close the panel and drive back. A split is the time you passed a landmark, measured from the start.
3. Back at the bridge, select **Finish run** and press **Enter**. If you took 50 seconds to reach the pier and finished in 1 minute 45 seconds, the return trip took 55 seconds.
4. Start again to record another run. **Reset timer** clears the on-screen times and leaves your files alone. Finish a run before resetting if you want a complete interval in the Lab.

This is a **manual stopwatch**. Menus and pauses count. Vice Visor waits for you to mark each point. The timer does not detect your position or change the scene. A slow button press can outweigh a small difference between laps. Use the frame-time data when judging smoothness.

## Controller shortcuts

**Local Story** on the dashboard means you can choose **Play Vice Visor** and hold **Menu ☰** or **Options** for 0.6 seconds. This uses your regular saves. **F10** also works. [How enrolled local builds receive updates](desktop-updates.md#signed-updates-and-local-builds).

**Regular Play on stable 0.3.1** needs the keyboard **F10** key to open the menu. From there use the D-pad, A/B or Cross/Circle, and the shoulder buttons to switch tabs. The Menu hold, trigger shortcuts and controller legends arrived later.

On a stable install, a current [local preview](desktop-updates.md#play-a-local-preview) can also open with the controller using the same story saves. **Local preview** or **Controller → Play preview** skips signed stable updates for that launch. **Studio** has a separate save folder.

In the **local preview**, hold **Menu ☰** on Xbox or **Options** on PlayStation for about **0.6 seconds** to open Vice Visor. Release the button when the menu appears. Tap it again to close. During gameplay, a quick tap still opens the game's pause menu when you release the button.

**First person** works on foot and while driving on Xbox build 1.0.2.1. With Vice Visor closed, hold **View** (the two overlapping rectangles) or **Create / Share** for **0.6 seconds** to switch cameras. Hold it again to return. This uses the same saved setting as **F7**. A short tap goes to the game on release.

To adjust how much you can see, open Vice Visor and click the **left stick** while browsing. **Left / Right** previews the field of view, **Down** restores the game's default, **A / Cross** saves and **B / Circle** cancels. The camera and slider are also under **Drive**. Finish any existing edit or spawn confirmation before using the shortcut.

| While Vice Visor is open | Xbox | PlayStation |
| --- | --- | --- |
| Move between rows or change a value | D-pad or left stick | D-pad or left stick |
| Switch tabs while browsing | LB / RB | L1 / R1 |
| Select or confirm | A | Cross × |
| Go back or cancel | B | Circle ○ |
| Go to Spawn | X | Square □ |
| Pin or unpin a model or setting | Y | Triangle △ |
| Open Garage | LT | L2 |
| Edit the highlighted vehicle in Spawn | RT | R2 |
| Jump to RAM Assist | Click the right stick | R3 |
| Adjust first-person FOV | Click the left stick | L3 |
| Cycle through compact stats, diagnostics and hidden | View | Create or Share |

## Make F10 yours

Use **Left / Right** to switch pages while browsing, **Up / Down** to choose a row and **Enter** to edit or confirm. **Esc** backs out.

| With F10 open | What it does |
| --- | --- |
| **S** or controller **X** | Opens Spawn. |
| **P** | Opens Performance and picture settings. |
| **R** | Selects RAM assist. Press **Enter** to edit, use the arrows to pick a preset and press **Enter** to save. |
| **Home** | Opens **Favorites**. You can also go left from Performance. |
| **F** or controller **Y** | Pins or unpins the highlighted setting on Performance, Labs or Favorites. A star marks a favorite. |
| **End** | Opens **Benchmark**. |
| **Drive** | Brings street density, keyboard driving, vehicle auto-centering, view options, draw distance and RAM Assist together. |

The Favorites page starts with RAM Assist, frame rate, first-person view, traffic, crowds and draw distance. Pinning adds a shortcut. The value stays the same until you edit it. Each game keeps its own list in `ram-assist/favorites.txt` beside `settings.ini`. To recover the starter list, close the game and move that file to a backup folder.

## Change the streets

Open **Drive → Street profile**. Press **Enter**, use the arrows to preview, then press **Enter** again to save both values together. The panel also shows your current vehicle seat when available.

| Profile | Traffic | Crowds | Try it for |
| --- | ---: | ---: | --- |
| Quiet | 10% | 25% | Learning a route |
| Light | 50% | 50% | Repeating a turn with fewer interruptions |
| Normal | 100% | 100% | A baseline drive |
| Rush hour | 125% | 125% | Seeing how a busy street affects frame times |

The percentages adjust how densely the game tries to populate the area. Cars already in view can stay there. On a supported build, drive a few blocks to see new arrivals. The menu warns you if live changes are unavailable. An environment override can lock the controls.

**Restore** appears after the first profile change. It brings back both density settings from before that change, even if you tried several profiles. Restore before quitting if you want those earlier values back. The chosen settings persist, while the restore point lasts only for this session.

## Give the stops names

Open [Route planner](../tools/route-planner.html) from your local copy. On GitHub, download the raw HTML file first. It works offline. Add coordinates you know, or import one or more files below. Order the stops, check the sketch and export **checkpoints.txt**. The sketch connects points with straight lines. It cannot show roads or tell you which turn to take.

Find the game's `settings.ini`, usually under `%LOCALAPPDATA%\larp\data\<title-id>\`. Create a folder named `ram-assist` beside it if needed. Put your exported file there. **F10 → Benchmark → Reload checkpoints** reads the list. Start a run and press **Enter** on each row as you reach that landmark. The highlight advances to the next stop and finally to **Finish run**.

### Already have saved places?

You can also put copies of these files directly in `ram-assist`. Keep the originals in their own folders. Vice Visor reads the three files in table order, so avoid leaving two copies of the same route in this folder.

| File in `ram-assist` | Accepted rows | Limit |
| --- | --- | ---: |
| `checkpoints.txt` | Planner export, for example `Pier\|120\|-32\|5\|0` | 64 points |
| `bookmarks.txt` | Kerosene format `name\|x\|y\|z\|heading`, last field optional, in radians | 64 points |
| `worldsmith.txt` | Copy of WorldSmith's `settings.txt`. Reads `slot1` through `slot10` in numeric order, for example `slot2=120,-32,5,0,1,0` | 10 slots |

The example coordinates are made up. A heading describes which direction you face. The timer doesn't use it. WorldSmith rows require X, Y and Z. Heading and the vehicle and camera flags can follow. The planner defaults to zero for uncertain WorldSmith headings. Choose degrees or radians only if you know the source units. Direct imports display the original number.

Use ordinary UTF-8 text files up to **64 KiB each**. Keep names short so they fit the panel. The menu reports skipped rows and unreadable files. If nothing appears, check for a hidden second `.txt` extension and confirm you're in the same title folder as the active settings file. Finish or reset before reloading.

## See where time went

1. Keep a copy of `game.log` before launching again. In AmericasLauncher, check `%LOCALAPPDATA%\AmericasLauncher\logs`. Keep raw logs private. The route events omit names and coordinates, but other entries can contain local paths.
2. Open the [Lab](../tools/ram-assist-lab.html). Pick the same log twice if both runs were recorded in one session. Otherwise open one log per side. Choose a completed route for **A** and **B**. **Load demo** is a safe way to practice.
3. Compare the same sequence of stops. A positive **B − A** finish time means B took longer. A split can be slower because you hit traffic. Look at the frame times alongside it. A long frame is the brief freeze you feel even when the rest of a lap is smooth.
4. The game reports frame statistics in windows of several seconds. The Lab leaves out the first window if it overlaps the start. Very short routes can have stopwatch results and no usable frame windows. Drive a longer loop if that happens.

To test spare RAM, keep the street profile, camera, save and route fixed. Restart between cache sizes, drive each lap twice and compare second laps. Then try reversing the route. The last street you loaded is now the first one you revisit. [Why that matters](ram-assist-research.md#the-route-order-experiment).

## Chase what everyone is posting

The [Leonida sightings board](../tools/leonida-sightings.html) is a fifth offline page. It starts with seven finds that public guides keep describing: a UFO abduction, the Ghost Lady, the Skunk Ape, a ghost ship, a bunker and two smaller oddities. Each card says where and when guides place it, what to bring, how to set the hour in F10, and links to the guides themselves.

Read the badge first. **Guides disagree** means the sources give different places or conditions, and the card lists each version. **Thin reports** means I found the claim in one or two listings without detail. Nothing on the board was checked in the game by me.

The board ships **no coordinates**. Guides describe places in words, and I could not confirm a position for any of them. When you find one, save the place with your trainer, type its X, Y and Z into the card and tick **I have seen it**. **Export checkpoints.txt** then writes every pinned find in the [checkpoint format](#already-have-saved-places), ready for **F10 → End → Reload checkpoints**. Add your own finds at the bottom and use **Copy my finds as text** to post them. The copied text leaves coordinates out.

## Where these ideas came from

Vice Visor implements the controls in VODKA's own menu. Story controls use the optional [ViceHook integration](spawn.md). The [Kerosene bookmarks format by ACDevkit](https://github.com/ACDevkit/Kerosene/blob/9bdbe083cf141b024b1a0d1a8f1f73c627dfc84e/src/bookmarks.cpp) and [worldsmith by worldsmithh](https://git.gtahub.st/WorldSmith/WorldSmithTrainerVI) informed the saved-place readers. See the [WorldSmith attribution notice](../third-party/worldsmith/NOTICE.md). [Menyoo DX12 by joeplenty](https://github.com/joeplenty/menyoo-dx12) inspired the menu organization. No trainer source code or artwork is included. **Match my clock** follows the Sync with system item in the trainer menu of [Leonida Continued (Mandy)](https://github.com/bogusz58/mandy/blob/main/docs/mod-menu.md), reimplemented here with the existing clock action. The Mandy switch drives [Mandy Love](https://github.com/UnrisenWeaver/mandy-love-vodka) through its own settings file.
