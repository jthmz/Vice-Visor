# Vice Visor spawn catalog

Open **F10 → Spawn** in offline story mode. Browse **245 models** across 205 vehicles, 16 animals, 12 civilian NPCs and 12 props. The [setup guide](spawn.md#install-the-story-plugin) explains which story build and plugin you need.

## Find a motorcycle

Pick **Vehicles → Motorcycles**. Highlight a bike and press **F** or controller **Y** to pin it. To place it in the world, stand on foot in a clear area, press **Enter** or **A** to review the placement and press again to confirm. **Esc** or **B** cancels the review.

The 17 motorcycles are Alvino V1, Avarus, Carbon RS, Cliffhanger (1972), Double-T, Enduro, Esskey, FCR 1000, Lectro, Manchez, Nightblade, Pulsebike, Ragno, SFB 1000, Sanchez, Sovereign 107 and Zombie Bobber.

![Motorcycle menu with a sport bike illustration](visor-motorcycles.png)

*Offline renderer preview using the Sunset theme and simulated game responses.*

## Find a ride

| Vehicle group | Models | Try one |
| --- | ---: | --- |
| Sports & supercars | 17 | Banshee, Elegy, Comet Retro |
| Motorcycles | 17 | Sanchez, Double-T, Zombie Bobber |
| Quads & off-road | 12 | Blast, Street Blazer, Verus |
| Sports classics | 14 | Cheetah (1995), Infernus (1996) |
| Muscle & classics | 18 | Phoenix, Ruiner, Gauntlet Hellfire |
| City cars | 29 | Buffalo, Sultan, Raiden |
| Luxury & coupes | 14 | Paragon, Penumbra FF, Vectre |
| SUVs | 18 | Granger, Toros, Landstalker XL |
| Pickups | 23 | Bison, Rebel, Yosemite 1500 |
| Bicycles & scooters | 10 | BMX, Cruiser, Scorcher |
| Vans | 15 | Burrito (1998), Speedo, Taco Van |
| Trucks & utility | 18 | Hauler, Mule, Caddy |

If a large truck would land across a curb or in traffic, cancel and move to a wider spot. The direction follows your character. The game can decline a model or leave its driver's seat unavailable. Existing spawn favorites use stable model codes, so the bikes you pinned before this update still work in the new groups.

## Wildlife

For a first sighting, try an **American alligator** near the water or a **Florida panther** on dry ground. Leave room to watch from a distance. Wildlife uses the game's character system. The game decides how each animal moves and reacts. An animal can flee, remain still, disappear or fail to appear in a particular scene.

| Group | Animals |
| --- | --- |
| Swamp predators | American alligator, American crocodile, Nile monitor, spectacled caiman |
| Wild cats | Bengal tiger, black panther, Florida bobcat, Florida panther |
| Wild mammals | American black bear, coyote, polar bear, wild boar |
| Snakes | Burmese python, Eastern coral snake, Eastern diamondback, Florida cottonmouth |

![Alligator placement confirmation in the Wildlife menu](visor-wildlife.png)

*Offline renderer preview. The status line is simulated. A successful spawn request depends on your running game.*

## Sources and checks

The [full catalog](../crates/larp-hle/src/settings/menu/spawn/catalog.rs) contains the menu names, model codes and 64-bit keys. The game provides the models. Tests check the keys against the model names, reject duplicates and check that groups stay together. A matching key alone cannot establish that a model works in a particular game build.

- Vehicle, civilian and prop identifiers come from [ViceHook v0.9.0 by Ethan Aldrich](https://github.com/0x000NULL/vicehook/blob/v0.9.0/menu/spawnlist.h) under the [MIT license](../third-party/vicehook/LICENSE).
- Vehicle labels and animal codes draw on [Kerosene's vehicle list](https://github.com/ACDevkit/Kerosene/blob/9bdbe083cf141b024b1a0d1a8f1f73c627dfc84e/data/vehicles.txt) and [animal list](https://github.com/ACDevkit/Kerosene/blob/9bdbe083cf141b024b1a0d1a8f1f73c627dfc84e/tools/animal_models.txt) by ACDevkit and contributors under the [MIT license](../third-party/kerosene/LICENSE). Vice Visor uses its own groupings and calculates animal keys from the lowercase model codes.
