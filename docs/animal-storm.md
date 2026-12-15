# Animal Storm

Bring a cat and a Chihuahua to the checkout, or invite a flamingo to the beach. In **F10 → Spawn → Wildlife**, you can pick an animal, roll a surprise or start one short wave. These are offline story controls for the matching Vice Visor preview runner and plugin.

In an outdoor story test, the American shorthair and Chihuahua appeared together ahead of the player. The game also reported the Maltese and female Alpine goat ready to render and on camera in larger waves. These three replacement models stand in for the earlier generic cat, dachshund and male goat. Blocked spots can still reduce a wave. Shop interiors and the full range of mixes have yet to be checked in play.

## Start a preset in one press

In the next local build, open **F10 → Spawn → Wildlife → Animal Storm**. From the first Wildlife group, **Up** jumps to Animal Storm. On foot, highlight a preset below **Stop & clear** and press **Enter / A / Cross** once. That starts the wave immediately. Your custom mix, timer and placement settings stay as you left them.

| Preset | What to expect | Space to leave | Timer |
| --- | --- | --- | --- |
| **Aftershock / Predators only** | Apex Hour opens in front of you. At 20 seconds Swamp Break surrounds you. At 40 seconds Midnight Prowl brings in the big cats from opposite sides. | A level opening, 8 m clear in every direction | 60 s |
| **Apex Hour / Predators only** | A Bengal tiger and Florida panther appear first. A bobcat and coyote follow, then a black panther and polar bear. | A clear 8 m arc ahead, outdoors | 60 s |
| **Aisle Six / Checkout rush** | A raccoon, Chihuahua, armadillo, Maltese, cat and opossum arrive in rapid succession. | A clear 2.5 m circle on a level floor | 30 s |
| **Pink Runway / Flamingos** | Three pairs of flamingos line up in front of you. | Open ground 9 m ahead and 2 m to either side | 30 s |
| **Stampede / Hoofbeats** | Goats, deer and wild boar appear in pairs on opposite sides of a ring. | An 8 m clearing in every direction | 60 s |
| **Midnight Prowl / Big cats** | Two Bengal tigers appear opposite each other. Pairs of black and Florida panthers fill the gaps. | An 8 m clearing in every direction | 60 s |
| **Swamp Break / Reptiles** | A ring of two American alligators, two American crocodiles and two spectacled caimans closes around the starting point. | An 8 m clearing on a flat riverbank | 60 s |

**Aftershock** requests up to 18 animals in three rounds of six. Each round clears before the next begins. Turn or move a few steps to change where the next formation appears. Stay within 15 m of your original starting point. If cleanup fails, the sequence stops. **Stop & clear** cancels all later rounds and retries cleanup.

All seven presets wait for each animal's visibility check before attempting the next arrival. Occupied spots and failed models are skipped. Aftershock, Apex Hour, Midnight Prowl and Swamp Break only request predators. The game's AI controls how they behave.

**What happened in play.** Outside Southern Charm, Aftershock completed all three rounds. The game created five animals in the opening round and six in each later round. One spot failed the space check. A tiger was visible beside the player. The log counts creations, so it can't confirm that every animal was visible. The other six standalone presets still need individual play tests.

## Try a shop floor

![The F10 preview, with a simulated connection, shows Checkout crew on a shop floor](midnight/storm.png)

1. Stand on foot near the middle of a wide, flat, empty area. Leave at least 2.5 meters of clear floor in every direction, plus room for the animals. Avoid shelves, doorways, walls and stairs.
2. Open **F10 → Spawn → Wildlife**. Press **Up** from the first group to reach **Animal Storm**, then press **Enter / A**.
3. Start with **Checkout crew**, **2 animals**, **Shop floor** and **15 seconds**. To change a setting, open it with **Enter / A**, use **Left / Right** or the D-pad, then confirm. **Esc / B** cancels the edit.
4. Select **Start Animal Storm**. Read the plan, then confirm again. Close F10 to watch. You can reopen the menu and use **Stop & clear** at any time.

Face the open area you want to watch. A pair starts ahead of your character, first on the left and then on the right. Waves of four or six start directly ahead and continue in a circle around your starting point. The plugin checks for nearby occupants, but a wall or display case can still block the view. **Shop floor** keeps the spawn at the height of your character’s feet. **Open air** tries to follow nearby terrain.

## Pick a custom mix

| Animal mix | Spawn order | Available radius |
| --- | --- | --- |
| Checkout crew | American shorthair, Chihuahua, French bulldog, Maltese | 2.5 m or 6 m |
| Night shift | Eastern cottontail, nine-banded armadillo, northern raccoon, Virginia opossum | 2.5 m or 6 m |
| Bird parade | Leghorn chicken, Pekin duck, Canada goose, American flamingo | 6 m |
| Sunny side | Green iguana, white-headed capuchin, Alpine goat, white-tailed deer | 6 m |
| Wild cats | Bengal tiger, black panther, Florida bobcat, Florida panther | 6 m |
| Wild mammals | American black bear, coyote, polar bear, wild boar | 6 m |

Each mix starts at the first entry. **2 animals** requests the first pair. **4 animals** tries one of each. **6 animals** adds another pass at the first pair. For example, choose **Bird parade** and four animals to include the flamingo. The four outdoor mixes switch the radius to **Open air** automatically. Use a clearing for these groups.

## Follow a wave

- **Live** counts animals the plugin is tracking. Some may still be loading or out of sight. **Queued** counts remaining attempts in this round. If a round empties early, the counter shows the next group waiting. A blocked spot, slow model or expired timer can leave you with fewer animals than requested.
- **Wave timer** starts when the plugin accepts the request and includes loading. Choose **15**, **30** or **60 seconds**. Changing a setting while a wave is running prepares the next wave.
- **Stop & clear** cancels the queue and asks the game to remove only animals from that wave. A second wave must wait for cleanup. If the game leaves any behind, try **Stop & clear** again.
- The plugin also ends the wave when the timer runs out, you enter a vehicle, your character changes or you move more than 6 meters from a shop wave or 15 meters from an outdoor wave.
- Use **Stop & clear** before reloading a plugin. Reloading while a wave is in progress loses the handles the plugin needs for cleanup.

## Just one animal

**Single nearby** places one of the eight small animals from the first two mixes 2.5 meters away. Set **Single direction** to **Ahead**, **Left** or **Right** first. The choice follows your character. Single spawns stay outside the wave timer and cleanup.

For all [32 animals](catalog.md#wildlife), browse a group under **Wildlife** or choose **Shuffle animal**. Cancel a shuffle and roll again to see a different pick. These single spawns use the regular placement settings. If you hear an animal but cannot see it, [check visibility and model loading](spawn.md#what-if-i-hear-the-animal-but-cant-see-it) before spawning another.
